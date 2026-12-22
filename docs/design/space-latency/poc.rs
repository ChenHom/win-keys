#![allow(dead_code, non_snake_case)]
extern crate self as win_keys;
mod hotkeys;
mod selection;
mod spaces;
use hotkeys::{KeyEvent, Kind::*};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};
thread_local! {
 static TIME:Cell<u64>=Cell::new(0);
 static OUT:RefCell<Vec<u64>>=RefCell::default();
 static RESTORES:RefCell<Vec<u64>>=RefCell::default();
}
struct Instant;
impl Instant {
    fn now() -> Duration {
        Duration::from_millis(TIME.get())
    }
}
mod monitors {
    pub type Bounds = u32;
    pub struct Display {
        pub id: u32,
        pub bounds: Bounds,
    }
    pub struct Screens {
        pub displays: Vec<Display>,
    }
}
const HID: u32 = 0;
struct Owned(u16, bool);
impl Owned {
    fn raw(&self) -> (u16, bool) {
        (self.0, self.1)
    }
}
fn tagged_event(k: u16, d: bool, _: u64, _: i64) -> Result<Owned, &'static str> {
    Ok(Owned(k, d))
}
unsafe fn CGEventPost(_: u32, (key, down): (u16, bool)) {
    if key != 59 && down {
        OUT.with_borrow_mut(|v| v.push(TIME.get()))
    }
}
unsafe fn win_keys_begin_step(_: u32, _: u32) -> bool {
    true
}
unsafe fn win_keys_step_safe() -> bool {
    true
}
unsafe fn win_keys_end_step(_: bool, _: bool) {
    RESTORES.with_borrow_mut(|v| v.push(TIME.get()))
}
#[derive(Default)]
struct Shortcuts {
    selection: selection::Selection,
}
#[derive(Default)]
struct Session {
    shortcuts: RefCell<Shortcuts>,
}
fn replay(name: &str, inputs: &[u64], reselect: bool, immediate: bool) -> Vec<u64> {
    let mut switch = spaces::Switcher::default();
    let session = Session::default();
    let screens = monitors::Screens {
        displays: vec![monitors::Display { id: 1, bounds: 0 }],
    };
    session.shortcuts.borrow_mut().selection.count = 1;
    let key = |keycode, kind| {
        session.shortcuts.borrow_mut().selection.filter(KeyEvent {
            keycode,
            kind,
            flags: 1 << 19,
            synthetic: false,
        })
    };
    key(58, FlagsChanged);
    key(18, Down);
    let mut next = 0;
    let mut accepted = vec![];
    for t in 0..20000u64 {
        TIME.set(t);
        let mut wake = false;
        if inputs.contains(&t) {
            if reselect && t > 0 {
                key(18, Down);
            }
            let count = || session.shortcuts.borrow().selection.steps.len();
            let n = count();
            assert!(key(124, Down));
            if count() > n {
                accepted.push(t)
            }
            wake = true;
        }
        if t >= 20 && inputs.contains(&(t - 20)) {
            key(124, Up);
            wake = true;
        }
        if t >= 40 && inputs.contains(&(t - 40)) && (reselect || inputs.last() == Some(&(t - 40))) {
            key(18, Up);
            wake = true;
        }
        if t >= next || wake {
            switch.tick(&session, &screens).unwrap();
            if immediate
                && !switch.active()
                && !session.shortcuts.borrow().selection.steps.is_empty()
            {
                switch.tick(&session, &screens).unwrap();
            }
            next = t + if switch.active() { 10 } else { 250 };
        }
    }
    let out = OUT.take();
    assert_eq!(accepted.len(), out.len());
    let lag: Vec<_> = out.iter().zip(&accepted).map(|(a, b)| a - b).collect();
    println!(
        "{name}: input={inputs:?} posted={out:?} lag={lag:?} restore={:?} dropped={}",
        RESTORES.take(),
        inputs.len() - out.len()
    );
    lag
}
fn main() {
    assert_eq!(replay("isolated", &[0], false, false), [220]);
    assert_eq!(
        replay("burst", &[0, 150, 300], false, false),
        [220, 1180, 2140]
    );
    assert_eq!(replay("reselect", &[0, 300], true, false), [220, 1460]);
    assert_eq!(
        replay("reselect-immediate", &[0, 300], true, true),
        [220, 1210]
    );
    replay(
        "saturation",
        &[0, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1000],
        false,
        false,
    );
}
