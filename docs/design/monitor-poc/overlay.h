// Included by main.m. All AppKit work runs on the main thread outside the tap.
@interface Badge : NSPanel
@end
@implementation Badge
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

static Badge *panel;
static NSTextField *label;
static const uint16_t digits[]={18,19,20,21,23,22,26,28,25};
static unsigned selected, shown;

static void prepareBadge(void) {
    [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching];
    panel=[[Badge alloc] initWithContentRect:NSMakeRect(0,0,156,156)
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

static void render(void) {
    if (shown==selected) return;
    shown=selected;
    if (!shown) {
        [panel orderOut:nil];
        fprintf(stderr,"hidden\n");
        return;
    }
    // Use AppKit points for the panel, Quartz coordinates only for sorting and warping.
    NSRect frame=[layout[shown-1][2] rectValue];
    [panel setFrameOrigin:NSMakePoint(NSMidX(frame)-78,NSMidY(frame)-78)];
    label.stringValue=@(shown).stringValue;
    [panel orderFrontRegardless];
    [panel displayIfNeeded];
    fprintf(stderr,"show monitor=%u\n",shown);
}

static bool route(uint16_t key,bool down,bool extra,bool repeat) {
    unsigned count=MIN(9,layout.count);
    bool consumed=shortcut(key,down,extra,count,repeat);
    if (!down && selected && (key==58 || key==digits[selected-1])) selected=0;
    if (down && consumed && !repeat && !selected && !cancelled && !finishing) {
        for (unsigned i=0;i<count;i++)
            if (digits[i]==key) selected=i+1;
    }
    return consumed;
}
