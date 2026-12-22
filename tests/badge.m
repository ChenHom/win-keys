// Standalone macOS smoke test. No event tap, posted keys, or cursor movement.
// clang -fobjc-arc -framework AppKit tests/badge.m -o target/badge-test
#import "../src/macos/badge.m"

int main(void) {
    @autoreleasepool {
        NSRunningApplication *original = NSWorkspace.sharedWorkspace.frontmostApplication;
        NSPoint mouse = NSEvent.mouseLocation;
        if (!win_keys_prepare_badge() || !NSScreen.screens.count) return 1;
        for (NSScreen *screen in NSScreen.screens) {
            NSNumber *display = screen.deviceDescription[@"NSScreenNumber"];
            if (!win_keys_badge(display.unsignedIntValue, 1)) return 2;
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.35]];
            if (!panel.visible || panel.keyWindow || !panel.ignoresMouseEvents ||
                ![panel.screen.deviceDescription[@"NSScreenNumber"] isEqual:display] ||
                fabs(NSMidX(panel.frame) - NSMidX(screen.frame)) > 1 ||
                fabs(NSMidY(panel.frame) - NSMidY(screen.frame)) > 1 ||
                ![original isEqual:NSWorkspace.sharedWorkspace.frontmostApplication] ||
                !NSEqualPoints(mouse, NSEvent.mouseLocation)) return 3;
            if (!win_keys_badge(0, 0) || panel.visible) return 4;
        }
        printf("badge passed on %lu displays\n", (unsigned long)NSScreen.screens.count);
    }
}
