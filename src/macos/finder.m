// Resolve the system Finder on each request so a relaunch cannot leave a
// cached PID. Activating before Command-N can switch to a Space with an old window.
#import <AppKit/AppKit.h>

pid_t win_keys_resolve_finder(void) {
    @autoreleasepool {
        NSArray *apps = [NSRunningApplication runningApplicationsWithBundleIdentifier:@"com.apple.finder"];
        for (NSRunningApplication *app in apps) {
            if (app.terminated || app.processIdentifier <= 0 ||
                ![app.bundleURL.path isEqualToString:@"/System/Library/CoreServices/Finder.app"]) continue;
            return app.terminated ? 0 : app.processIdentifier;
        }
        return 0;
    }
}
