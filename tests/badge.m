// Explicit GUI smoke test. Displays only the badge, never posts input.
#import "../src/macos/badge.m"
#include <assert.h>
// Use the service loop, including while no panel or selection exists.
static void runTurns(double seconds) {
    double end = uptime() + seconds;
    do {
        int32_t result = win_keys_shortcut_turn(0.01);
        assert(result == kCFRunLoopRunHandledSource || result == kCFRunLoopRunTimedOut ||
               result == kCFRunLoopRunStopped);
    } while (uptime() < end);
}

// Queue a marker inside this application. It never reaches any other app
// or the keyboard tap. CFRunLoopRunInMode alone leaves this queue unread.
static void checkAppKitDispatch(void) {
    NSEvent *marker = [NSEvent otherEventWithType:NSEventTypeApplicationDefined
        location:NSZeroPoint modifierFlags:0 timestamp:uptime() windowNumber:0
        context:nil subtype:0 data1:27 data2:0];
    [NSApp postEvent:marker atStart:YES];
    runTurns(0.05);
    assert(![NSApp nextEventMatchingMask:NSEventMaskApplicationDefined
        untilDate:NSDate.distantPast inMode:NSDefaultRunLoopMode dequeue:NO]);
}

static void checkRow(NSRect frame, SpaceRow row) {
    assert(panel.contentView.subviews.count == 1 + row.left + row.right);
    assert(NSWidth(box.frame) == 112 && NSHeight(box.frame) == 112);
    assert(panel.contentView.clipsToBounds);
    assert(NSHeight(panel.frame) <= NSHeight(frame));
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

// Compare the visible window with Quartz, independently of AppKit's cached frame.
static void checkPlacement(uint32_t display) {
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionIncludingWindow, (CGWindowID)panel.windowNumber));
    CGRect actual;
    assert(windows.count == 1);
    assert(CGRectMakeWithDictionaryRepresentation(
        (__bridge CFDictionaryRef)windows[0][@"kCGWindowBounds"], &actual));
    CGRect target = CGDisplayBounds(display);
    assert(fabs(CGRectGetMidX(actual) - CGRectGetMidX(target)) < 1);
    assert(fabs(CGRectGetMidY(actual) - CGRectGetMidY(target)) < 1);
}

// Drive main-thread completions deterministically without posting any keys.
static void checkVisibility(uint32_t display) {
    SpaceRow first = {0,2}, middle = {1,1}, last = {2,0};
    assert(win_keys_badge(display, 1));
    NSTimer *session = timer;
    assert(!panel.visible);
    presentRow(session, 0, display, first);
    assert(panel.visible && shown.right == 2);
    WinKeysBadge *original = panel;
    win_keys_badge_will_switch(true);
    assert(!panel.visible);
    uint64_t old = refresh.revision;
    presentRow(session, old, display, middle);
    assert(!panel.visible);
    win_keys_badge_will_switch(true);
    presentRow(session, old, display, middle);
    presentRow(session, refresh.revision, display, middle);
    assert(!panel.visible && shown.right == 2);
    presentRow(session, refresh.revision, display, last);
    assert(!panel.visible);
    presentRow(session, refresh.revision, display, last);
    assert(panel == original && panel.visible && shown.left == 2);
    // A boundary yields the same row and must restore visibility.
    win_keys_badge_will_switch(true);
    presentRow(session, refresh.revision, display, last);
    presentRow(session, refresh.revision, display, last);
    assert(panel.visible);
    win_keys_badge_will_switch(false);
    uint64_t pending = refresh.revision;
    assert(win_keys_badge(0,0));
    presentRow(session, pending, display, middle);
    assert(!panel && !original.visible);
    assert(win_keys_badge(display, 1));
    presentRow(session, 0, display, last);
    assert(!panel.visible);
    assert(win_keys_badge(0,0));
}

