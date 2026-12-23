//! Nonblocking, main-loop-only Control-arrow sequences. No waits inside the tap.
use super::{
    CGEventPost, HID, Owned, Session,
    monitors::{Bounds, Screens},
    selection::{Selection, Step},
    tagged_event,
};
use std::time::{Duration, Instant};

pub(super) const TAG: i64 = 0x574b_504f;
const CONTROL: u64 = 1 << 18;
const ARROW_FLAGS: u64 = CONTROL | (1 << 21) | (1 << 23);

unsafe extern "C" {
    fn win_keys_select_display(display: u32, bounds: Bounds) -> i32;
    fn win_keys_step_safe() -> bool;
    fn win_keys_destination_space() -> u64;
    fn win_keys_focus_destination(space: u64) -> bool;
    fn win_keys_end_step(cursor: bool, focus: bool, follow: bool, space: u64);
}

fn chord(key: u16) -> Result<[Owned; 4], &'static str> {
    Ok([
        tagged_event(59, true, CONTROL, TAG)?,
        tagged_event(key, true, ARROW_FLAGS, TAG)?,
        tagged_event(key, false, ARROW_FLAGS, TAG)?,
        tagged_event(59, false, 0, TAG)?,
    ])
}

const POSITION_DELAY: Duration = Duration::from_millis(60);
const FOCUS_MIN_DELAY: Duration = Duration::from_millis(400);
const FOCUS_STABLE: Duration = Duration::from_millis(120);
const FOCUS_TIMEOUT: Duration = Duration::from_millis(1300);

// Never wait inside the event tap. Require a known, stable destination Space
// after the last native chord; otherwise fall back to the original focus.
#[derive(Default)]
struct Settling {
    observed: Option<(u64, Instant)>,
}
impl Settling {
    fn poll(&mut self, sent: Instant, now: Instant, space: u64) -> Option<u64> {
        if now.duration_since(sent) >= FOCUS_TIMEOUT {
            return Some(0);
        }
        if now.duration_since(sent) < FOCUS_MIN_DELAY || space == 0 {
            self.observed = None;
            return None;
        }
        if let Some((id, since)) = self.observed {
            if id == space {
                return (now.duration_since(since) >= FOCUS_STABLE).then_some(space);
            }
        }
        self.observed = Some((space, now));
        None
    }
}

#[derive(Debug, PartialEq)]
enum Action {
    Begin(u64, usize),
    Send(Step),
    End,
    Idle,
}

fn next(current: Option<u64>, selection: &Selection, ready: bool) -> Action {
    let step = selection.steps.front();
    if let Some(id) = current {
        if let Some(first) = step.filter(|s| s.press == id) {
            return if ready {
                Action::Send(*first)
            } else {
                Action::Idle
            };
        }
        if selection.selected.is_none() || id != selection.press {
            return Action::End;
        }
    } else if let Some(first) = step {
        return Action::Begin(first.press, first.index);
    } else if let Some(index) = selection.selected {
        return Action::Begin(selection.press, index);
    }
    Action::Idle
}

#[derive(Default)]
pub(super) struct Switcher {
    current: Option<u64>,
    ready: Option<Instant>,
    sent: bool,
    follow: bool,
    last_sent: Option<Instant>,
    input_epoch: u64,
    settling: Settling,
    explicit_focus: bool,
    focus_done: bool,
}

impl Switcher {
    pub fn active(&self) -> bool {
        self.current.is_some()
    }

    fn finish(&mut self, restore: bool, follow: bool, space: u64) {
        if self.current.take().is_some() {
            unsafe {
                win_keys_end_step(
                    restore,
                    restore && self.sent && !self.focus_done,
                    follow,
                    space,
                )
            };
        }
        self.ready = None;
        self.sent = false;
        self.follow = false;
        self.explicit_focus = false;
        self.focus_done = false;
        self.last_sent = None;
        self.settling = Settling::default();
    }

    fn abort(&mut self, session: &Session) {
        self.finish(false, false, 0);
        let mut state = session.shortcuts.borrow_mut();
        state.selection.selected = None;
        state.selection.steps.clear();
    }

