// Standalone AppKit probe. Compare the frontmost normal window without reading titles.
#import <Cocoa/Cocoa.h>
static NSNumber *top(NSRunningApplication *app) {
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, 0));
    for (NSDictionary *w in windows) {
        if ([w[@"kCGWindowOwnerPID"] intValue] == app.processIdentifier &&
            [w[@"kCGWindowLayer"] intValue] == 0)
            return w[@"kCGWindowNumber"];
    }
    return nil;
}
extern bool shortcut(uint16_t, bool, bool, uint8_t, bool);
extern bool post_step(uint16_t);
static NSArray *layout;
static NSRunningApplication *original;
static NSNumber *windowID;
static CGPoint start, target;
static NSMutableArray<NSNumber *> *steps;
static CFMachPortRef tap;
static BOOL started, finishing, cancelled, sending, moved, restored;
static double ready, deadline;
static double now(void) { return NSProcessInfo.processInfo.systemUptime; }
static BOOL nearPoint(CGPoint a, CGPoint b) {
    return fabs(a.x-b.x)<1 && fabs(a.y-b.y)<1;
}
static CGPoint pointer(void) {
    CGEventRef e=CGEventCreate(NULL);
    if (!e) return CGPointMake(NAN,NAN);
    CGPoint p=CGEventGetLocation(e);
    CFRelease(e);
    return p;
}
static NSArray *screens(void) {
    NSMutableArray *result=[NSMutableArray array];
    for (NSScreen *s in NSScreen.screens) {
        NSNumber *idx=s.deviceDescription[@"NSScreenNumber"];
        [result addObject:@[idx,[NSValue valueWithRect:CGDisplayBounds(idx.unsignedIntValue)],s.localizedName]];
    }
    return [result sortedArrayUsingComparator:^NSComparisonResult(NSArray *a, NSArray *b) {
        CGPoint p=[a[1] rectValue].origin, q=[b[1] rectValue].origin;
        if(p.x!=q.x) return p.x<q.x?NSOrderedAscending:NSOrderedDescending;
        if(p.y!=q.y) return p.y<q.y?NSOrderedAscending:NSOrderedDescending;
        return [a[0] compare:b[0]];
    }];
}
static void cancel(void) {
    cancelled=finishing=YES;
    [steps removeAllObjects];
}
void schedule_step(uint8_t n,uint16_t key,bool first) {
    if (cancelled || finishing) return;
    if (first) {
        if (started || n<1 || n>layout.count || NSEvent.pressedMouseButtons) {cancel();return;}
        started=YES;
        start=pointer();
        CGRect r=[layout[n-1][1] rectValue];
        target=CGPointMake(CGRectGetMidX(r),CGRectGetMidY(r));
        original=NSWorkspace.sharedWorkspace.frontmostApplication;
        ready=now()+0.18;
        fprintf(stderr,"begin monitor=%d app=%d\n",n,original.processIdentifier);
    }
    if (steps.count<5) [steps addObject:@(key)];
}
void finish_session(void) {
    finishing=YES;
    fprintf(stderr,"release\n");
}
static CGEventRef handle(CGEventTapProxy proxy, CGEventType type, CGEventRef e, void *data) {
    if (type==kCGEventTapDisabledByTimeout || type==kCGEventTapDisabledByUserInput) {
        cancel(); return e;
    }
    if (CGEventGetIntegerValueField(e,kCGEventSourceUserData)==0x574b504f) return e;
    uint16_t k=CGEventGetIntegerValueField(e,kCGKeyboardEventKeycode);
    CGEventFlags f=CGEventGetFlags(e);
    bool down=type==kCGEventKeyDown;
    if (type==kCGEventFlagsChanged) {
        if(k!=58)return e;
        down=(f & 0x20)!=0 || ((f & kCGEventFlagMaskAlternate) && !(f & 0x40));
    } else if (!((k>=18 && k<=26 && k!=24)|| k==28 || k==123 || k==124)) return e;
    bool extra=(f & (kCGEventFlagMaskCommand|kCGEventFlagMaskShift|kCGEventFlagMaskControl|0x40))!=0;
    bool repeat=down && CGEventGetIntegerValueField(e,kCGKeyboardEventAutorepeat);
    if ((finishing || cancelled) && down && !repeat) return e;
    return shortcut(k,down,extra,(uint8_t)MIN(9,layout.count),repeat)?NULL:e;
}
static void tick(void) {
    if(now()>=deadline)cancel();
    if(sending)return;
    if(started && !cancelled && !moved) {
        windowID=top(original);
        if (!windowID || !nearPoint(pointer(),start) || NSEvent.pressedMouseButtons ||
            ![layout isEqual:screens()] || CGWarpMouseCursorPosition(target)!=0) cancel();
        else { moved=YES; ready=now()+0.18; }
    }
    if(moved && (!nearPoint(pointer(),target)||NSEvent.pressedMouseButtons))cancel();
    if(!cancelled && now()<ready)return;
    if(!cancelled && steps.count) {
        if(![layout isEqual:screens()]) {cancel();return;}
        uint16_t key=steps.firstObject.unsignedShortValue;
        [steps removeObjectAtIndex:0];
        sending=YES;
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
            bool ok=post_step(key);
            dispatch_async(dispatch_get_main_queue(),^{
                sending=NO;
                if(!ok)cancel();
                ready=now()+0.95;
                fprintf(stderr,"step=%s posted=%d\n",key==124?"right":"left",ok);
            });
        });
        return;
    }
    if(!finishing)return;
    if(!restored) {
        restored=YES;
        BOOL safe=moved && nearPoint(pointer(),target) && !NSEvent.pressedMouseButtons && [layout isEqual:screens()];
        if(safe) {
            CGWarpMouseCursorPosition(start);
            if(!cancelled && [top(original) isEqual:windowID]) [original activateWithOptions:0];
        }
        fprintf(stderr,"cancelled=%d cursorRestored=%d\n",cancelled,safe && nearPoint(pointer(),start));
        return;
    }
    CFRunLoopStop(CFRunLoopGetMain());
}
int main(int argc,const char **argv){ @autoreleasepool {
    layout=screens();
    int index=0;
    for(NSArray *s in layout) {
        CGRect r=[s[1] rectValue];
        fprintf(stderr,"%d  %s  display=%u  %.0fx%.0f @ %.0f,%.0f%s\n",++index,
            [s[2] UTF8String],[s[0] unsignedIntValue],r.size.width,r.size.height,r.origin.x,r.origin.y,
            CGRectContainsPoint(r,pointer())?"  cursor":"");
    }
    BOOL allowed=CGPreflightPostEventAccess();
    fprintf(stderr,"post=%d\n",allowed);
    if(argc!=2 || strcmp(argv[1],"--once"))return 0;
    if(!allowed || !layout.count)return 2;
    steps=[NSMutableArray array];
    tap=CGEventTapCreate(kCGSessionEventTap,kCGHeadInsertEventTap,kCGEventTapOptionDefault,
        CGEventMaskBit(kCGEventKeyDown)|CGEventMaskBit(kCGEventKeyUp)|CGEventMaskBit(kCGEventFlagsChanged),
        handle,NULL);
    if(!tap){fprintf(stderr,"tap unavailable\n");return 3;}
    CFRunLoopSourceRef source=CFMachPortCreateRunLoopSource(NULL,tap,0);
    CFRunLoopAddSource(CFRunLoopGetMain(),source,kCFRunLoopCommonModes);
    [NSNotificationCenter.defaultCenter addObserverForName:NSApplicationDidChangeScreenParametersNotification object:nil queue:nil usingBlock:^(NSNotification *note){cancel();}];
    deadline=now()+45;
    NSTimer *timer=[NSTimer scheduledTimerWithTimeInterval:0.02 repeats:YES block:^(NSTimer *t){tick();}];
    fprintf(stderr,"ready 45s\n");
    CFRunLoopRun();
    [timer invalidate];
    CGEventTapEnable(tap,false);
    CFRelease(source);CFRelease(tap);
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.6]];
    NSRunningApplication *after=NSWorkspace.sharedWorkspace.frontmostApplication;
    fprintf(stderr,"app=%d sameWindow=%d\n",after.processIdentifier,[original isEqual:after]&&[top(after) isEqual:windowID]);
    return cancelled?4:0;
}}
