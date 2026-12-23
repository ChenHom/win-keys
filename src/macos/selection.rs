//! Only physical presses that we claimed may consume repeats and releases.
use super::monitors::Target;
use std::collections::VecDeque;
use win_keys::hotkeys::{KeyEvent, Kind};

const DIGITS: [u16; 9] = [18, 19, 20, 21, 23, 22, 26, 28, 25];
const LEFT_OPTION: u16 = 58;
const OPTION: u64 = 1 << 19;
const LEFT: u64 = 0x20;
const RIGHT: u64 = 0x40;
const EXTRA: u64 = (1 << 17) | (1 << 18) | (1 << 20) | RIGHT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    pub target: Target,
    pub press: u64,
    pub key: u16,
}

#[derive(Default)]
pub(super) struct Selection {
    pub selected: Option<Target>,
    pub steps: VecDeque<Step>,
    pub press: u64,
    pub cancelled: bool,
    left: bool,
    captured: u16,
}

impl Selection {
    pub fn reset(&mut self) {
        *self = Self {
            press: self.press,
            cancelled: true,
            ..Self::default()
        };
    }

    pub fn invalidate(&mut self) {
        // Keep ownership of previously swallowed keys until their matching up.
        self.selected = None;
        self.steps.clear();
        self.cancelled = true;
    }

    pub fn cancel_stale(&mut self, generation: u64) {
        if self.selected.is_some_and(|t| t.generation != generation) {
            self.invalidate();
        } else {
            self.steps.retain(|s| s.target.generation == generation);
        }
    }

    pub fn filter_with(
        &mut self,
        key: KeyEvent,
        resolve: impl FnOnce(usize) -> Option<Target>,
    ) -> bool {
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
            if key.kind == Kind::Repeat {
                return true;
            }
            self.captured &= !bit;
            if self.selected.is_some_and(|t| t.index == index) {
                if key.kind == Kind::Down {
                    // A new physical down (not autorepeat) proves we missed the up.
                    self.invalidate();
                } else {
                    self.selected = None;
                }
            }
            if key.kind == Kind::Up {
                return true;
            }
        }
        if key.kind != Kind::Down || !self.left || flags & (OPTION | EXTRA) != OPTION {
            return false;
        }
        if index >= 9 {
            let Some(target) = self.selected else {
                return false;
            };
            // Bound the backlog when physical presses outpace the system animation.
            if self.steps.len() < 8 {
                self.steps.push_back(Step {
                    target,
                    press: self.press,
                    key: key.keycode,
                });
            }
            self.captured |= bit;
            return true;
        }
        if self.selected.is_some() {
            return false;
        }
        let Some(target) = resolve(index) else {
            return false;
        };
        self.press = self.press.wrapping_add(1);
        self.selected = Some(target);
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
    impl Selection {
        fn filter(&mut self, key: KeyEvent) -> bool {
            self.filter_with(key, crate::macos::monitors::fixture)
        }
    }
    fn held() -> Selection {
        let mut s = Selection::default();
        assert!(!s.filter(event(58, FlagsChanged, OPTION | LEFT)));
        s
    }
    #[test]
    fn both_release_orders_and_reselection() {
        for option_first in [false, true] {
            let mut s = held();
            assert!(s.filter(event(19, Down, OPTION)));
            assert!(s.filter(event(19, Repeat, OPTION)));
            assert_eq!(s.selected.map(|t| t.index), Some(1));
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

        assert_eq!(s.selected, None);
        assert!(s.filter(event(19, Up, OPTION)));
        assert!(!s.filter_with(event(19, Down, OPTION), |_| None));
        assert!(s.filter(event(18, Down, OPTION)));
        s.reset();
        assert_eq!(s.selected, None);
        assert!(!s.filter(event(18, Up, 0)));
    }

    #[test]
    fn only_a_fresh_digit_resolves_and_retries_without_notifications() {
        let mut s = held();
        let down = event(18, Down, OPTION);
        let skip = |_| panic!("unexpected display lookup");
        assert!(!s.filter_with(event(18, Down, OPTION | RIGHT), skip));
        assert!(!s.filter_with(down, |_| None));
        assert!(!s.filter_with(event(18, Up, OPTION), skip));
        let mut display = crate::macos::monitors::fixture(0).unwrap();
        for id in [10, 21, 10] {
            display.id = id;
            display.bounds.x = f64::from(id) * 100.;
            assert!(s.filter_with(down, |_| Some(display)));
            assert_eq!(s.selected, Some(display));
            assert!(s.filter_with(event(18, Repeat, OPTION), skip));
            assert!(s.filter_with(event(124, Down, OPTION), skip));
            assert!(s.filter_with(event(124, Up, OPTION), skip));
            assert!(s.filter_with(event(18, Up, OPTION), skip));
            assert!(s.selected.is_none());
            assert_eq!(s.steps.pop_front().unwrap().target, display);
            assert!(s.steps.is_empty());
        }
    }

    #[test]
    fn interrupted_press_does_not_poison_the_next_one() {
        let mut s = held();
        for _ in 0..2 {
            assert!(s.filter(event(19, Down, OPTION)));
            assert!(s.filter(event(123, Down, OPTION)));
            s.cancel_stale(1);
            assert!(s.selected.is_none() && s.steps.is_empty());
            assert!(s.filter(event(123, Up, OPTION)));
            // No digit release reached the tap during reconfiguration.
        }
        assert!(s.filter(event(19, Down, OPTION)));
        assert_eq!(s.press, 3);
        s.invalidate(); // panel setup failed
        assert!(s.filter(event(19, Up, OPTION)));
        assert!(s.filter(event(19, Down, OPTION)));
        assert_eq!(s.press, 4);
    }

    #[test]
    fn stale_queued_step_cannot_cancel_new_selection() {
        let mut s = held();
        assert!(s.filter(event(18, Down, OPTION)));
        assert!(s.filter(event(124, Down, OPTION)));
        assert!(s.filter(event(18, Up, OPTION)));
        let mut new = crate::macos::monitors::fixture(0).unwrap();
        new.generation = 1;
        assert!(s.filter_with(event(18, Down, OPTION), |_| Some(new)));
        s.cancel_stale(1);
        assert_eq!(s.selected, Some(new));
        assert!(s.steps.is_empty());
    }
}
