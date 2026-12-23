#import "session_space.h"
#import <Carbon/Carbon.h>
#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>

// One excursion at a time on the main loop. Do not read window titles or field values.
static NSRunningApplication *original;
static NSNumber *windowID;
static AXUIElementRef focusedWindow;
static CGPoint origin, target;
static CGDirectDisplayID destination;
static CGRect destinationBounds;
static NSString *sourceDisplay, *destinationDisplay;
static uint64_t sourceSpace;
static bool localSelection, didWarp;
static CGRect sourceBounds;

static CGPoint pointer(void) {
    CGEventRef event = CGEventCreate(NULL);
    if (!event) return CGPointMake(NAN, NAN);
    CGPoint point = CGEventGetLocation(event);
    CFRelease(event);
    return point;
}

static bool nearPoint(CGPoint a, CGPoint b) {
    return fabs(a.x - b.x) < 1 && fabs(a.y - b.y) < 1;
}

static NSNumber *frontWindow(NSRunningApplication *app) {
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, 0));
    for (NSDictionary *window in windows) {
        if ([window[@"kCGWindowOwnerPID"] intValue] == app.processIdentifier &&
            [window[@"kCGWindowLayer"] intValue] == 0)
            return window[@"kCGWindowNumber"];
    }
    return nil;
}

static bool windowValue(AXUIElementRef element, CFStringRef key, AXValueType type, void *out) {
    CFTypeRef value = NULL;
    if (AXUIElementCopyAttributeValue(element, key, &value) != kAXErrorSuccess ||
        !value) return false;
    bool ok = CFGetTypeID(value) == AXValueGetTypeID() && AXValueGetValue(value, type, out);
    CFRelease(value);
    return ok;
}

static bool originalVisible(void) {
    if (!windowID || !focusedWindow || original.terminated || original.hidden) return false;
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionIncludingWindow, windowID.unsignedIntValue));
    NSDictionary *info = windows.firstObject;
    NSDictionary *bounds = info[@"kCGWindowBounds"];
    CGRect frame;
    if (![info[@"kCGWindowIsOnscreen"] boolValue] ||
        ![windowID isEqual:info[@"kCGWindowNumber"]] ||
        [info[@"kCGWindowOwnerPID"] intValue] != original.processIdentifier ||
        ![bounds isKindOfClass:NSDictionary.class] ||
        !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)bounds, &frame) ||
        CGRectIsEmpty(frame) ||
        (sourceSpace && !CGRectIntersectsRect(frame, sourceBounds)) ||
        (!localSelection && CGRectIntersectsRect(frame, destinationBounds))) return false;

    // The first Quartz window for a PID need not be its focused AX window.
    // Never use a sibling on another display to justify raising a hidden window.
    CGRect focusedFrame;
    return windowValue(focusedWindow, kAXPositionAttribute, kAXValueCGPointType, &focusedFrame.origin) &&
        windowValue(focusedWindow, kAXSizeAttribute, kAXValueCGSizeType, &focusedFrame.size) &&
        CGRectEqualToRect(frame, focusedFrame);
}

static void forget(void) {
    if (focusedWindow) CFRelease(focusedWindow);
    focusedWindow = NULL;
    original = nil;
    windowID = nil;
    destination = 0;
    sourceDisplay = nil;
    destinationDisplay = nil;
    sourceSpace = 0;
    localSelection = false;
    didWarp = false;
}

static bool validDestination(void) {
    return destination && CGDisplayIsActive(destination) &&
        CGRectEqualToRect(destinationBounds, CGDisplayBounds(destination));
}

static bool begin(uint32_t display, CGRect bounds) {
    @autoreleasepool {
        if (destination || NSEvent.pressedMouseButtons ||
            (!NSScreen.screensHaveSeparateSpaces && NSScreen.screens.count > 1)) return false;
        origin = pointer();
        if (!isfinite(origin.x) || !isfinite(origin.y)) return false;
        sourceSpace = inspectSpace(&sourceDisplay);
        NSString *selected = displayUUID(display);
        sourceBounds = CGRectNull;
        for (NSScreen *screen in NSScreen.screens) {
            CGDirectDisplayID candidate = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            if ([displayUUID(candidate) isEqual:sourceDisplay]) sourceBounds = CGDisplayBounds(candidate);
        }
        if (!sourceSpace || !selected || CGRectIsNull(sourceBounds)) {
            forget();
            return false;
        }
        localSelection = [selected isEqual:sourceDisplay];
        original = NSWorkspace.sharedWorkspace.frontmostApplication;
        windowID = frontWindow(original);
        if (windowID) {
            AXUIElementRef app = AXUIElementCreateApplication(original.processIdentifier);
            if (app) {
                AXUIElementSetMessagingTimeout(app, 0.08);
                CFTypeRef window = NULL;
                if (AXUIElementCopyAttributeValue(app, kAXFocusedWindowAttribute, &window) == kAXErrorSuccess) {
                    if (CFGetTypeID(window) == AXUIElementGetTypeID()) {
                        focusedWindow = window;
                        AXUIElementSetMessagingTimeout(focusedWindow, 0.08);
                    } else CFRelease(window);
                }
                CFRelease(app);
            }
        }
        destinationDisplay = selected;
        destination = display;
        destinationBounds = bounds;
        // The menu-bar display can keep keyboard focus after the pointer leaves it.
        // Only skip positioning when both are already on the selected display.
        bool pointerOnTarget = CGRectContainsPoint(bounds, origin);
        didWarp = !localSelection || !pointerOnTarget;
        target = didWarp ? CGPointMake(CGRectGetMidX(bounds), CGRectGetMidY(bounds)) : origin;
        if (!validDestination() || NSEvent.pressedMouseButtons || !nearPoint(pointer(), origin) ||
            (didWarp && CGWarpMouseCursorPosition(target) != kCGErrorSuccess)) {
            forget();
            return false;
        }
        return true;
    }
}

