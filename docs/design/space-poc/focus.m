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
static void pump(double seconds) {
    NSDate *until = [NSDate dateWithTimeIntervalSinceNow:seconds];
    while (until.timeIntervalSinceNow > 0) {
        NSEvent *e = [NSApp nextEventMatchingMask:NSEventMaskAny untilDate:until
                                           inMode:NSDefaultRunLoopMode dequeue:YES];
        if (e) [NSApp sendEvent:e];
    }
}
int main(void) { @autoreleasepool {
    NSWorkspace *ws = NSWorkspace.sharedWorkspace;
    NSRunningApplication *original = ws.frontmostApplication;
    NSNumber *before = top(original);
    NSLog(@"screens=%lu original=%d window=%@", (unsigned long)NSScreen.screens.count,
          original.processIdentifier, before);
    if (!before || original.terminated) return 2;
    [NSApplication sharedApplication];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching];
    NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,320,64)
        styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    window.title = @"WinKeysPOC — 焦點還原測試";
    [window center];
    if (![ws.frontmostApplication isEqual:original]) return 3;
    [window makeKeyAndOrderFront:nil];
    [NSApp activate];
    pump(0.7);
    NSLog(@"during=%d key=%d", ws.frontmostApplication.processIdentifier, window.keyWindow);
    if (!window.keyWindow || ![ws.frontmostApplication isEqual:NSRunningApplication.currentApplication]
        || ![top(original) isEqual:before]) return 4;
    BOOL requested = [original activateWithOptions:0];
    pump(0.7);
    NSRunningApplication *after = ws.frontmostApplication;
    NSNumber *last = top(after);
    NSLog(@"requested=%d after=%d window=%@ probeKey=%d", requested,
          after.processIdentifier, last, window.keyWindow);
    return [original isEqual:after] && [last isEqual:before] && !window.keyWindow ? 0 : 5;
}}
