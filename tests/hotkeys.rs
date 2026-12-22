use win_keys::hotkeys::{
    Action::{self, LockScreen, OpenFinder},
    Decision::{Pass, Suppress, Trigger},
    Hotkeys, KeyEvent,
    Kind::{self, Down, FlagsChanged, Repeat, Up},
};

// Fixtures use the Quartz flags and virtual key codes, without an event tap.
const E: u16 = 14;
const S: u16 = 1;
const I: u16 = 34;
const A: u16 = 0;
const L: u16 = 37;
const SHORTCUTS: [(u16, Action); 5] = [
    (E, OpenFinder),
    (S, Action::Sleep),
    (I, Action::Settings),
    (A, Action::AppleMenu),
    (L, LockScreen),
];
const OPTION: u64 = 1 << 19;
const CONTROL: u64 = 1 << 18;
const COMMAND: u64 = 1 << 20;
const SHIFT: u64 = 1 << 17;

fn key(keycode: u16, kind: Kind, flags: u64) -> KeyEvent {
    KeyEvent {
        keycode,
        kind,
        flags,
        synthetic: false,
    }
}

#[test]
fn either_option_triggers_once_even_if_option_is_released_first() {
    for (code, action) in SHORTCUTS {
        for (option_key, flags) in [(58, OPTION | 0x20), (61, OPTION | 0x40)] {
            let mut keys = Hotkeys::default();
            assert_eq!(keys.handle(key(option_key, FlagsChanged, flags)), Pass);
            assert_eq!(keys.handle(key(code, Down, flags)), Trigger(action));
            assert_eq!(keys.handle(key(code, Repeat, flags)), Suppress);
            assert_eq!(keys.handle(key(option_key, FlagsChanged, 0)), Pass);
            assert_eq!(keys.handle(key(code, Repeat, 0)), Suppress);
            assert_eq!(keys.handle(key(code, Up, 0)), Suppress);
            assert_eq!(keys.handle(key(code, Down, 0)), Pass);
            assert_eq!(keys.handle(key(code, Up, 0)), Pass);
        }
    }
}

#[test]
fn releasing_the_letter_rearms_it_while_option_stays_down() {
    let mut keys = Hotkeys::default();
    for (code, action) in SHORTCUTS {
        for _ in 0..2 {
            assert_eq!(keys.handle(key(code, Down, OPTION)), Trigger(action));
            assert_eq!(keys.handle(key(code, Down, OPTION)), Suppress);
            assert_eq!(keys.handle(key(code, Up, OPTION)), Suppress);
        }
    }
}

#[test]
fn only_option_matches_across_keyboard_flag_combinations() {
    for (code, action) in SHORTCUTS {
        for bits in 0..=255u64 {
            let mut keys = Hotkeys::default();
            let flags = bits << 16;
            let (first, rest) = if flags == OPTION {
                (Trigger(action), Suppress)
            } else {
                (Pass, Pass)
            };
            assert_eq!(keys.handle(key(code, Down, flags)), first, "{flags:#x}");
            assert_eq!(keys.handle(key(code, Repeat, OPTION)), rest, "{flags:#x}");
            assert_eq!(keys.handle(key(code, Up, OPTION)), rest, "{flags:#x}");
        }
    }
}

#[test]
fn late_option_does_not_capture_a_passed_press() {
    let mut keys = Hotkeys::default();
    for (code, action) in SHORTCUTS {
        for flags in [0, OPTION | SHIFT, OPTION | CONTROL, OPTION | COMMAND] {
            assert_eq!(keys.handle(key(code, Down, flags)), Pass);
            assert_eq!(keys.handle(key(58, FlagsChanged, OPTION)), Pass);
            assert_eq!(keys.handle(key(code, Repeat, OPTION)), Pass);
            assert_eq!(keys.handle(key(code, Down, OPTION)), Pass);
            assert_eq!(keys.handle(key(code, Up, OPTION)), Pass);
            assert_eq!(keys.handle(key(code, Down, OPTION)), Trigger(action));
            assert_eq!(keys.handle(key(code, Up, 0)), Suppress);
        }
    }
}