// 0 = unsafe or unknown, 1 = already positioned, 2 = warped, verify before posting.
int win_keys_select_display(uint32_t display, CGRect bounds) {
    if (!begin(display, bounds)) return 0;
    return didWarp ? 2 : 1;
}

bool win_keys_step_safe(void) {
    @autoreleasepool {
        CGPoint point = pointer();
        return validDestination() && !NSEvent.pressedMouseButtons &&
            CGRectContainsPoint(destinationBounds, point) && nearPoint(point, target);
    }
}

uint64_t win_keys_destination_space(void) {
    @autoreleasepool {
        return win_keys_step_safe() ? inspectSpace(&destinationDisplay) : 0;
    }
}

static bool eligibleWindow(NSDictionary *info, CGRect *frame) {
    NSDictionary *bounds = info[@"kCGWindowBounds"];
    return [info[@"kCGWindowIsOnscreen"] boolValue] &&
        [info[@"kCGWindowNumber"] unsignedIntValue] &&
        [info[@"kCGWindowOwnerPID"] intValue] > 0 &&
        [info[@"kCGWindowLayer"] intValue] == 0 &&
        [info[@"kCGWindowAlpha"] doubleValue] > 0 &&
        [bounds isKindOfClass:NSDictionary.class] &&
        CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)bounds, frame) &&
        !CGRectIsEmpty(*frame) && CGRectContainsRect(destinationBounds, *frame);
}

// Use Quartz front-to-back order, and only raise an unambiguous matching AX
// window. Do not activate an app unless we have verified its exact visible window.
bool win_keys_focus_destination(uint64_t expected) {
    @autoreleasepool {
        if (!expected || IsSecureEventInputEnabled() ||
            win_keys_destination_space() != expected) return false;
        NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, 0));
        for (NSDictionary *info in windows) {
            CGRect frame;
            if (!eligibleWindow(info, &frame)) continue;
            pid_t pid = [info[@"kCGWindowOwnerPID"] intValue];
            NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:pid];
            if (!app || app.hidden || app.terminated ||
                app.activationPolicy != NSApplicationActivationPolicyRegular) continue;
            AXUIElementRef ax = AXUIElementCreateApplication(pid);
            if (!ax) return false;
            AXUIElementSetMessagingTimeout(ax, 0.08);
            CFTypeRef value = NULL;
            AXError status = AXUIElementCopyAttributeValue(ax, kAXWindowsAttribute, &value);
            CFRelease(ax);
            if (status != kAXErrorSuccess || !value) return false;
            NSTimeInterval deadline = NSProcessInfo.processInfo.systemUptime + 0.18;
            AXUIElementRef match = NULL;
            bool ambiguous = false;
            if (CFGetTypeID(value) == CFArrayGetTypeID() && CFArrayGetCount(value) <= 30) {
                for (id item in (__bridge NSArray *)value) {
                    if (NSProcessInfo.processInfo.systemUptime > deadline) { ambiguous = true; break; }
                    AXUIElementRef element = (__bridge AXUIElementRef)item;
                    if (CFGetTypeID(element) != AXUIElementGetTypeID()) continue;
                    AXUIElementSetMessagingTimeout(element, 0.08);
                    CGRect other;
                    if (!windowValue(element, kAXPositionAttribute, kAXValueCGPointType, &other.origin) ||
                        !windowValue(element, kAXSizeAttribute, kAXValueCGSizeType, &other.size) ||
                        !CGRectEqualToRect(frame, other)) continue;
                    if (match) { ambiguous = true; break; }
                    match = element;
                }
            }
            bool ok = false;
            if (!ambiguous && match && NSProcessInfo.processInfo.systemUptime <= deadline && !IsSecureEventInputEnabled() &&
                win_keys_destination_space() == expected) {
                NSArray *latest = CFBridgingRelease(CGWindowListCopyWindowInfo(
                    kCGWindowListOptionIncludingWindow, [info[@"kCGWindowNumber"] unsignedIntValue]));
                NSDictionary *candidate = latest.firstObject;
                CGRect latestFrame;
                if ([candidate[@"kCGWindowNumber"] isEqual:info[@"kCGWindowNumber"]] &&
                    [candidate[@"kCGWindowOwnerPID"] intValue] == pid &&
                    eligibleWindow(candidate, &latestFrame) && CGRectEqualToRect(frame, latestFrame)) {
                    ok = AXUIElementPerformAction(match, kAXRaiseAction) == kAXErrorSuccess &&
                        (app.active || [app activateWithOptions:0]);
                }
            }
            CFRelease(value);
            return ok;
        }
        return false;
    }
}

void win_keys_end_step(bool restoreCursor, bool restoreFocus, bool follow, uint64_t space) {
    @autoreleasepool {
        if (!restoreCursor || !win_keys_step_safe()) {
            forget();
            return;
        }
        if (follow && space && win_keys_focus_destination(space)) {
            forget();
            return;
        }
        if (!sameSpace(sourceSpace, inspectSpace(&sourceDisplay))) {
            forget();
            return;
        }
        // Follow mode keeps cursor on the selected display, even without a window.
        bool returned = follow || !didWarp || CGWarpMouseCursorPosition(origin) == kCGErrorSuccess;
        if (returned && restoreFocus && focusedWindow &&
            (!original.active || ![windowID isEqual:frontWindow(original)]) &&
            originalVisible() && (original.active || [original activateWithOptions:0])) {
            AXUIElementPerformAction(focusedWindow, kAXRaiseAction);
        }
        forget();
    }
}
