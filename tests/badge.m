// Explicit GUI smoke test. Displays only the badge, never posts input.
#import "../src/macos/badge.m"
#include <assert.h>
int main(void) {
    @autoreleasepool {
        assert(win_keys_prepare_badge());
        int n = 0;
        for (NSScreen *screen in NSScreen.screens) {
            uint32_t display = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            SpaceRow expected = readRow(display);
            assert(win_keys_badge(display, ++n));
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.35]];
            assert(panel.visible && !panel.keyWindow && panel.ignoresMouseEvents);
            assert(panel.contentView.subviews.count == 1 + expected.left + expected.right);
            assert(fabs(NSMinX(panel.frame)+NSMidX(box.frame)-NSMidX(screen.frame)) < 1);
            assert(win_keys_badge(0,0));
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.15]];
            assert(!panel.visible && !timer);
        }
        printf("badge checks passed: %d screens\n", n);
    }
}