    pub fn tick(&mut self, session: &Session, screens: &Screens) -> Result<(), &'static str> {
        if std::mem::take(&mut session.shortcuts.borrow_mut().selection.cancelled) {
            self.finish(false, false, 0);
        }
        loop {
            if self.active() && !unsafe { win_keys_step_safe() } {
                self.abort(session);
                break;
            }
            let ready = self.ready.is_none_or(|at| Instant::now() >= at);
            let action = next(self.current, &session.shortcuts.borrow().selection, ready);
            match action {
                Action::Idle => {
                    if self.explicit_focus && self.sent && !self.focus_done {
                        let epoch = session.shortcuts.borrow().selection.input_epoch;
                        if self.input_epoch != epoch {
                            self.explicit_focus = false;
                            break;
                        }
                        let now = Instant::now();
                        let space = unsafe { win_keys_destination_space() };
                        if let Some(space) = self.settling.poll(self.last_sent.unwrap(), now, space)
                        {
                            self.focus_done =
                                space != 0 && unsafe { win_keys_focus_destination(space) };
                            self.explicit_focus = false;
                        }
                    }
                    break;
                }
                Action::End => {
                    if self.focus_done {
                        self.finish(true, true, 0);
                    } else if self.follow && self.sent {
                        let (current_press, epoch) = {
                            let state = session.shortcuts.borrow();
                            (state.selection.press, state.selection.input_epoch)
                        };
                        // New keyboard work or a new display gesture must never
                        // be interrupted by a deferred focus from an older one.
                        if self.current != Some(current_press) || self.input_epoch != epoch {
                            self.finish(false, false, 0);
                            break;
                        }
                        let now = Instant::now();
                        let space = unsafe { win_keys_destination_space() };
                        let Some(space) = self.settling.poll(self.last_sent.unwrap(), now, space)
                        else {
                            break;
                        };
                        self.finish(true, true, space);
                    } else {
                        self.finish(true, false, 0);
                    }
                    // Recheck permissions and monitor topology before a new selection.
                    break;
                }
                Action::Begin(press, index) => {
                    let Some(display) = screens.displays.get(index) else {
                        self.abort(session);
                        break;
                    };
                    let mode = unsafe { win_keys_select_display(display.id, display.bounds) };
                    if mode == 0 {
                        self.abort(session);
                        break;
                    }
                    self.current = Some(press);
                    if mode == 2 {
                        self.ready = Some(Instant::now() + POSITION_DELAY);
                    }
                }
                Action::Send(step) => {
                    if step.key == 34 {
                        session.shortcuts.borrow_mut().selection.steps.pop_front();
                        self.follow = true;
                        self.explicit_focus = true;
                        self.input_epoch = step.input_epoch;
                        continue;
                    }
                    // Allocate the complete pair before posting any modifier. No log,
                    // run-loop turn or sleep between edges, including a reversal.
                    let events = chord(step.key)?;
                    if unsafe { super::IsSecureEventInputEnabled() } != 0 {
                        self.abort(session);
                        break;
                    }
                    session.shortcuts.borrow_mut().selection.steps.pop_front();
                    screens.will_switch(step);
                    for event in &events {
                        unsafe { CGEventPost(HID, event.raw()) };
                    }
                    self.sent = true;
                    self.explicit_focus = false;
                    self.focus_done = false;
                    self.follow = step.follow;
                    self.input_epoch = step.input_epoch;
                    self.last_sent = Some(Instant::now());
                    self.settling = Settling::default();
                }
            }
        }
        Ok(())
    }
}

