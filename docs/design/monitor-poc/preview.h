// No tap or tick timer here. Arrow steps stay in memory and cannot reach post_step.
static int preview(void) {
    NSRunningApplication *app=NSWorkspace.sharedWorkspace.frontmostApplication;
    NSNumber *window=top(app);
    CGPoint before=pointer();
    unsigned count=MIN(9,layout.count);
    if (!count) return 1;
    route(58,true,false,false);
    if (route(18,true,true,false) || route(123,true,false,false) || selected) return 2;
    if (count<9 && route(digits[count],true,false,false)) return 3;
    for (unsigned i=0;i<count;i++) {
        uint16_t key=digits[i];
        route(key,true,false,false);
        route(key,true,false,true);
        render();
        [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:1]];
        NSRect r=[layout[i][2] rectValue];
        BOOL centered=nearPoint(NSMakePoint(NSMidX(r),NSMidY(r)),
                               NSMakePoint(NSMidX(panel.frame),NSMidY(panel.frame)));
        BOOL correct=[panel.screen.deviceDescription[@"NSScreenNumber"] isEqual:layout[i][0]];
        BOOL focus=[app isEqual:NSWorkspace.sharedWorkspace.frontmostApplication] &&
                   window && [window isEqual:top(app)] && !panel.keyWindow;
        BOOL stationary=nearPoint(before,pointer());
        fprintf(stderr,"visible=%d target=%d centered=%d sameWindow=%d cursorUnchanged=%d\n",
                panel.visible,correct,centered,focus,stationary);
        if (!panel.visible || !correct || !centered || !focus || !stationary ||
            shown!=i+1 || started || steps.count) return 4;
        route(key,false,false,false);
        render();
        if (panel.visible || finishing) return 5;
    }
    route(18,true,false,false);
    render();
    for (NSNumber *key in @[@124,@123]) {
        route(key.intValue,true,false,false);
        route(key.intValue,true,false,true);
        route(key.intValue,false,false,false);
        render();
        if (!panel.visible || shown!=1) return 6;
    }
    route(58,false,false,false);
    render();
    if (panel.visible || !finishing || ![steps isEqual:@[@124,@123]]) return 7;
    fprintf(stderr,"preview passed (queued only)\n");
    return 0;
}
