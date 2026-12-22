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

static WinKeysBadge *panel;
static NSTextField *label;
static void prepareWinKeysBadge(void) {
    [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching];
    panel=[[WinKeysBadge alloc] initWithContentRect:NSMakeRect(0,0,156,156)
        styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    panel.opaque=NO;
    panel.backgroundColor=NSColor.clearColor;
    panel.ignoresMouseEvents=YES;
    panel.hidesOnDeactivate=NO;
    panel.level=NSStatusWindowLevel;
    panel.animationBehavior=NSWindowAnimationBehaviorNone;
    panel.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
        NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorStationary |
        NSWindowCollectionBehaviorIgnoresCycle;
    NSView *box=panel.contentView;
    box.wantsLayer=YES;
    box.layer.backgroundColor=[NSColor colorWithWhite:0.08 alpha:0.82].CGColor;
    box.layer.cornerRadius=32;
    box.layer.borderColor=[NSColor colorWithWhite:1 alpha:0.35].CGColor;
    box.layer.borderWidth=1;
    label=[NSTextField labelWithString:@"1"];
    label.font=[NSFont monospacedDigitSystemFontOfSize:98 weight:NSFontWeightSemibold];
    label.textColor=NSColor.whiteColor;
    label.alignment=NSTextAlignmentCenter;
    CGFloat height=label.intrinsicContentSize.height;
    label.frame=NSMakeRect(0,(156-height)/2,156,height);
    [box addSubview:label];
}


bool win_keys_prepare_badge(void) {
    @autoreleasepool {
        if (CGDisplayRegisterReconfigurationCallback(reconfigure, NULL) != kCGErrorSuccess)
            return false;
        prepareWinKeysBadge();
        return true;
    }
}

bool win_keys_badge(uint32_t display, uint32_t number) {
    @autoreleasepool {
        if (number) {
            for (NSScreen *screen in NSScreen.screens) {
                if ([screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue] != display) continue;
                NSRect frame = screen.frame;
                [panel setFrameOrigin:NSMakePoint(NSMidX(frame)-78, NSMidY(frame)-78)];
                label.stringValue = @(number).stringValue;
                [panel orderFrontRegardless];
                [panel displayIfNeeded];
                return true;
            }
        }
        [panel orderOut:nil];
        return !number;
    }
}