int main(void) {
    @autoreleasepool {
        assert(win_keys_prepare_badge());
        checkAppKitDispatch();
        assert(!panel && !box && !label && !timer);
        assert(!win_keys_badge(0, 1));
        assert(!panel && !box && !label && !timer);
        uint64_t before = win_keys_layout_generation();
        reconfigure(0, 0, NULL);
        assert(win_keys_layout_generation() != before);
        assert(!panel && !timer);
        NSScreen *first = NSScreen.screens.firstObject;
        prepareWinKeysBadge(first);
        SpaceRow cases[] = {{0,0},{0,2},{1,1},{2,0},{0,16},{13,3}};
        NSRect frame = NSMakeRect(-1024, 100, 1024, 768);
        for (size_t i = 0; i < sizeof(cases)/sizeof(*cases); ++i) {
            drawRow(frame, cases[i]);
            checkRow(frame, cases[i]);
            if (i >= 4) assert(NSWidth(panel.frame) == NSWidth(frame));
        }
        // At 300 points wide, both neighboring tiles are cut off by 32 points.
        NSRect narrow = NSMakeRect(-300, 100, 300, 240);
        drawRow(narrow, (SpaceRow){1,1});
        checkRow(narrow, (SpaceRow){1,1});
        assert(NSEqualRects(panel.frame, NSMakeRect(-300,164,300,112)));
        for (NSView *tile in panel.contentView.subviews) {
            if (tile == box) continue;
            assert(fabs(NSMidX(tile.frame) - NSMidX(box.frame)) == 126);
            assert(NSWidth(NSIntersectionRect(tile.frame, panel.contentView.bounds)) == 80);
        }
        // A three-Space transition must not resize the window or replace its tiles.
        drawRow(frame, (SpaceRow){0,2});
        NSRect initialFrame = panel.frame;
        NSArray *tiles = panel.contentView.subviews.copy;
        for (NSUInteger i = 1; i <= 2; i++) {
            SpaceRow next = {i,2-i};
            drawRow(frame, next);
            checkRow(frame, next);
            assert(NSEqualRects(initialFrame, panel.frame));
            assert([tiles isEqualToArray:panel.contentView.subviews]);
        }
        endBadge();
        if (NSScreen.screensHaveSeparateSpaces)
            checkVisibility([first.deviceDescription[@"NSScreenNumber"] unsignedIntValue]);
        int n = 0;
        for (NSScreen *screen in NSScreen.screens) {
            uint32_t display = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
            SpaceRow expected = NSScreen.screensHaveSeparateSpaces ? readRow(display) : (SpaceRow){0,0};
            assert(win_keys_badge(display, ++n));
            WinKeysBadge *initial = panel;
            runTurns(0.35);
            assert(panel.visible && !panel.keyWindow && panel.ignoresMouseEvents);
            checkRow(screen.frame, expected);
            checkPlacement(display);
            // Simulate an external relocation without changing the Space row.
            timer.fireDate = NSDate.distantFuture;
            [panel setFrameOrigin:NSMakePoint(0, CGRectGetHeight(CGDisplayBounds(CGMainDisplayID()))-NSHeight(panel.frame))];
            runTurns(0.08);
            CGRect displaced;
            assert(windowBounds(&displaced));
            CGRect target = CGDisplayBounds(display);
            assert(offCenter(CGRectMake(0,0,616,112), target));
            fprintf(stderr, "before correction %.0f %.0f\n",displaced.origin.x,displaced.origin.y);
            assert(offCenter(displaced, target));
            timer.fireDate = NSDate.date;
            runTurns(0.45);
            checkPlacement(display);
            assert(panel == initial);
            assert(win_keys_badge(0,0));
            assert(!panel && !box && !label && !timer && !initial.visible);
            assert(win_keys_badge(display, n));
            assert(panel && panel != initial);
            assert(win_keys_badge(0,0));
            runTurns(0.15);
            assert(!panel && !box && !label && !timer);
        }
        if (n >= 2) {
            for (int i = 0; i < 3; ++i) {
                int index = i % 2;
                NSScreen *s = NSScreen.screens[index];
                uint32_t display = [s.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
                assert(win_keys_badge(display, index+1));
                NSDate *limit = [NSDate dateWithTimeIntervalSinceNow:0.5];
                while (!panel.visible && limit.timeIntervalSinceNow > 0)
                    runTurns(0.01);
                assert(panel.visible);
                runTurns(0.04);
                checkPlacement(display);
            }
            runTurns(0.4);
            checkPlacement([first.deviceDescription[@"NSScreenNumber"] unsignedIntValue]);
            assert([label.stringValue isEqual:@"1"]);
            assert(win_keys_badge(0,0));
        }
        printf("badge checks passed: %d screens\n", n);
    }
}
