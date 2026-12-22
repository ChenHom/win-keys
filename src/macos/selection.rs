//! Only physical presses that we claimed may consume repeats and releases.
use std::collections::VecDeque;
use win_keys::hotkeys::{KeyEvent, Kind};

const DIGITS: [u16; 9] = [18, 19, 20, 21, 23, 22, 26, 28, 25];
const LEFT_OPTION: u16 = 58;
const OPTION: u64 = 1 << 19;
const LEFT: u64 = 0x20;
const RIGHT: u64 = 0x40;
const EXTRA: u64 = (1 << 17) | (1 << 18) | (1 << 20) | RIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub index: usize,
    pub press: u64,
    pub key: u16,
}

#[derive(Default)]
pub(super) struct Selection {
    pub count: usize,
    pub selected: Option<usize>,
    pub steps: VecDeque<Step>,
    pub press: u64,
    pub cancelled: bool,
    left: bool,
    captured: u16,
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
            }
            return true;
        }
        if key.kind != Kind::Down || !self.left || flags & (OPTION | EXTRA) != OPTION {
            return false;
        }
        if index >= 9 {
            let Some(index) = self.selected else {
                return false;
            };
            // Bound the backlog when physical presses outpace the system animation.
            if self.steps.len() < 8 {
                self.steps.push_back(Step {
                    index,
                    press: self.press,
                    key: key.keycode,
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
        for extra in [1 << 17, 1 << 18, 1 << 20, RIGHT] {
            assert!(!s.filter(event(18, Down, OPTION | extra)));
        }
        assert!(!s.filter(event(20, Down, OPTION)));
        assert!(!s.filter(event(123, Down, OPTION)));
        assert!(!s.filter(event(18, Repeat, OPTION)));
        assert_eq!(s.selected, None);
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
