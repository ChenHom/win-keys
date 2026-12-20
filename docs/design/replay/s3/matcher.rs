use std::cell::RefCell;
use win_keys::hotkeys::{Hotkeys,KeyEvent,Kind,Decision,Action};
thread_local! {static KEYS: RefCell<Hotkeys> = RefCell::new(Hotkeys::default());}
#[unsafe(no_mangle)]
pub extern "C" fn decide(code:u16, flags:u64, kind:u8)->u8 {
    let kind=match kind {0=>Kind::Down, 1=>Kind::Repeat, 2=>Kind::Up, _=>Kind::FlagsChanged};
    KEYS.with(|keys| match keys.borrow_mut().handle(KeyEvent{keycode:code,flags,kind,synthetic:false}) {
        Decision::Pass=>0, Decision::Suppress=>1,
        Decision::Trigger(Action::OpenFinder)=>2,
        Decision::Trigger(Action::LockScreen)=>3,
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn reset_keys() {KEYS.with(|k| k.borrow_mut().reset())}
