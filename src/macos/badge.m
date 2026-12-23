#import "space_row.h"
#import <AppKit/AppKit.h>
#include <stdatomic.h>

// CoreGraphics may notify us off the main thread. No AppKit work in this callback.
static _Atomic uint64_t generation;
static void reconfigure(CGDirectDisplayID display, CGDisplayChangeSummaryFlags flags, void *context) {
    atomic_fetch_add(&generation, 1);
}

uint64_t win_keys_layout_generation(void) {
    return atomic_load(&generation);
}

@interface WinKeysBadge : NSPanel
@end
@implementation WinKeysBadge
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

static const CGFloat tileSize = 112, tileGap = 14;
static WinKeysBadge *panel;
static NSView *box;
static NSTimer *timer;
static SpaceRow shown;
static RowRefresh refresh;
static NSTextField *label;


static void endBadge(void) {
    refresh = (RowRefresh){0};
    shown = (SpaceRow){0,0};
    [timer invalidate];
    timer = nil;
    [panel close];
    panel = nil;
    box = nil;
    label = nil;
}

static void prepareWinKeysBadge(NSScreen *screen) {
    panel=[[WinKeysBadge alloc] initWithContentRect:NSMakeRect(
        (NSWidth(screen.frame)-tileSize)/2, (NSHeight(screen.frame)-tileSize)/2, tileSize,tileSize)
        styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO screen:screen];
    panel.releasedWhenClosed=NO;
    panel.opaque=NO;
    panel.contentView.clipsToBounds = YES;
    panel.backgroundColor=NSColor.clearColor;
    panel.ignoresMouseEvents=YES;
    panel.hidesOnDeactivate=NO;
    panel.level=NSStatusWindowLevel;
    panel.animationBehavior=NSWindowAnimationBehaviorNone;
    panel.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
        NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorStationary |
        NSWindowCollectionBehaviorIgnoresCycle;
    box=[[NSView alloc] initWithFrame:NSMakeRect(0,0,tileSize,tileSize)];
    [panel.contentView addSubview:box];
    box.wantsLayer=YES;
    box.layer.backgroundColor=[NSColor colorWithWhite:0.08 alpha:0.82].CGColor;
    box.layer.borderColor=[NSColor colorWithWhite:1 alpha:0.35].CGColor;
    box.layer.borderWidth=1;
    label=[NSTextField labelWithString:@"1"];
    label.textColor=NSColor.whiteColor;
    label.alignment=NSTextAlignmentCenter;
    [box addSubview:label];
}


bool win_keys_prepare_badge(void) {
    @autoreleasepool {
        [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];
        return CGDisplayRegisterReconfigurationCallback(reconfigure, NULL) == kCGErrorSuccess;
    }
}

// The tap needs to return after one source, but CFRunLoop alone does not
// dispatch AppKit's display changes. Drain this process's pending events on
// the main thread, outside the tap and before looking up any NSScreen.
int32_t win_keys_shortcut_turn(double timeout) {
    @autoreleasepool {
        SInt32 result = CFRunLoopRunInMode(kCFRunLoopDefaultMode, timeout, true);
        if (result == kCFRunLoopRunFinished) return result;
        // Never wait a second time or starve the shortcut state machine.
        for (unsigned i = 0; i < 32; ++i) {
            NSEvent *event = [NSApp nextEventMatchingMask:NSEventMaskAny
                untilDate:NSDate.distantPast inMode:NSDefaultRunLoopMode dequeue:YES];
            if (!event) break;
            [NSApp sendEvent:event];
        }
        return result;
    }
}

// Use the same live Quartz geometry as cursor positioning. AppKit's Y axis
// runs up from the bottom of the primary display, even on offset screens.
static NSRect badgeFrame(CGDirectDisplayID display) {
    CGRect bounds = CGDisplayBounds(display);
    if (!CGDisplayIsActive(display) || CGRectIsEmpty(bounds)) return NSZeroRect;
    bounds.origin.y = CGRectGetHeight(CGDisplayBounds(CGMainDisplayID())) - CGRectGetMaxY(bounds);
    return bounds;
}

static bool windowBounds(CGRect *actual) {
    @autoreleasepool {
        NSInteger number = panel.windowNumber;
        if (number <= 0) return false;
        NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionIncludingWindow, (CGWindowID)number));
        NSDictionary *bounds = windows.firstObject[@"kCGWindowBounds"];
        return bounds && CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)bounds, actual)
            && !CGRectIsEmpty(*actual);
    }
}

static bool offCenter(CGRect actual, CGRect target) {
    return !CGRectIsEmpty(target) &&
        (fabs(CGRectGetMidX(actual)-CGRectGetMidX(target)) >= 1 ||
         fabs(CGRectGetMidY(actual)-CGRectGetMidY(target)) >= 1);
}

// Check the visible window independently of AppKit's requested frame.
static void verifyPlacement(CGDirectDisplayID display, NSRect frame) {
    if (!panel.visible) return;
    CGRect actual;
    bool measured = windowBounds(&actual);
    if (measured && !offCenter(actual, CGDisplayBounds(display))) return;
    NSRect current = panel.frame;
    NSPoint origin = NSMakePoint(NSMidX(frame)-NSWidth(current)/2,
                                 NSMidY(frame)-NSHeight(current)/2);
    if (NSEqualPoints(origin, current.origin)) {
        // Avoid a no-op setFrame when the cached position disagrees.
        if (!measured) return;
        [panel setFrameOrigin:NSMakePoint(origin.x+1, origin.y)];
    }
    [panel setFrameOrigin:origin];
}

