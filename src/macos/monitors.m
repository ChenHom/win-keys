#import <AppKit/AppKit.h>

// Copy each name synchronously while the snapshot and UTF-8 storage are alive.
void win_keys_displays(void *context, void (*visit)(void *, uint32_t, CGRect, const char *)) {
    @autoreleasepool {
        for (NSScreen *screen in NSScreen.screens) {
            CGDirectDisplayID display = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            CGRect bounds = CGDisplayBounds(display);
            if (display && !CGRectIsEmpty(bounds))
                visit(context, display, bounds, screen.localizedName.UTF8String ?: "");
        }
    }
}
