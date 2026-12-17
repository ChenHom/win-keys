#![cfg_attr(hotkeys, allow(dead_code))]
use std::{ffi::c_void, thread::sleep, time::Duration};
type Event = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Point {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Rect {
    origin: Point,
    size: Point,
}
#[link(name = "CoreFoundation", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
    fn CGGetActiveDisplayList(n: u32, ids: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(id: u32) -> Rect;
    fn CGEventCreate(source: Event) -> Event;
    fn CGEventGetLocation(e: Event) -> Point;
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGWarpMouseCursorPosition(p: Point) -> i32;
    fn CGEventCreateKeyboardEvent(source: Event, key: u16, down: bool) -> Event;
    fn CGEventSetFlags(e: Event, flags: u64);
    fn CGEventSetIntegerValueField(e: Event, field: u32, value: i64);
    fn CGEventPost(tap: u32, e: Event);
    fn CFRelease(e: Event);
}
fn wait(ms: u64) {
    sleep(Duration::from_millis(ms))
}
fn mouse() -> Point {
    unsafe {
        let e = CGEventCreate(std::ptr::null_mut());
        assert!(!e.is_null());
        let p = CGEventGetLocation(e);
        CFRelease(e);
        p
    }
}
fn idle() -> bool {
    unsafe {
        (0..5).all(|b| !CGEventSourceButtonState(0, b))
            && CGEventSourceFlagsState(0) & 0x1e0000 == 0
    }
}
fn displays() -> Vec<Rect> {
    unsafe {
        let mut ids = [0; 16];
        let mut count = 0;
        assert_eq!(CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count), 0);
        let mut screens: Vec<_> = ids[..count as usize]
            .iter()
            .map(|&id| CGDisplayBounds(id))
            .collect();
        screens.sort_by_key(|r| (r.origin.x as i32, r.origin.y as i32));
        screens
    }
}
impl Rect {
    fn contains(self, p: Point) -> bool {
        p.x >= self.origin.x
            && p.y >= self.origin.y
            && p.x < self.origin.x + self.size.x
            && p.y < self.origin.y + self.size.y
    }
    fn center(self) -> Point {
        Point {
            x: self.origin.x + self.size.x / 2.,
            y: self.origin.y + self.size.y / 2.,
        }
    }
}
fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < 1. && (a.y - b.y).abs() < 1.
}
// Prepare the complete chord before posting Control down.
const CONTROL: u64 = 1 << 18;
const ARROW_FLAGS: u64 = CONTROL | (1 << 21) | (1 << 23); // NumericPad, SecondaryFn
const LEFT_CONTROL: u16 = 59;
struct KeyEvent(Event);
impl Drop for KeyEvent {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
fn control_arrow(key: u16) -> Option<[KeyEvent; 4]> {
    if !matches!(key, 123 | 124) {
        return None;
    }
    let make = |code, down, flags| unsafe {
        let e = CGEventCreateKeyboardEvent(std::ptr::null_mut(), code, down);
        if e.is_null() {
            return None;
        }
        CGEventSetFlags(e, flags);
        CGEventSetIntegerValueField(e, 42, 0x574b504f);
        Some(KeyEvent(e))
    };
    Some([
        make(LEFT_CONTROL, true, CONTROL)?,
        make(key, true, ARROW_FLAGS)?,
        make(key, false, ARROW_FLAGS)?,
        make(LEFT_CONTROL, false, 0)?,
    ])
}
#[cfg(not(hotkeys))]
fn send(key: u16) {
    let Some(chord) = control_arrow(key) else {
        eprintln!("event creation failed");
        return;
    };
    for event in chord {
        unsafe { CGEventPost(0, event.0) };
        wait(40);
    }
    eprintln!("posted control arrow {key}");
}
#[cfg(test)]
mod tests {
    use super::*;
    extern "C" {
        fn CGEventGetFlags(e: Event) -> u64;
        fn CGEventGetType(e: Event) -> u32;
        fn CGEventGetIntegerValueField(e: Event, field: u32) -> i64;
    }
    #[test]
    fn balanced_control_and_arrow_without_posting() {
        for key in [123, 124] {
            let expected = [
                (12, 59, CONTROL),
                (10, key, ARROW_FLAGS),
                (11, key, ARROW_FLAGS),
                (12, 59, 0),
            ];
            for (event, (kind, code, flags)) in control_arrow(key).unwrap().iter().zip(expected) {
                unsafe {
                    assert_eq!(CGEventGetType(event.0), kind);
                    assert_eq!(CGEventGetIntegerValueField(event.0, 9), code as i64);
                    assert_eq!(CGEventGetFlags(event.0), flags);
                }
            }
        }
        assert!(control_arrow(0).is_none());
    }
}
#[cfg(not(hotkeys))]
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let allowed = unsafe { CGPreflightPostEventAccess() };
    eprintln!(
        "post={allowed} screens={:?} cursor={:?}",
        displays(),
        mouse()
    );
    if args == ["--request"] {
        if !allowed {
            eprintln!("granted={}", unsafe { CGRequestPostEventAccess() })
        }
        return;
    }
    if args.is_empty() {
        return;
    }
    let manual = args == ["2", "manual"];
    if !allowed && !manual {
        eprintln!("No event access. Cursor unchanged.");
        std::process::exit(2)
    }
    let [index, dir] = args.as_slice() else {
        panic!("expected screen number and left/right")
    };
    let n = index.parse::<usize>().unwrap().checked_sub(1).unwrap();
    let key = match dir.as_str() {
        "left" => 123,
        "right" => 124,
        "manual" if manual => 0,
        _ => panic!("left/right"),
    };
    let target = displays()[n].center();
    let origin = mouse();
    assert!(idle() && !displays()[n].contains(origin));
    assert_eq!(unsafe { CGWarpMouseCursorPosition(target) }, 0);
    wait(180);
    if idle()
        && near(mouse(), target)
        && displays().get(n).is_some_and(|s| near(s.center(), target))
    {
        if manual {
            eprintln!("Manual test: 12 seconds. No keys sent.");
            wait(12000);
        } else {
            send(key);
            wait(950);
        }
    } else {
        eprintln!("skipped key")
    }
    if near(mouse(), target)
        && (0..5).all(|b| unsafe { !CGEventSourceButtonState(0, b) })
        && displays().iter().any(|s| s.contains(origin))
    {
        assert_eq!(unsafe { CGWarpMouseCursorPosition(origin) }, 0);
    }
    eprintln!("cursor after={:?} idle={}", mouse(), idle());
}

#[cfg(any(test, hotkeys))]
mod gesture;
#[cfg(hotkeys)]
mod session;
