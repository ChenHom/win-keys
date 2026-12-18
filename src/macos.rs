//! Session tap on the main run loop. Only the explicit startup probe posts events.
use std::{
    cell::Cell,
    ffi::c_void,
    ptr::{self, NonNull},
};

type Ref = *mut c_void;
type Callback = unsafe extern "C" fn(Ref, u32, Ref, Ref) -> Ref;

// CGEventTypes.h and HIToolbox/Events.h
const SESSION: u32 = 1;
const HEAD_INSERT: u32 = 0;
const ACTIVE: u32 = 0;
const DOWN: u32 = 10;
const UP: u32 = 11;
const TIMEOUT: u32 = 0xffff_fffe;
const USER_DISABLED: u32 = 0xffff_ffff;
const KEYCODE: u32 = 9;
const SOURCE_PID: u32 = 41;
const USER_DATA: u32 = 42;
const F20: u16 = 0x5a;
const PROBE_TAG: i64 = 0x574b_5052;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> u8;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGEventTapCreate(
        location: u32,
        place: u32,
        options: u32,
        mask: u64,
        callback: Callback,
        context: Ref,
    ) -> Ref;
    fn CGEventTapIsEnabled(tap: Ref) -> bool;
    fn CGEventCreateKeyboardEvent(source: Ref, code: u16, down: bool) -> Ref;
    fn CGEventSetFlags(event: Ref, flags: u64);
    fn CGEventSetIntegerValueField(event: Ref, field: u32, value: i64);
    fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    fn CGEventPost(location: u32, event: Ref);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    fn CFMachPortInvalidate(port: Ref);
    fn CFRunLoopGetCurrent() -> Ref;
    static kCFRunLoopDefaultMode: Ref;
    fn CFRunLoopAddSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRemoveSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRunInMode(mode: Ref, seconds: f64, return_after_source: u8) -> i32;
    fn CFRunLoopRun();
    fn CFRunLoopStop(run_loop: Ref);
    fn CFRelease(object: Ref);
}

struct Owned(NonNull<c_void>);

impl Owned {
    // Only called with the +1 references returned by Create functions.
    fn new(raw: Ref, error: &'static str) -> Result<Self, &'static str> {
        NonNull::new(raw).map(Self).ok_or(error)
    }
    fn raw(&self) -> Ref {
        self.0.as_ptr()
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.raw()) }
    }
}

pub fn access() -> (bool, bool) {
    // Both checks are non-prompting and apply only to the caller.
    unsafe { (AXIsProcessTrusted() != 0, CGPreflightPostEventAccess()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    PassThrough,
    AwaitDown,
    AwaitUp,
    Complete,
    Disabled,
    OutOfOrder,
}

impl State {
    fn pending(self) -> bool {
        matches!(self, Self::AwaitDown | Self::AwaitUp)
    }

    fn received(self, kind: u32) -> Self {
        match (self, kind) {
            (Self::AwaitDown, DOWN) => Self::AwaitUp,
            (Self::AwaitUp, UP) => Self::Complete,
            _ => Self::OutOfOrder,
        }
    }
}

fn is_probe(field: impl Fn(u32) -> i64) -> bool {
    field(USER_DATA) == PROBE_TAG
        && field(SOURCE_PID) == i64::from(std::process::id())
        && field(KEYCODE) == i64::from(F20)
}

// Called serially on the run loop that owns the Cell. The source is removed
// and the port invalidated before the Cell leaves scope. Borrowed events
// belong to CoreGraphics. Returning null filters only the probe's own pair.
unsafe extern "C" fn handle(_: Ref, kind: u32, event: Ref, context: Ref) -> Ref {
    let state = unsafe { &*context.cast::<Cell<State>>() };
    if matches!(kind, TIMEOUT | USER_DISABLED) {
        state.set(State::Disabled);
        unsafe { CFRunLoopStop(CFRunLoopGetCurrent()) };
        return event;
    }
    if !state.get().pending() || event.is_null() || !matches!(kind, DOWN | UP) {
        return event;
    }
    if !is_probe(|key| unsafe { CGEventGetIntegerValueField(event, key) }) {
        return event;
    }
    let next = state.get().received(kind);
    state.set(next);
    if !next.pending() {
        unsafe { CFRunLoopStop(CFRunLoopGetCurrent()) };
    }
    ptr::null_mut()
}

fn probe_event(down: bool) -> Result<Owned, &'static str> {
    unsafe {
        let event = Owned::new(
            CGEventCreateKeyboardEvent(ptr::null_mut(), F20, down),
            "cannot create probe event",
        )?;
        CGEventSetFlags(event.raw(), 0);
        CGEventSetIntegerValueField(event.raw(), USER_DATA, PROBE_TAG);
        Ok(event)
    }
}

fn serve(tap: &Owned, state: &Cell<State>, probe: bool) -> Result<(), &'static str> {
    if !unsafe { CGEventTapIsEnabled(tap.raw()) } {
        return Err("session tap disabled at startup");
    }
    if probe {
        let pair = [probe_event(true)?, probe_event(false)?];
        if unsafe { IsSecureEventInputEnabled() } != 0 {
            return Err("Secure Input active, probe skipped. Retry after leaving secure input.");
        }
        state.set(State::AwaitDown);
        unsafe {
            for event in pair {
                CGEventPost(SESSION, event.raw());
            }
            CFRunLoopRunInMode(kCFRunLoopDefaultMode, 2.0, 0);
        }
        match state.get() {
            State::Complete => (),
            State::Disabled => return Err("session tap disabled during probe"),
            State::OutOfOrder => return Err("unexpected probe event order"),
            _ => return Err("probe incomplete or timed out"),
        }
        state.set(State::PassThrough);
        eprintln!(
            "pid={} probe=passed down+up intercepted",
            std::process::id()
        );
    }
    eprintln!("pid={} tap=active mode=pass-through", std::process::id());
    unsafe { CFRunLoopRun() };
    match state.get() {
        State::Disabled => Err("session tap disabled, stopping"),
        _ => Err("session run loop exited unexpectedly"),
    }
}

