//! Only physical presses that we claimed may consume repeats and releases.
use std::collections::VecDeque;
use win_keys::hotkeys::{KeyEvent, Kind};

const DIGITS: [u16; 9] = [18, 19, 20, 21, 23, 22, 26, 28, 25];
const LEFT_OPTION: u16 = 58;
const OPTION: u64 = 1 << 19;
const LEFT: u64 = 0x20;
const RIGHT: u64 = 0x40;
const SHIFT: u64 = 1 << 17;
const EXTRA: u64 = SHIFT | (1 << 18) | (1 << 20) | RIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub index: usize,
    pub press: u64,
    pub key: u16,
    pub input_epoch: u64,
}

#[derive(Default)]
pub(super) struct Selection {
    pub count: usize,
    pub selected: Option<usize>,
    pub steps: VecDeque<Step>,
    pub press: u64,
    pub cancelled: bool,
    pub input_epoch: u64,
    left: bool,
    captured: u32,
    focus_requested: bool,
}

impl Selection {
    pub fn reset(&mut self) {
        *self = Self {
            count: self.count,
            cancelled: true,
            ..Self::default()
        };
    }

    pub fn invalidate(&mut self) {
        // Keep ownership of previously swallowed keys until their matching up.
        self.selected = None;
        self.steps.clear();
        self.cancelled = true;
        self.count = 0;
    }

    // Only close the gesture that requested focus, never a newer selection.
    pub fn finish_focus(&mut self, press: u64, success: bool) {
        if self.press != press {
            return;
        }
        if success {
            self.selected = None;
            self.steps.retain(|step| step.press != press);
        } else {
            self.focus_requested = false;
        }
    }