impl Drop for Switcher {
    fn drop(&mut self) {
        self.finish(false, false, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::{self, Ref};
    use win_keys::hotkeys::{
        KeyEvent,
        Kind::{self, *},
    };

    fn key(s: &mut Selection, code: u16, kind: Kind) {
        s.filter(KeyEvent {
            keycode: code,
            kind,
            flags: if code == 58 && s.selected.is_some() {
                0
            } else {
                1 << 19
            },
            synthetic: false,
        });
    }

    fn selected() -> Selection {
        let mut s = Selection::default();
        s.count = 2;
        key(&mut s, 58, FlagsChanged);
        key(&mut s, 18, Down);
        s
    }

    #[test]
    fn preview_starts_before_arrows_and_ends_without_waiting() {
        let mut s = selected();
        assert_eq!(next(None, &s, false), Action::Begin(1, 0));
        assert_eq!(next(Some(1), &s, false), Action::Idle);
        key(&mut s, 18, Up);
        assert_eq!(next(Some(1), &s, false), Action::End);
        assert_eq!(next(None, &s, true), Action::Idle);
    }

    #[test]
    fn no_direction_or_release_delay_after_positioning() {
        for release in [58, 18] {
            let mut s = selected();
            for code in [124, 124, 123, 123] {
                key(&mut s, code, Down);
                key(&mut s, code, Repeat);
                key(&mut s, code, Up);
            }
            key(
                &mut s,
                release,
                if release == 58 { FlagsChanged } else { Up },
            );
            assert_eq!(next(Some(1), &s, false), Action::Idle);
            for code in [124, 124, 123, 123] {
                let Action::Send(step) = next(Some(1), &s, true) else {
                    panic!()
                };
                assert_eq!(step.key, code);
                s.steps.pop_front();
            }
            assert_eq!(next(Some(1), &s, true), Action::End);
        }
    }

    #[test]
    fn reselect_ends_previous_excursion_before_warp() {
        let mut s = selected();
        key(&mut s, 18, Up);
        key(&mut s, 19, Down);
        assert_eq!(next(Some(1), &s, true), Action::End);
        assert_eq!(next(None, &s, true), Action::Begin(2, 1));
    }
    #[test]
    fn i_is_queued_after_direction_even_before_native_positioning() {
        let mut s = selected();
        key(&mut s, 38, Down);
        key(&mut s, 34, Down);
        assert_eq!(next(None, &s, false), Action::Begin(1, 0));
        assert_eq!(next(Some(1), &s, false), Action::Idle);
        let Action::Send(direction) = next(Some(1), &s, true) else {
            panic!()
        };
        assert_eq!(direction.key, 123);
        s.steps.pop_front();
        let Action::Send(focus) = next(Some(1), &s, true) else {
            panic!()
        };
        assert_eq!(focus.key, 34);
        assert!(focus.follow);
        s.steps.pop_front();
        assert_eq!(next(Some(1), &s, true), Action::Idle);
        key(&mut s, 18, Up);
        assert_eq!(next(Some(1), &s, true), Action::End);
    }
    #[test]
    fn topology_and_input_loss_discard_work() {
        for cancel in [Selection::invalidate, Selection::reset] {
            let mut s = selected();
            key(&mut s, 124, Down);
            cancel(&mut s);
            assert!(s.cancelled);
            assert_eq!(s.selected, None);
            assert!(s.steps.is_empty());
        }
    }
    #[test]
    fn deferred_focus_requires_stability_and_has_a_bounded_fallback() {
        let t = Instant::now();
        let mut wait = Settling::default();
        let mut sample = |ms, id| wait.poll(t, t + Duration::from_millis(ms), id);
        assert_eq!(sample(399, 20), None);
        assert_eq!(sample(400, 20), None);
        assert_eq!(sample(500, 21), None);
        assert_eq!(sample(619, 21), None);
        assert_eq!(sample(620, 21), Some(21));
        let mut wait = Settling::default();
        assert_eq!(wait.poll(t, t + FOCUS_TIMEOUT, 0), Some(0));
    }
    #[test]
    fn tagged_control_arrows_are_balanced_without_posting() {
        unsafe extern "C" {
            fn CGEventGetType(event: Ref) -> u32;
        }
        for key in [123, 124] {
            let edges = [
                (12, 59, CONTROL),
                (10, key, ARROW_FLAGS),
                (11, key, ARROW_FLAGS),
                (12, 59, 0),
            ];
            for (event, (kind, code, flags)) in chord(key).unwrap().iter().zip(edges) {
                unsafe {
                    assert_eq!(CGEventGetType(event.raw()), kind);
                    assert_eq!(macos::CGEventGetFlags(event.raw()), flags);
                    assert_eq!(
                        macos::CGEventGetIntegerValueField(event.raw(), macos::KEYCODE),
                        i64::from(code)
                    );
                    assert_eq!(
                        macos::CGEventGetIntegerValueField(event.raw(), macos::USER_DATA),
                        TAG
                    );
                }
            }
        }
    }
}
