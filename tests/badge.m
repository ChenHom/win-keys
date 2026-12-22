// Explicit GUI smoke test. Displays only the badge, never posts input.
#import "../src/macos/badge.m"
#include <assert.h>
static void checkRow(NSRect frame, SpaceRow row) {
    assert(panel.contentView.subviews.count == 1 + row.left + row.right);
    assert(NSWidth(box.frame) == NSHeight(box.frame));
    assert(NSWidth(panel.frame) <= NSWidth(frame));
    assert(fabs(NSMinX(panel.frame)+NSMidX(box.frame)-NSMidX(frame)) < 1);
    assert(fabs(NSMinY(panel.frame)+NSMidY(box.frame)-NSMidY(frame)) < 1);
    assert(label.intrinsicContentSize.height <= NSHeight(box.frame));
    NSUInteger left = 0;
    for (NSView *tile in panel.contentView.subviews) {
        assert(NSEqualSizes(tile.frame.size, box.frame.size));
        assert(NSMidY(tile.frame) == NSMidY(box.frame));
        if (tile != box) assert(!NSIntersectsRect(tile.frame, box.frame));
        if (NSMinX(tile.frame) < NSMinX(box.frame)) ++left;
    }
    assert(left == row.left);
}

int main(void) {
    @autoreleasepool {
        assert(win_keys_prepare_badge());
        SpaceRow cases[] = {{0,0},{0,2},{1,1},{2,0},{0,16},{13,3}};
        NSRect frame = NSMakeRect(-1024, 100, 1024, 768);
        for (size_t i = 0; i < sizeof(cases)/sizeof(*cases); ++i) {
            drawRow(frame, cases[i]);
            checkRow(frame, cases[i]);
        }
        int n = 0;
        for (NSScreen *screen in NSScreen.screens) {
            uint32_t display = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            SpaceRow expected = readRow(display);
            assert(win_keys_badge(display, ++n));
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.35]];
            assert(panel.visible && !panel.keyWindow && panel.ignoresMouseEvents);
            checkRow(screen.frame, expected);
            assert(win_keys_badge(0,0));
            [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.15]];
            assert(!panel.visible && !timer);
        }
        printf("badge checks passed: %d screens\n", n);
    }
}
