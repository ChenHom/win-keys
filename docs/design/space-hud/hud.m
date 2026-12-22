#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

@interface WKTestMarker : NSPanel
@end
@implementation WKTestMarker
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

static NSMutableArray<WKTestMarker *> *markers;
static int changes;
static void report(void) {
    fprintf(stderr, "space notifications=%d", changes);
    for (WKTestMarker *p in markers)
        fprintf(stderr, " %s:level=%ld visible=%d occluded=%d", p.title.UTF8String,
                (long)p.level, p.visible, !(p.occlusionState & NSWindowOcclusionStateVisible));
    fprintf(stderr, "\n");
}
int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc != 2 || (strcmp(argv[1], "abc") && strcmp(argv[1], "def"))) {
            fprintf(stderr, "usage: hud abc|def\n");
            return 1;
        }
        bool high = !strcmp(argv[1], "def");
        [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];
        NSScreen *screen=nil;
        for (NSScreen *s in NSScreen.screens) {
            if (!screen || NSMinX(s.frame)<NSMinX(screen.frame) ||
                (NSMinX(s.frame)==NSMinX(screen.frame) && NSMaxY(s.frame)>NSMaxY(screen.frame))) screen=s;
        }
        if (!screen) return 2;
        markers=[NSMutableArray array];
        NSRect r=screen.frame;
        CGFloat size=MIN(104, NSWidth(r)/5);
        for (int i=0;i<3;i++) {
            WKTestMarker *p=[[WKTestMarker alloc] initWithContentRect:NSMakeRect(0,0,size,size)
                styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
                backing:NSBackingStoreBuffered defer:NO screen:screen];
            p.releasedWhenClosed=NO;
            p.title=high ? @[@"D",@"E",@"F"][i] : @[@"A",@"B",@"C"][i];
            p.opaque=NO;
            p.backgroundColor=NSColor.clearColor;
            p.ignoresMouseEvents=YES;
            p.hidesOnDeactivate=NO;
            p.hasShadow=NO;
            if (high) {
                p.level=CGWindowLevelForKey(i==1 ? kCGAssistiveTechHighWindowLevelKey : kCGScreenSaverWindowLevelKey);
            } else {
                p.level=i==1 ? CGWindowLevelForKey(kCGOverlayWindowLevelKey) : NSStatusWindowLevel;
            }
            p.animationBehavior=NSWindowAnimationBehaviorNone;
            NSWindowCollectionBehavior behavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
               NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorStationary |
               NSWindowCollectionBehaviorIgnoresCycle;
            if (i==2) {
                if (high) behavior = (behavior & ~NSWindowCollectionBehaviorStationary) | NSWindowCollectionBehaviorTransient;
                else behavior |= NSWindowCollectionBehaviorCanJoinAllApplications;
            }
            p.collectionBehavior=behavior;
            NSView *box=p.contentView;
            box.wantsLayer=YES;
            box.layer.backgroundColor=[NSColor colorWithWhite:0.08 alpha:0.85].CGColor;
            box.layer.borderColor=NSColor.whiteColor.CGColor;
            box.layer.borderWidth=2;
            box.layer.cornerRadius=18;
            NSTextField *text=[NSTextField labelWithString:p.title];
            text.font=[NSFont boldSystemFontOfSize:size*.59];
            text.textColor=NSColor.whiteColor;
            text.alignment=NSTextAlignmentCenter;
            CGFloat h=text.intrinsicContentSize.height;
            text.frame=NSMakeRect(0,(size-h)/2,size,h);
            [box addSubview:text];
            [p setFrameOrigin:NSMakePoint(NSMidX(r)+(i-1)*(size+18)-size/2,NSMidY(r)-size/2)];
            [markers addObject:p];
            [p orderFrontRegardless];
        }
        [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:NSWorkspaceActiveSpaceDidChangeNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n){++changes;report();}];
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowDidChangeOcclusionStateNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n){if([markers containsObject:n.object]) report();}];
        [NSTimer scheduledTimerWithTimeInterval:.3 repeats:NO block:^(NSTimer *t){
            for (WKTestMarker *p in markers) if(!p.visible || p.keyWindow || !NSContainsRect(r,p.frame)) exit(3);
            report();
        }];
        [NSTimer scheduledTimerWithTimeInterval:180 repeats:NO block:^(NSTimer *t){report();exit(0);}];
        [NSApp run];
    }
}