    pub fn filter(&mut self, key: KeyEvent) -> bool {
        let flags = key.flags;
        if key.kind == Kind::FlagsChanged {
            if key.keycode == LEFT_OPTION {
                self.left = flags & OPTION != 0 && (flags & RIGHT == 0 || flags & LEFT != 0);
                if !self.left {
                    self.selected = None;
                }
            }
            return false;
        }
        let index = match key.keycode {
            123 => 9,
            124 => 10,
            38 => 11, // J
            37 => 12, // L (only when a monitor is selected)
            34 => 13, // I: focus the selected display
            14 => 14, // E (only consumed while finishing)
            0 => 15, // A
            1 => 16, // S
            code => match DIGITS.iter().position(|&k| k == code) {
                Some(i) => i,
                None => return false,
            },
        };
        let bit = 1 << index;
        if self.captured & bit != 0 {
            if key.kind == Kind::Up {
                self.captured &= !bit;
                if self.selected == Some(index) {
                    self.selected = None;
                }
                if self.captured & 0x1ff == 0 {
                    self.focus_requested = false;
                }
            }
            return true;
        }
        if key.kind != Kind::Down || !self.left || flags & (OPTION | EXTRA) != OPTION {
            return false;
        }
        // I is the terminal action. Ignore further shortcut presses while
        // the selected digit is held, including while animation settles.
        if self.focus_requested && self.captured & 0x1ff != 0 {
            self.captured |= bit;
            return true;
        }
        if index >= 14 {
            return false;
        }
        if index >= 9 {
            let Some(index) = self.selected else {
                // An aborted display selection still owns its held digit. Do
                // not reopen Settings or lock the Mac when the user presses I/L.
                if self.captured & 0x1ff != 0 {
                    self.captured |= bit;
                    return true;
                }
                return false;
            };
            // Bound the backlog when physical presses outpace the system animation.
            // Reserve the terminal I action even when the direction queue is full.
            if self.steps.len() < 8 || key.keycode == 34 {
                if key.keycode == 34 {
                    self.focus_requested = true;
                }
                self.steps.push_back(Step {
                    index,
                    press: self.press,
                    key: match key.keycode {
                        34 => 34,
                        123 | 38 => 123,
                        _ => 124,
                    },
                    input_epoch: self.input_epoch,
                });
            }
            self.captured |= bit;
            return true;
        }
        if index >= self.count || self.selected.is_some() {
            return false;
        }
        self.press = self.press.wrapping_add(1);
        self.selected = Some(index);
        self.focus_requested = false;
        self.captured |= bit;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::*;
    fn event(keycode: u16, kind: Kind, flags: u64) -> KeyEvent {
        KeyEvent {
            keycode,
            kind,
            flags,
            synthetic: false,
        }
    }
    fn held() -> Selection {
        let mut s = Selection {
            count: 2,
            ..Default::default()
        };
        assert!(!s.filter(event(58, FlagsChanged, OPTION | LEFT)));
        s
    }
    #[test]
    fn both_release_orders_and_reselection() {
        for option_first in [false, true] {
            let mut s = held();
            assert!(s.filter(event(19, Down, OPTION)));
            assert!(s.filter(event(19, Repeat, OPTION)));
            assert_eq!(s.selected, Some(1));
            assert!(!s.filter(event(18, Down, OPTION)));
            assert!(!s.filter(event(18, Up, OPTION)));
            if option_first {
                assert!(!s.filter(event(58, FlagsChanged, 0)));
                assert_eq!(s.selected, None);
            }
            assert!(s.filter(event(19, Up, 0)));
            assert_eq!(s.selected, None);
            assert_eq!(s.filter(event(18, Down, OPTION)), !option_first);
        }
    }
    #[test]
    fn invalid_modifiers_and_unselected_arrow_pass() {
        let mut s = held();
        for extra in [SHIFT, 1 << 18, 1 << 20, RIGHT] {
            assert!(!s.filter(event(18, Down, OPTION | extra)));
        }
        assert!(!s.filter(event(20, Down, OPTION)));
        assert!(!s.filter(event(123, Down, OPTION)));
        assert!(!s.filter(event(18, Repeat, OPTION)));
        assert_eq!(s.selected, None);
    }
    #[test]
    fn arrows_and_jl_are_equivalent_and_shift_passes() {
        let mut s = held();
        for code in [123, 124, 38, 37] {
            assert!(!s.filter(event(code, Down, OPTION)));
            assert!(!s.filter(event(code, Up, OPTION)));
        }
        assert!(!s.filter(event(18, Down, OPTION | SHIFT)));
        assert!(!s.filter(event(18, Up, OPTION | SHIFT)));
        assert!(s.filter(event(18, Down, OPTION)));
        for code in [123, 124, 38, 37, 34] {
            assert!(!s.filter(event(code, Down, OPTION | SHIFT)));
            assert!(!s.filter(event(code, Repeat, OPTION | SHIFT)));
            assert!(!s.filter(event(code, Up, OPTION | SHIFT)));
        }
        assert!(s.steps.is_empty());
        for (code, arrow) in [(123, 123), (124, 124), (38, 123), (37, 124)] {
            assert!(s.filter(event(code, Down, OPTION)));
            // Even if Shift is pressed mid-key, we still own its release.
            assert!(s.filter(event(code, Repeat, OPTION | SHIFT)));
            assert!(s.filter(event(code, Up, OPTION | SHIFT)));
            assert_eq!(s.steps.pop_front().unwrap().key, arrow);
        }
        assert!(!s.filter(event(34, Down, OPTION | SHIFT)));
        assert!(!s.filter(event(34, Up, OPTION | SHIFT)));
        assert!(s.filter(event(34, Down, OPTION)));
        assert_eq!(s.steps.pop_front().unwrap().key, 34);
        assert!(s.filter(event(34, Up, 0)));
        assert!(s.filter(event(18, Up, 0)));
        assert!(!s.filter(event(37, Down, OPTION)));
    }
    #[test]
    fn i_works_without_direction_and_finishes_until_release() {
        let mut s = held();
        assert!(!s.filter(event(34, Down, OPTION)));
        assert!(s.filter(event(18, Down, OPTION)));
        assert!(s.filter(event(34, Down, OPTION)));
        assert_eq!(s.steps.pop_front().unwrap().key, 34);
        // No directions or unrelated global shortcuts while I is pending.
        for code in [38, 37, 123, 124, 14, 0, 1, 19] {
            assert!(s.filter(event(code, Down, OPTION)));
            assert!(s.filter(event(code, Up, OPTION)));
        }
        assert!(s.steps.is_empty());
        let press = s.press;
        s.finish_focus(press, true);
        assert_eq!(s.selected, None);
        assert!(s.filter(event(34, Repeat, OPTION)));
        assert!(s.filter(event(34, Up, OPTION)));
        assert!(s.filter(event(37, Down, OPTION)));
        assert!(s.filter(event(37, Up, OPTION)));
        assert!(s.steps.is_empty());
        assert!(s.filter(event(18, Up, OPTION)));
        assert!(!s.filter(event(34, Down, OPTION)));
        assert!(!s.filter(event(37, Down, OPTION)));
        assert!(s.filter(event(19, Down, OPTION)));
    }
    #[test]
    fn failed_focus_can_retry_and_old_completion_cannot_close_new_selection() {
        let mut s = held();
        assert!(s.filter(event(18, Down, OPTION)));
        assert!(s.filter(event(34, Down, OPTION)));
        let press = s.press;
        s.steps.clear();
        s.finish_focus(press, false);
        assert_eq!(s.selected, Some(0));
        assert!(s.filter(event(34, Up, OPTION)));
        assert!(s.filter(event(34, Down, OPTION)));
        assert_eq!(s.steps.pop_front().unwrap().key, 34);
        assert!(s.filter(event(18, Up, OPTION)));
        assert!(s.filter(event(19, Down, OPTION)));
        s.finish_focus(press, true);
        assert_eq!(s.selected, Some(1));
    }
    #[test]
    fn aborted_selection_cannot_trigger_standalone_i_or_l() {
        let mut s = held();
        assert!(s.filter(event(18, Down, OPTION)));
        s.invalidate();
        for code in [34, 37, 38, 123, 124] {
            assert!(s.filter(event(code, Down, OPTION)));
            assert!(s.filter(event(code, Up, OPTION)));
        }
        assert!(s.steps.is_empty());
        assert!(s.filter(event(18, Up, OPTION)));
        assert!(!s.filter(event(34, Down, OPTION)));
        assert!(!s.filter(event(37, Down, OPTION)));
    }
    #[test]
    fn layout_change_cancels_and_pairs_release() {
        let mut s = held();
        assert!(s.filter(event(19, Down, OPTION)));
        s.invalidate();
        s.count = 1;
        assert_eq!(s.selected, None);
        assert!(s.filter(event(19, Up, OPTION)));
        assert!(!s.filter(event(19, Down, OPTION)));
        assert!(s.filter(event(18, Down, OPTION)));
        s.reset();
        assert_eq!(s.selected, None);
        assert!(!s.filter(event(18, Up, 0)));
    }
}