pub fn run(probe: bool) -> Result<(), &'static str> {
    let state = Cell::new(State::PassThrough);
    // The input mask only contains keyboard events. If the session cannot
    // supply them, creating the active tap must fail.
    unsafe {
        let tap = Owned::new(
            CGEventTapCreate(
                SESSION,
                HEAD_INSERT,
                ACTIVE,
                (1 << DOWN) | (1 << UP),
                handle,
                ptr::from_ref(&state).cast_mut().cast(),
            ),
            "cannot create active session tap. Check Accessibility and the GUI session.",
        )?;
        let source = Owned::new(
            CFMachPortCreateRunLoopSource(ptr::null_mut(), tap.raw(), 0),
            "cannot create run loop source",
        )?;
        let loop_ref = CFRunLoopGetCurrent();
        CFRunLoopAddSource(loop_ref, source.raw(), kCFRunLoopDefaultMode);
        let result = serve(&tap, &state, probe);
        CFRunLoopRemoveSource(loop_ref, source.raw(), kCFRunLoopDefaultMode);
        CFMachPortInvalidate(tap.raw());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exercise the callback with local Quartz objects. Never post or create a tap.
    fn deliver(state: &Cell<State>, kind: u32, event: &Owned) -> Ref {
        unsafe {
            handle(
                ptr::null_mut(),
                kind,
                event.raw(),
                ptr::from_ref(state).cast_mut().cast(),
            )
        }
    }

    #[test]
    fn only_a_complete_ordered_pair_passes() {
        let down = probe_event(true).unwrap();
        let up = probe_event(false).unwrap();
        let state = Cell::new(State::AwaitDown);
        assert!(deliver(&state, DOWN, &down).is_null());
        assert_eq!(state.get(), State::AwaitUp);
        assert!(deliver(&state, UP, &up).is_null());
        assert_eq!(state.get(), State::Complete);
        assert_eq!(deliver(&state, DOWN, &down), down.raw());
    }

    #[test]
    fn incomplete_or_reversed_pair_is_not_a_success() {
        assert_eq!(State::AwaitDown.received(UP), State::OutOfOrder);
        assert_eq!(State::AwaitUp.received(DOWN), State::OutOfOrder);
        assert!(State::AwaitDown.received(DOWN).pending());
    }

    #[test]
    fn pass_through_even_for_tagged_events_outside_probe() {
        let state = Cell::new(State::PassThrough);
        let event = probe_event(true).unwrap();
        assert_eq!(deliver(&state, DOWN, &event), event.raw());
        assert_eq!(state.get(), State::PassThrough);
    }

    #[test]
    fn untagged_f20_does_not_advance_the_probe() {
        let state = Cell::new(State::AwaitDown);
        let raw = unsafe { CGEventCreateKeyboardEvent(ptr::null_mut(), F20, true) };
        let event = Owned::new(raw, "create plain F20").unwrap();
        assert_eq!(deliver(&state, DOWN, &event), event.raw());
        assert_eq!(state.get(), State::AwaitDown);
    }

    #[test]
    fn tag_pid_and_key_must_all_match() {
        let pid = i64::from(std::process::id());
        let f20 = i64::from(F20);
        for (tag, source, code) in [(0, pid, f20), (PROBE_TAG, 0, f20), (PROBE_TAG, pid, 14)] {
            assert!(!is_probe(|field| match field {
                USER_DATA => tag,
                SOURCE_PID => source,
                KEYCODE => code,
                _ => unreachable!(),
            }));
        }
    }

    #[test]
    fn disabled_tap_is_a_failure_even_without_an_event() {
        for kind in [TIMEOUT, USER_DISABLED] {
            let state = Cell::new(State::AwaitUp);
            unsafe {
                handle(
                    ptr::null_mut(),
                    kind,
                    ptr::null_mut(),
                    ptr::from_ref(&state).cast_mut().cast(),
                );
            }
            assert_eq!(state.get(), State::Disabled);
        }
    }
}