#[test]
fn overlapping_shortcuts_keep_independent_release_pairs() {
    let mut keys = Hotkeys::default();
    assert_eq!(keys.handle(key(E, Down, OPTION)), Trigger(OpenFinder));
    assert_eq!(keys.handle(key(L, Down, OPTION)), Trigger(LockScreen));
    assert_eq!(keys.handle(key(E, Repeat, OPTION | SHIFT)), Suppress);
    assert_eq!(keys.handle(key(E, Up, SHIFT)), Suppress);
    assert_eq!(keys.handle(key(E, Down, 0)), Pass);
    assert_eq!(keys.handle(key(L, Repeat, 0)), Suppress);
    assert_eq!(keys.handle(key(L, Up, 0)), Suppress);
    assert_eq!(keys.handle(key(E, Up, 0)), Pass);
}

#[test]
fn number_arrow_and_native_shortcuts_pass_even_during_a_captured_press() {
    let mut keys = Hotkeys::default();
    assert_eq!(keys.handle(key(E, Down, OPTION)), Trigger(OpenFinder));
    // Option + 2 + arrows, Control + arrows, ZoomIt, and native lock.
    for (code, kind, flags) in [
        (19, Down, OPTION),
        (124, Down, OPTION),
        (124, Up, OPTION),
        (123, Down, OPTION),
        (123, Up, OPTION),
        (19, Up, OPTION),
        (123, Down, CONTROL),
        (123, Up, CONTROL),
        (124, Down, CONTROL),
        (124, Up, CONTROL),
        (18, Down, CONTROL),
        (18, Up, CONTROL),
        (12, Down, CONTROL | COMMAND),
        (12, Up, CONTROL | COMMAND),
    ] {
        assert_eq!(keys.handle(key(code, kind, flags)), Pass);
    }
    assert_eq!(keys.handle(key(E, Up, 0)), Suppress);
}

#[test]
fn all_other_virtual_keys_pass_with_option() {
    let mut keys = Hotkeys::default();
    for code in 0..=u16::MAX {
        if !SHORTCUTS.iter().any(|&(key, _)| key == code) {
            for kind in [Down, Repeat, Up] {
                assert_eq!(
                    keys.handle(key(code, kind, OPTION)),
                    Pass,
                    "{code} {kind:?}"
                );
            }
        }
    }
}

#[test]
fn synthetic_events_neither_trigger_nor_release_physical_keys() {
    let mut keys = Hotkeys::default();
    for (code, action) in SHORTCUTS {
        let synthetic = |kind| KeyEvent {
            synthetic: true,
            ..key(code, kind, OPTION)
        };
        assert_eq!(keys.handle(synthetic(Down)), Pass);
        assert_eq!(keys.handle(key(code, Down, OPTION)), Trigger(action));
        for kind in [Down, Repeat, Up] {
            assert_eq!(keys.handle(synthetic(kind)), Pass);
        }
        assert_eq!(keys.handle(key(code, Repeat, 0)), Suppress);
        assert_eq!(keys.handle(key(code, Up, 0)), Suppress);
    }
}

#[test]
fn reset_forgets_both_keys_and_orphan_events_pass() {
    let mut keys = Hotkeys::default();
    assert_eq!(keys.handle(key(E, Down, OPTION)), Trigger(OpenFinder));
    assert_eq!(keys.handle(key(L, Down, OPTION)), Trigger(LockScreen));
    keys.reset();
    for (code, action) in SHORTCUTS {
        assert_eq!(keys.handle(key(code, Repeat, OPTION)), Pass);
        assert_eq!(keys.handle(key(code, Up, OPTION)), Pass);
        assert_eq!(keys.handle(key(code, Down, OPTION)), Trigger(action));
        assert_eq!(keys.handle(key(code, Up, 0)), Suppress);
        assert_eq!(keys.handle(key(code, Up, 0)), Pass);
    }
}

#[test]
fn a_fresh_press_after_reset_does_not_require_a_missing_key_up() {
    let mut keys = Hotkeys::default();
    assert_eq!(keys.handle(key(E, Down, 0)), Pass);
    assert_eq!(keys.handle(key(L, Down, OPTION)), Trigger(LockScreen));
    keys.reset();
    assert_eq!(keys.handle(key(E, Down, OPTION)), Trigger(OpenFinder));
    assert_eq!(keys.handle(key(L, Down, 0)), Pass);
    assert_eq!(keys.handle(key(L, Up, 0)), Pass);
    assert_eq!(keys.handle(key(E, Up, 0)), Suppress);
}
