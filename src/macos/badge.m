#import "space_row.h"
#import <AppKit/AppKit.h>
#include <stdatomic.h>

// CoreGraphics may notify us off the main thread. No AppKit work in this callback.
static atomic_bool changed;
static void reconfigure(CGDirectDisplayID display, CGDisplayChangeSummaryFlags flags, void *context) {
    atomic_store(&changed, true);
}

bool win_keys_layout_changed(void) {
    return atomic_exchange(&changed, false);
}

@interface WinKeysBadge : NSPanel
@end
@implementation WinKeysBadge
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

static const CGFloat tileSize = 168, tileGap = 14;
static WinKeysBadge *panel;
static NSView *box;
static NSTimer *timer;
static bool reading;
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
    panel=[[WinKeysBadge alloc] initWithContentRect:NSMakeRect(0,0,tileSize,tileSize)
        styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO screen:screen];
    panel.releasedWhenClosed=NO;
    panel.opaque=NO;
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
        if (CGDisplayRegisterReconfigurationCallback(reconfigure, NULL) != kCGErrorSuccess)
            return false;
        [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];
        return true;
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

static bool centered(NSRect frame) {
    return fabs(NSMidX(panel.frame) - NSMidX(frame)) < 1 &&
           fabs(NSMidY(panel.frame) - NSMidY(frame)) < 1;
}

// Keep the number centered even at the first and last Space.
static void drawRow(NSRect frame, SpaceRow row) {
    shown = row;
    // Reserve room for both endpoints where possible. Moving through the
    // middle then only moves existing tiles, without resizing the window.
    NSUInteger neighbors = row.left + row.right;
    NSUInteger capacity = MAX(0, NSWidth(frame) - 32 - tileSize) / (2 * (tileSize + tileGap));
    NSUInteger count = MAX(MAX(row.left, row.right), MIN(neighbors, capacity));
    CGFloat fullWidth = tileSize + 2 * count * (tileSize + tileGap);
    CGFloat scale = MIN(1, MIN(MAX(1, NSWidth(frame) - 32) / fullWidth,
                               MAX(1, NSHeight(frame) - 32) / tileSize));
    CGFloat size = tileSize * scale;
    CGFloat pitch = (tileSize + tileGap) * scale;
    CGFloat boxX = count * pitch;
    CGFloat width = 2 * boxX + size;
    NSRect bounds = NSMakeRect(NSMidX(frame) - width/2, NSMidY(frame) - size/2, width, size);
    if (!NSEqualRects(panel.frame, bounds)) [panel setFrame:bounds display:NO];
    box.frame = NSMakeRect(boxX, 0, size, size);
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
        tile.layer.borderWidth = MIN(2, size/5);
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
    if (!centered(frame)) drawRow(frame, row);
}

bool win_keys_badge(uint32_t display, uint32_t number) {
    @autoreleasepool {
        endBadge();
        if (number) {
            for (NSScreen *screen in NSScreen.screens) {
                if ([screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue] != display) continue;
                if (NSIsEmptyRect(badgeFrame(display))) break;
                prepareWinKeysBadge(screen);
                label.stringValue = @(number).stringValue;
                bool separate = NSScreen.screensHaveSeparateSpaces;
                timer = [NSTimer scheduledTimerWithTimeInterval:0.12 repeats:YES block:^(NSTimer *tick) {
                    NSRect current = badgeFrame(display);
                    if (NSIsEmptyRect(current)) {
                        endBadge();
                        atomic_store(&changed, true);
                        return;
                    }
                    // macOS can reposition an existing panel without a Space change.
                    if (panel.visible && !centered(current)) drawRow(current, shown);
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
                [timer fire];
                return true;
            }
        }
        return !number;
    }
}
