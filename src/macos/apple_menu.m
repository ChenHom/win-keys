#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <time.h>

// Read only the menu bar and its first item. Never traverse or press submenu commands.
static id attribute(id element, CFStringRef name) {
    CFTypeRef result = NULL;
    if (element && CFGetTypeID((__bridge CFTypeRef)element) == AXUIElementGetTypeID() &&
        AXUIElementCopyAttributeValue((__bridge AXUIElementRef)element, name, &result) == kAXErrorSuccess)
        return CFBridgingRelease(result);
    return nil;
}

static bool appleItem(id role, id title) {
    return [role isEqual:(__bridge NSString *)kAXMenuBarItemRole] &&
        ([title isEqual:@"Apple"] || [title isEqual:@"Apple Menu"] ||
         [title isEqual:@"Apple 選單"] || [title isEqual:@""]);
}

static void pressAppleMenu(pid_t pid, uint64_t start) {
    id app = CFBridgingRelease(AXUIElementCreateApplication(pid));
    if (!app) return;
    AXUIElementSetMessagingTimeout((__bridge AXUIElementRef)app, 0.5);
    id bar = attribute(app, kAXMenuBarAttribute);
    NSArray *items = attribute(bar, kAXChildrenAttribute);
    if (![items isKindOfClass:NSArray.class]) return;
    id item = items.firstObject;
    if (!appleItem(attribute(item, kAXRoleAttribute), attribute(item, kAXTitleAttribute))) return;
    if (clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) - start > 250000000ULL ||
        IsSecureEventInputEnabled() ||
        NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier != pid) return;
    // Menu tracking can outlast the AX timeout. A retry could close the menu.
    AXUIElementPerformAction((__bridge AXUIElementRef)item, kAXPressAction);
}

void win_keys_open_apple_menu(void) {
    // Called on the main loop. AX requests run elsewhere to avoid stalling the tap.
    static bool busy;
    if (busy) return;
    @autoreleasepool {
        pid_t pid = NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
        if (pid <= 0) return;
        uint64_t start = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
        busy = true;
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
            @autoreleasepool { pressAppleMenu(pid, start); }
            dispatch_async(dispatch_get_main_queue(), ^{ busy = false; });
        });
    }
}
