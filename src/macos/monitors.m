#import <AppKit/AppKit.h>

// Use the same live Quartz list for the CLI and a digit press. Only the CLI
// needs AppKit names. Never enter AppKit while the keyboard tap borrows state.
static const char *displayName(CGDirectDisplayID display) {
    for (NSScreen *screen in NSScreen.screens)
        if ([screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue] == display)
            return screen.localizedName.UTF8String ?: "";
    return "";
}

bool win_keys_displays(void *context, bool names, void (*visit)(void *, uint32_t, CGRect, const char *)) {
    @autoreleasepool {
        uint32_t count = 0, found = 0;
        if (CGGetActiveDisplayList(0, NULL, &count) || !count || count == UINT32_MAX) return false;
        CGDirectDisplayID *ids = calloc(count + 1, sizeof(*ids));
        if (!ids) return false;
        bool ok = CGGetActiveDisplayList(count + 1, ids, &found) == kCGErrorSuccess && found == count;
        for (uint32_t i = 0; ok && i < found; ++i) {
            CGDirectDisplayID display = ids[i];
            CGRect bounds = CGDisplayBounds(display);
            ok = display && !CGRectIsEmpty(bounds) && CGDisplayIsActive(display);
            if (ok) visit(context, display, bounds, names ? displayName(display) : "");
        }
        free(ids);
        return ok;
    }
}
