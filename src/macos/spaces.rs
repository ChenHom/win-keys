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
    fn win_keys_begin_step(display: u32, bounds: Bounds) -> bool;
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

#[derive(Debug, PartialEq)]
enum Action {
    Idle,
    Begin(Step),
    Send(u16),
    Restore,
}

#[derive(Default)]
struct Sequence {
    press: Option<u64>,
}
impl Sequence {
    // The queue survives release, so even a fast tap finishes before restoration.
    fn next(&mut self, s: &mut Selection) -> Action {
        let first = s.steps.front().copied();
        match self.press {
            None => match first {
                Some(step) => {
                    self.press = Some(step.press);
                    Action::Begin(step)
                }
                None => Action::Idle,
            },
            Some(id) if first.is_some_and(|step| step.press == id) => {
                Action::Send(s.steps.pop_front().unwrap().key)
            }
            Some(id) if s.selected.is_some() && s.press == id => Action::Idle,
            Some(_) => {
                self.press = None;
                Action::Restore
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Switcher {
    sequence: Sequence,
    events: Option<[Owned; 4]>,
    sent: usize,
    ready: Option<Instant>,
}
impl Switcher {
    pub fn active(&self) -> bool {
        self.sequence.press.is_some()
    }

    fn stop(&mut self, restore: bool) {
        // Balance only the downs already sent. Never send a new down on cancellation.
        if let Some(events) = self.events.take() {
            unsafe {
                if self.sent == 2 {
                    CGEventPost(HID, events[2].raw());
                }
                if self.sent > 0 {
                    CGEventPost(HID, events[3].raw());
                }
            }
        }
        if self.active() {
            unsafe { win_keys_end_step(restore, false) };
        }
        self.sequence.press = None;
        self.ready = None;
        self.sent = 0;
    }

    pub fn tick(&mut self, session: &Session, screens: &Screens) -> Result<(), &'static str> {
        let cancelled = std::mem::take(&mut session.shortcuts.borrow_mut().selection.cancelled);
        if cancelled {
            self.stop(false);
        }
        if self.active() && !unsafe { win_keys_step_safe() } {
            session.shortcuts.borrow_mut().selection.steps.clear();
            self.stop(false);
            return Ok(());
        }
        if self.ready.is_some_and(|t| Instant::now() < t) {
            return Ok(());
        }
        if self.events.is_none() {
            let action = self
                .sequence
                .next(&mut session.shortcuts.borrow_mut().selection);
            match action {
                Action::Idle => return Ok(()),
                Action::Begin(step) => {
                    let d = &screens.displays[step.index];
                    if unsafe { win_keys_begin_step(d.id, d.bounds) } {
                        self.ready = Some(Instant::now() + Duration::from_millis(180));
                    } else {
                        session.shortcuts.borrow_mut().selection.steps.clear();
                        self.stop(false);
                    }
                    return Ok(());
                }
                Action::Restore => {
                    unsafe { win_keys_end_step(true, true) };
                    self.ready = None;
                    return Ok(());
                }
                Action::Send(key) => self.events = Some(chord(key)?),
            }
        }
        let events = self.events.as_ref().unwrap();
        unsafe { CGEventPost(HID, events[self.sent].raw()) };
        self.sent += 1;
        let wait = if self.sent == 4 {
            self.events = None;
            self.sent = 0;
            990 // final edge spacing plus the Space transition
        } else {
            40
        };
        self.ready = Some(Instant::now() + Duration::from_millis(wait));
        Ok(())
    }
}

impl Drop for Switcher {
    fn drop(&mut self) {
        self.stop(true);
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
    const OPTION: u64 = 1 << 19;

    fn key(s: &mut Selection, keycode: u16, kind: Kind) -> bool {
        let flags = if keycode == 58 && s.selected.is_some() {
            0
        } else {
            OPTION
        };
        s.filter(KeyEvent {
            keycode,
            flags,
            kind,
            synthetic: false,
        })
    }
    fn selected() -> Selection {
        let mut s = Selection::default();
        s.count = 2;
        assert!(!key(&mut s, 58, FlagsChanged));
        assert!(key(&mut s, 19, Down));
        s
    }

    #[test]
    fn rapid_steps_drain_once_after_either_release() {
        for option_first in [true, false] {
            let mut s = selected();
            let mut seq = Sequence::default();
            assert_eq!(seq.next(&mut s), Action::Idle);
            for arrow in [124, 124, 123] {
                assert!(key(&mut s, arrow, Down));
                assert!(key(&mut s, arrow, Repeat));
                assert!(key(&mut s, arrow, Up));
                assert_eq!(s.selected, Some(1));
            }
            assert_eq!(
                seq.next(&mut s),
                Action::Begin(Step {
                    index: 1,
                    press: 1,
                    key: 124
                })
            );
            if option_first {
                assert!(!key(&mut s, 58, FlagsChanged));
            } else {
                assert!(key(&mut s, 19, Up));
            }
            assert_eq!(s.selected, None);
            for arrow in [124, 124, 123] {
                assert_eq!(seq.next(&mut s), Action::Send(arrow));
            }
            assert_eq!(seq.next(&mut s), Action::Restore);
            assert_eq!(seq.next(&mut s), Action::Idle);
        }
    }
    #[test]
    fn held_arrow_and_reselection_keep_distinct_sessions() {
        let mut s = selected();
        let mut seq = Sequence::default();
        assert!(key(&mut s, 123, Down));
        assert!(matches!(seq.next(&mut s), Action::Begin(_)));
        assert_eq!(seq.next(&mut s), Action::Send(123));
        assert_eq!(seq.next(&mut s), Action::Idle);
        assert!(key(&mut s, 19, Up));
        assert!(key(&mut s, 123, Up));
        assert!(key(&mut s, 18, Down));
        assert!(key(&mut s, 124, Down));
        assert_eq!(seq.next(&mut s), Action::Restore);
        assert_eq!(
            seq.next(&mut s),
            Action::Begin(Step {
                index: 0,
                press: 2,
                key: 124
            })
        );
    }
    #[test]
    fn topology_and_input_loss_discard_work() {
        for cancel in [Selection::invalidate, Selection::reset] {
            let mut s = selected();
            assert!(key(&mut s, 124, Down));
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
