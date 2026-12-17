// Only normalized shortcut keys cross the bridge. The tap and state live on the main thread.
use crate::{
    control_arrow,
    gesture::{Action::*, Gesture, Key},
    wait, CGEventPost, Event,
};
use std::cell::RefCell;
thread_local! { static STATE: RefCell<Gesture> = RefCell::new(Gesture::default()); }
extern "C" {
    fn schedule_step(n: u8, key: u16, first: bool);
    fn finish_session();
}
#[no_mangle]
extern "C" fn shortcut(code: u16, down: bool, extra: bool, screens: u8, repeat: bool) -> bool {
    let key = match code {
        58 => Key::LeftOption,
        61 => Key::RightOption,
        123 | 124 => Key::Arrow(code),
        _ => match [18, 19, 20, 21, 23, 22, 26, 28, 25]
            .iter()
            .position(|&k| k == code)
        {
            Some(i) => Key::Number(i as u8 + 1),
            None => Key::Other,
        },
    };
    let result = STATE.with(|cell| {
        let mut g = cell.borrow_mut();
        if screens == 0 {
            return g.topology_changed();
        }
        if repeat && !g.owns(key) {
            return Pass;
        }
        g.input(key, down, extra, screens)
    });
    match result {
        Pass => false,
        Suppress => true,
        Begin(n, k) | Step(n, k) => {
            unsafe { schedule_step(n, k, matches!(result, Begin(..))) };
            true
        }
        Restore { suppress_release } => {
            unsafe { finish_session() };
            suppress_release
        }
    }
}
#[no_mangle]
extern "C" fn post_step(key: u16) -> bool {
    let Some(events) = control_arrow(key) else {
        return false;
    };
    for event in events {
        unsafe { CGEventPost(0, event.0 as Event) };
        wait(40);
    }
    true
}
