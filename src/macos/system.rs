//! Fixed native actions, called only after the event tap returns.
use win_keys::hotkeys::Action;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMFindPowerManagement(port: u32) -> u32;
    fn IOPMSleepSystem(connection: u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
}

unsafe extern "C" {
    fn win_keys_open_settings();
    fn win_keys_open_apple_menu();
}

fn sleep() {
    // IOPMLib.h: the console user can request system sleep without sudo.
    unsafe {
        let connection = IOPMFindPowerManagement(0);
        if connection == 0 {
            eprintln!("power management unavailable");
            return;
        }
        let status = IOPMSleepSystem(connection);
        IOServiceClose(connection);
        if status != 0 {
            eprintln!("system sleep request failed ({status})");
        }
    }
}

pub(super) fn perform(action: Action) {
    match action {
        Action::Settings => unsafe { win_keys_open_settings() },
        Action::AppleMenu => unsafe { win_keys_open_apple_menu() },
        Action::Sleep => sleep(),
        Action::OpenFinder | Action::LockScreen => unreachable!("handled by tagged events"),
    }
}
