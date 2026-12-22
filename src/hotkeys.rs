//! Decide how to handle a key event without sending keys or running actions.

// HIToolbox/Events.h: virtual key positions, independent of the input method.
const E: u16 = 0x0e;
const S: u16 = 1;
const I: u16 = 34;
const A: u16 = 0;
const L: u16 = 0x25;

// CGEventTypes.h: bits 16..=23 cover keyboard modifiers and special keys.
// Ignore device-specific bits (including which side of Option is held).
const KEYBOARD_FLAGS: u64 = 0x00ff_0000;
const OPTION: u64 = 1 << 19;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Down,
    /// A key down with nonzero `kCGKeyboardEventAutorepeat`.
    Repeat,
    Up,
    FlagsChanged,
}

#[derive(Clone, Copy)]
pub struct KeyEvent {
    pub keycode: u16,
    /// The Quartz flags on this event. Modifier changes need no separate tracking.
    pub flags: u64,
    pub kind: Kind,
    /// Set by the caller for synthetic input, including our own posted events.
    pub synthetic: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    OpenFinder,
    Sleep,
    Settings,
    AppleMenu,
    LockScreen,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum Decision {
    Pass,
    Suppress,
    /// Suppress this key down and request the action once.
    Trigger(Action),
}

#[derive(Default, Eq, PartialEq)]
enum Press {
    #[default]
    Released,
    Passed,
    Captured,
}

impl Press {
    fn follow_up(&self) -> Decision {
        match self {
            Self::Captured => Decision::Suppress,
            Self::Passed | Self::Released => Decision::Pass,
        }
    }
}

/// Track each shortcut independently until its physical release.
#[derive(Default)]
pub struct Hotkeys {
    e: Press,
    s: Press,
    i: Press,
    a: Press,
    l: Press,
}

impl Hotkeys {
    pub fn handle(&mut self, event: KeyEvent) -> Decision {
        if event.synthetic {
            return Decision::Pass;
        }
        let (press, action) = match event.keycode {
            E => (&mut self.e, Action::OpenFinder),
            S => (&mut self.s, Action::Sleep),
            I => (&mut self.i, Action::Settings),
            A => (&mut self.a, Action::AppleMenu),
            L => (&mut self.l, Action::LockScreen),
            _ => return Decision::Pass,
        };

        // Only the first physical down decides who gets the whole press.
        match event.kind {
            Kind::Down if *press == Press::Released => {
                if event.flags & KEYBOARD_FLAGS == OPTION {
                    *press = Press::Captured;
                    Decision::Trigger(action)
                } else {
                    *press = Press::Passed;
                    Decision::Pass
                }
            }
            Kind::Down | Kind::Repeat => press.follow_up(),
            Kind::Up => std::mem::take(press).follow_up(),
            Kind::FlagsChanged => Decision::Pass,
        }
    }

    /// Forget captured presses if the tap might have missed a release.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