// Keep the number centered even at the first and last Space.
static void drawRow(NSRect frame, SpaceRow row) {
    shown = row;
    // Keep the window stable across positions and clip at the target display.
    NSUInteger neighbors = row.left + row.right;
    CGFloat size = tileSize;
    CGFloat pitch = size + tileGap;
    CGFloat width = MIN(NSWidth(frame), size + 2 * neighbors * pitch);
    CGFloat panelHeight = MIN(NSHeight(frame), size);
    NSRect bounds = NSMakeRect(NSMidX(frame) - width/2, NSMidY(frame) - panelHeight/2,
                               width, panelHeight);
    if (!NSEqualRects(panel.frame, bounds)) [panel setFrame:bounds display:NO];
    box.frame = NSMakeRect((width-size)/2, (panelHeight-size)/2, size, size);
    box.layer.cornerRadius = size/5;
    label.font = [NSFont monospacedDigitSystemFontOfSize:size * 0.625 weight:NSFontWeightSemibold];
    CGFloat height = label.intrinsicContentSize.height;
    label.frame = NSMakeRect(0, (size-height)/2, size, height);
    while (panel.contentView.subviews.count > neighbors + 1)
        [panel.contentView.subviews.lastObject removeFromSuperview];
    NSUInteger index = 1; // subview zero is the numbered box
    for (NSInteger i = -(NSInteger)row.left; i <= (NSInteger)row.right; ++i) {
        if (!i) continue;
        NSRect rect = NSOffsetRect(box.frame, i * pitch, 0);
        NSView *tile;
        if (index < panel.contentView.subviews.count) {
            tile = panel.contentView.subviews[index];
            tile.frame = rect;
        } else {
            tile = [[NSView alloc] initWithFrame:rect];
            tile.wantsLayer = YES;
            [panel.contentView addSubview:tile];
        }
        ++index;
        tile.layer.cornerRadius = size/5;
        tile.layer.borderWidth = 2;
        tile.layer.borderColor = [NSColor colorWithWhite:1 alpha:0.9].CGColor;
        tile.layer.backgroundColor = [NSColor colorWithWhite:0.08 alpha:0.64].CGColor;
    }
    [panel displayIfNeeded];
}

static double uptime(void) {
    return clock_gettime_nsec_np(CLOCK_UPTIME_RAW) / 1e9;
}

// Hide the old content before macOS starts the transition. Never wait here.
void win_keys_badge_will_switch(bool right) {
    if (!timer) return;
    if (panel.visible) [panel orderOut:nil];
    beginArrow(&refresh, shown, right, uptime());
    timer.fireDate = [NSDate dateWithTimeIntervalSinceNow:0.016];
}

static void presentRow(NSTimer *tick, uint64_t revision, CGDirectDisplayID display, SpaceRow row) {
    if (!tick || timer != tick) return;
    if (!acceptSnapshot(&refresh, revision, row, uptime())) {
        tick.fireDate = [NSDate dateWithTimeIntervalSinceNow:0.032];
        return;
    }
    // An unchanged row still needs to be shown after a boundary or reversal.
    if (panel.visible && shown.left == row.left && shown.right == row.right) return;
    NSRect frame = badgeFrame(display);
    if (NSIsEmptyRect(frame)) return;
    drawRow(frame, row);
    if (!panel.visible) [panel orderFrontRegardless];
    verifyPlacement(display, frame);
}

bool win_keys_badge(uint32_t display, uint32_t number) {
    @autoreleasepool {
        endBadge();
        if (number) {
            for (NSScreen *screen in NSScreen.screens) {
                if ([screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue] != display) continue;
                if (NSIsEmptyRect(badgeFrame(display))) break;
                prepareWinKeysBadge(screen);
                if (!panel) { endBadge(); return false; }
                label.stringValue = @(number).stringValue;
                bool separate = NSScreen.screensHaveSeparateSpaces;
                __block bool reading = false;
                timer = [NSTimer scheduledTimerWithTimeInterval:0.12 repeats:YES block:^(NSTimer *tick) {
                    NSRect current = badgeFrame(display);
                    if (NSIsEmptyRect(current)) {
                        endBadge();
                        atomic_fetch_add(&generation, 1);
                        return;
                    }
                    // macOS can reposition an existing panel without a Space change.
                    verifyPlacement(display, current);
                    if (!separate) {
                        presentRow(tick, refresh.revision, display, (SpaceRow){0,0});
                        return;
                    }
                    if (reading) return;
                    reading = true;
                    uint64_t revision = refresh.revision;
                    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
                        @autoreleasepool {
                            SpaceRow row = readRow(display);
                            dispatch_async(dispatch_get_main_queue(), ^{
                                reading = false;
                                presentRow(tick, revision, display, row);
                            });
                        }
                    });
                }];
                if (!timer) { endBadge(); return false; }
                [timer fire];
                return timer != nil;
            }
        }
        return !number;
    }
}
