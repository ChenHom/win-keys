// Isolated S-15 experiment. Never post keys, click coordinates or invoke a submenu item.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <assert.h>

static bool held, busy;
static bool filter(CGEventType type, CGKeyCode key, CGEventFlags flags, bool repeat, bool *trigger) {
    *trigger = false;
    if (key != kVK_ANSI_A) return false;
    if (type == kCGEventKeyUp) {
        bool swallowed = held;
        held = false;
        return swallowed;
    }
    if (type != kCGEventKeyDown || held || repeat) return held;
    if ((flags & 0xff0000) != kCGEventFlagMaskAlternate) return false;
    held = true;
    *trigger = true;
    return true;
}

static id attribute(id element, CFStringRef name) {
    CFTypeRef result = NULL;
    if (element && AXUIElementCopyAttributeValue((__bridge AXUIElementRef)element,
                                                  name, &result) == kAXErrorSuccess)
        return CFBridgingRelease(result);
    return nil;
}

static void openAppleMenu(pid_t pid) {
    @autoreleasepool {
        id app = CFBridgingRelease(AXUIElementCreateApplication(pid));
        if (!app) return;
        AXUIElementSetMessagingTimeout((__bridge AXUIElementRef)app, 0.5);
        id bar = attribute(app, kAXMenuBarAttribute);
        NSArray *items = attribute(bar, kAXChildrenAttribute);
        id item = items.firstObject;
        NSString *title = attribute(item, kAXTitleAttribute);
        if (![attribute(item, kAXRoleAttribute) isEqual:(__bridge NSString *)kAXMenuBarItemRole] ||
            !([title isEqual:@"Apple"] || [title isEqual:@"Apple Menu"] ||
              [title isEqual:@"Apple 選單"] || [title isEqual:@""])) {
            fprintf(stderr, "Apple menu not identified, skipped\n");
            return;
        }
        if (IsSecureEventInputEnabled() ||
            NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier != pid) return;
        AXError status = AXUIElementPerformAction((__bridge AXUIElementRef)item, kAXPressAction);
        fprintf(stderr, "AXPress=%d (verify visually)\n", status);
    }
}

static CGEventRef receive(CGEventTapProxy proxy, CGEventType type, CGEventRef e, void *data) {
    if (type == kCGEventTapDisabledByTimeout || type == kCGEventTapDisabledByUserInput) {
        CFRunLoopStop(CFRunLoopGetMain());
        return e;
    }
    if (IsSecureEventInputEnabled()) { held = false; return e; }
    if (CGEventGetIntegerValueField(e, kCGEventSourceUnixProcessID)) return e;
    bool trigger;
    if (!filter(type, CGEventGetIntegerValueField(e, kCGKeyboardEventKeycode),
                CGEventGetFlags(e), CGEventGetIntegerValueField(e, kCGKeyboardEventAutorepeat),
                &trigger)) return e;
    if (trigger && !busy) {
        busy = true;
        dispatch_async(dispatch_get_main_queue(), ^{
            pid_t pid = NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
            dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
                if (pid > 0) openAppleMenu(pid);
                dispatch_async(dispatch_get_main_queue(), ^{ busy = false; });
            });
        });
    }
    return NULL;
}

static void testFilter(void) {
    bool fire;
    CGEventFlags opt = kCGEventFlagMaskAlternate;
    assert(!filter(kCGEventFlagsChanged, kVK_Option, opt, false, &fire));
    assert(!filter(kCGEventKeyDown, kVK_ANSI_E, opt, false, &fire));
    assert(!filter(kCGEventKeyDown, kVK_ANSI_A, 0, false, &fire));
    assert(!filter(kCGEventKeyDown, kVK_ANSI_A, opt | kCGEventFlagMaskShift, false, &fire));
    assert(!filter(kCGEventKeyDown, kVK_ANSI_A, opt, true, &fire));
    for (int i = 0; i < 2; ++i) {
        assert(filter(kCGEventKeyDown, kVK_ANSI_A, opt, false, &fire) && fire);
        assert(filter(kCGEventKeyDown, kVK_ANSI_A, opt, true, &fire) && !fire);
        assert(filter(kCGEventKeyUp, kVK_ANSI_A, 0, false, &fire) && !fire);
    }
    puts("filter passed");
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc == 2 && !strcmp(argv[1], "--test")) { testFilter(); return 0; }
        if (!AXIsProcessTrusted()) { fprintf(stderr, "Accessibility required\n"); return 2; }
        if (argc != 2 || strcmp(argv[1], "--run")) { fprintf(stderr, "trusted\n"); return 0; }
        CFMachPortRef tap = CGEventTapCreate(kCGSessionEventTap, kCGHeadInsertEventTap,
            kCGEventTapOptionDefault, CGEventMaskBit(kCGEventKeyDown) | CGEventMaskBit(kCGEventKeyUp),
            receive, NULL);
        if (!tap) { fprintf(stderr, "tap unavailable\n"); return 3; }
        CFRunLoopSourceRef source = CFMachPortCreateRunLoopSource(NULL, tap, 0);
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopDefaultMode);
        fprintf(stderr, "ready 180s\n");
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, 180, false);
        CGEventTapEnable(tap, false);
        CFRelease(source);
        CFRelease(tap);
        fprintf(stderr, "stopped\n");
        return 0;
    }
}
