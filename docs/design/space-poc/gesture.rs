// Prototype only. The caller supplies normalized input; no keyboard listener is installed.
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    LeftOption,
    RightOption,
    Number(u8),
    Arrow(u16),
    Other,
}
#[derive(Debug, PartialEq)]
pub(crate) enum Action {
    Pass,
    Suppress,
    Begin(u8, u16),
    Step(u8, u16),
    Restore { suppress_release: bool },
}
use self::Action::*;
use self::Key::*;

#[derive(Default)]
pub(crate) struct Gesture {
    left: bool,
    selected: Option<u8>,
    started: bool,
    swallowed: HashSet<Key>,
}
impl Gesture {
    pub(crate) fn owns(&self, key: Key) -> bool {
        self.swallowed.contains(&key)
    }
    fn exit(&mut self, otherwise: Action) -> Action {
        self.selected = None;
        if std::mem::take(&mut self.started) {
            Restore {
                suppress_release: otherwise == Suppress,
            }
        } else {
            otherwise
        }
    }

    // Restore on topology change requires the caller to validate saved coordinates.
    pub(crate) fn topology_changed(&mut self) -> Action {
        self.exit(Pass)
    }

    pub(crate) fn input(
        &mut self,
        key: Key,
        down: bool,
        extra_modifier: bool,
        screens: u8,
    ) -> Action {
        if key == LeftOption {
            self.left = down;
            // Option itself always passes through, including when it triggers restoration.
            return if down { Pass } else { self.exit(Pass) };
        }
        if !down {
            if !self.swallowed.remove(&key) {
                return Pass;
            }
            if let Number(n) = key {
                if self.selected == Some(n) {
                    return self.exit(Suppress);
                }
            }
            return Suppress;
        }
        if self.owns(key) {
            return Suppress;
        }
        if !self.left || extra_modifier {
            return Pass;
        }
        match key {
            Number(n) if (1..=9).contains(&n) && n <= screens && self.selected.is_none() => {
                self.selected = Some(n);
                self.swallowed.insert(key);
                Suppress
            }
            Arrow(k @ (123 | 124)) => {
                let Some(n) = self.selected else { return Pass };
                self.swallowed.insert(key);
                if std::mem::replace(&mut self.started, true) {
                    Step(n, k)
                } else {
                    Begin(n, k)
                }
            }
            _ => Pass,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn selected() -> Gesture {
        let mut g = Gesture::default();
        assert_eq!(g.input(LeftOption, true, false, 2), Pass);
        assert_eq!(g.input(Number(2), true, false, 2), Suppress);
        g
    }
    #[test]
    fn repeat_then_restore_once_in_either_order() {
        for first in [LeftOption, Number(2)] {
            let mut g = selected();
            for (k, expected) in [
                (124, Begin(2, 124)),
                (124, Step(2, 124)),
                (123, Step(2, 123)),
            ] {
                assert_eq!(g.input(Arrow(k), true, false, 2), expected);
                assert!(crate::control_arrow(k).is_some());
                assert_eq!(g.input(Arrow(k), true, false, 2), Suppress);
                assert_eq!(g.input(Arrow(k), false, false, 2), Suppress);
            }
            assert_eq!(
                g.input(first, false, false, 2),
                Restore {
                    suppress_release: first == Number(2)
                }
            );
            let (last, action) = if first == LeftOption {
                (Number(2), Suppress)
            } else {
                (LeftOption, Pass)
            };
            assert_eq!(g.input(last, false, false, 2), action);
            assert!(g.swallowed.is_empty());
            assert_eq!(g.input(Arrow(124), true, false, 2), Pass);
        }
    }
    #[test]
    fn no_arrow_no_restore() {
        let mut g = selected();
        assert_eq!(g.input(Number(2), true, false, 2), Suppress);
        assert_eq!(g.input(Number(2), false, false, 2), Suppress);
        assert_eq!(g.input(LeftOption, false, false, 2), Pass);
    }
    #[test]
    fn unmatched_inputs_pass() {
        let mut g = Gesture::default();
        for k in [
            RightOption,
            Number(2),
            Arrow(124),
            Other,
            LeftOption,
            Number(3),
            Number(0),
            Arrow(123),
        ] {
            assert_eq!(g.input(k, true, false, 2), Pass);
        }
        assert_eq!(g.input(Number(1), true, true, 2), Pass);
        assert_eq!(selected().input(Arrow(123), true, true, 2), Pass);
    }
    #[test]
    fn unplug_cancels_and_pairs_releases() {
        let mut g = selected();
        assert_eq!(g.input(Arrow(123), true, false, 2), Begin(2, 123));
        assert_eq!(
            g.topology_changed(),
            Restore {
                suppress_release: false
            }
        );
        assert_eq!(g.topology_changed(), Pass);
        assert_eq!(g.input(Arrow(123), false, false, 1), Suppress);
        assert_eq!(g.input(Arrow(124), true, false, 1), Pass);
        assert_eq!(g.input(Number(2), false, false, 1), Suppress);
        assert_eq!(g.input(LeftOption, false, false, 1), Pass);
    }
    #[test]
    fn release_before_arrow_up() {
        let mut g = selected();
        assert_eq!(g.input(Arrow(124), true, false, 2), Begin(2, 124));
        assert_eq!(
            g.input(LeftOption, false, false, 2),
            Restore {
                suppress_release: false
            }
        );
        assert_eq!(g.input(Arrow(124), false, false, 2), Suppress);
        assert_eq!(g.input(Number(2), false, false, 2), Suppress);
        assert!(g.swallowed.is_empty());
    }
}
