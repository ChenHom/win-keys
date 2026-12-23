//! Nonblocking, main-loop-only Control-arrow sequences. No waits inside the tap.
use super::{
    CGEventPost, HID, Owned, Session,
    monitors::{Bounds, Screens, Target, generation},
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
    fn win_keys_end_step(cursor: bool, focus: bool);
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

#[derive(Debug, PartialEq)]
enum Action {
    Begin(u64, Target),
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
        return Action::Begin(first.press, first.target);
    } else if let Some(target) = selection.selected {
        return Action::Begin(selection.press, target);
    }
    Action::Idle
}

#[derive(Default)]
pub(super) struct Switcher {
    current: Option<(u64, u64)>,
    ready: Option<Instant>,
    sent: bool,
}

impl Switcher {
    pub fn active(&self) -> bool {
        self.current.is_some()
    }

    fn finish(&mut self, restore: bool) {
        if self.current.take().is_some() {
            unsafe { win_keys_end_step(restore, restore && self.sent) };
        }
        self.ready = None;
        self.sent = false;
    }

    fn abort(&mut self, session: &Session, screens: &mut Screens) {
        screens.hide();
        self.finish(false);
        let mut state = session.shortcuts.borrow_mut();
        state.selection.selected = None;
        state.selection.steps.clear();
    }

    pub fn tick(&mut self, session: &Session, screens: &mut Screens) -> Result<(), &'static str> {
        if std::mem::take(&mut session.shortcuts.borrow_mut().selection.cancelled) {
            self.finish(false);
        }
        loop {
            if self.current.is_some_and(|(_, g)| g != generation()) {
                self.finish(false);
                screens.update(session);
                break;
            }
            if self.active() && !unsafe { win_keys_step_safe() } {
                self.abort(session, screens);
                break;
            }
            let ready = self.ready.is_none_or(|at| Instant::now() >= at);
            let action = next(
                self.current.map(|(press, _)| press),
                &session.shortcuts.borrow().selection,
                ready,
            );
            match action {
                Action::Idle => break,
                Action::End => {
                    self.finish(true);
                    // Recheck permissions and monitor topology before a new selection.
                    break;
                }
                Action::Begin(press, display) => {
                    if display.generation != generation() {
                        self.abort(session, screens);
                        break;
                    }
                    let mode = unsafe { win_keys_select_display(display.id, display.bounds) };
                    if mode == 0 {
                        self.abort(session, screens);
                        break;
                    }
                    self.current = Some((press, display.generation));
                    if mode == 2 {
                        self.ready = Some(Instant::now() + POSITION_DELAY);
                    }
                }
                Action::Send(step) => {
                    // Allocate the complete pair before posting any modifier. No log,
                    // run-loop turn or sleep between edges, including a reversal.
                    let events = chord(step.key)?;
                    if step.target.generation != generation()
                        || unsafe { super::IsSecureEventInputEnabled() } != 0
                    {
                        self.abort(session, screens);
                        break;
                    }
                    session.shortcuts.borrow_mut().selection.steps.pop_front();
                    screens.will_switch(step);
                    for event in &events {
                        unsafe { CGEventPost(HID, event.raw()) };
                    }
                    self.sent = true;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Switcher {
    fn drop(&mut self) {
        self.finish(false);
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
        s.filter_with(
            KeyEvent {
                keycode: code,
                kind,
                flags: if code == 58 && s.selected.is_some() {
                    0
                } else {
                    1 << 19
                },
                synthetic: false,
            },
            macos::monitors::fixture,
        );
    }

    fn selected() -> Selection {
        let mut s = Selection::default();
        key(&mut s, 58, FlagsChanged);
        key(&mut s, 18, Down);
        s
    }

    #[test]
    fn preview_starts_before_arrows_and_ends_without_waiting() {
        let mut s = selected();
        assert_eq!(
            next(None, &s, false),
            Action::Begin(1, macos::monitors::fixture(0).unwrap())
        );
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
        assert_eq!(
            next(None, &s, true),
            Action::Begin(2, macos::monitors::fixture(1).unwrap())
        );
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
