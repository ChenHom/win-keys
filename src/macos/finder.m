// Resolve the system Finder on each request so a relaunch cannot leave a
// cached PID. AppKit activation alone does not create a new window.
#import <AppKit/AppKit.h>

pid_t win_keys_activate_finder(void) {
    @autoreleasepool {
        NSArray *apps = [NSRunningApplication runningApplicationsWithBundleIdentifier:@"com.apple.finder"];
        for (NSRunningApplication *app in apps) {
            if (app.terminated || app.processIdentifier <= 0 ||
                ![app.bundleURL.path isEqualToString:@"/System/Library/CoreServices/Finder.app"]) continue;
            if (![app activateWithOptions:0] && !app.active) return 0;
            return app.terminated ? 0 : app.processIdentifier;
        }
        return 0;
    }
}
