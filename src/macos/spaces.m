#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>

// One excursion at a time on the main loop. Do not read window titles or field values.
static NSRunningApplication *original;
static NSNumber *windowID;
static AXUIElementRef focusedWindow;
static CGPoint origin, target;
static CGDirectDisplayID destination;
static CGRect destinationBounds;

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

static bool focusedValue(CFStringRef key, AXValueType type, void *out) {
    CFTypeRef value = NULL;
    if (AXUIElementCopyAttributeValue(focusedWindow, key, &value) != kAXErrorSuccess ||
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
        CGRectIsEmpty(frame) || CGRectIntersectsRect(frame, destinationBounds)) return false;

    // The first Quartz window for a PID need not be its focused AX window.
    // Never use a sibling on another display to justify raising a hidden window.
    CGRect focusedFrame;
    return focusedValue(kAXPositionAttribute, kAXValueCGPointType, &focusedFrame.origin) &&
        focusedValue(kAXSizeAttribute, kAXValueCGSizeType, &focusedFrame.size) &&
        CGRectEqualToRect(frame, focusedFrame);
}

static void forget(void) {
    if (focusedWindow) CFRelease(focusedWindow);
    focusedWindow = NULL;
    original = nil;
    windowID = nil;
    destination = 0;
}

static bool validDestination(void) {
    return destination && CGDisplayIsActive(destination) &&
        CGRectEqualToRect(destinationBounds, CGDisplayBounds(destination));
}

bool win_keys_begin_step(uint32_t display, CGRect bounds) {
    @autoreleasepool {
        if (destination || NSEvent.pressedMouseButtons ||
            (!NSScreen.screensHaveSeparateSpaces && NSScreen.screens.count > 1)) return false;
        origin = pointer();
        if (!isfinite(origin.x) || !isfinite(origin.y)) return false;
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
        destination = display;
        destinationBounds = bounds;
        target = CGPointMake(CGRectGetMidX(bounds), CGRectGetMidY(bounds));
        if (!validDestination() || NSEvent.pressedMouseButtons || !nearPoint(pointer(), origin) ||
            CGWarpMouseCursorPosition(target) != kCGErrorSuccess) {
            forget();
            return false;
        }
        return true;
    }
}

bool win_keys_step_safe(void) {
    @autoreleasepool {
        return validDestination() && !NSEvent.pressedMouseButtons && nearPoint(pointer(), target);
    }
}

void win_keys_end_step(bool restoreCursor, bool restoreFocus) {
    @autoreleasepool {
        // Restore the pointer independently. Focus is safe only off the target.
        bool returned = restoreCursor && win_keys_step_safe() &&
            CGWarpMouseCursorPosition(origin) == kCGErrorSuccess;
        if (returned && restoreFocus && focusedWindow &&
            (!original.active || ![windowID isEqual:frontWindow(original)]) &&
            originalVisible() && (original.active || [original activateWithOptions:0])) {
            AXUIElementPerformAction(focusedWindow, kAXRaiseAction);
        }
        forget();
    }
}
