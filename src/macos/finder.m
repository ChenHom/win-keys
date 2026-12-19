// Called on the main thread after the event tap has returned. Only inspect
// owner PID and layer, never window titles, contents or paths.
#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>

bool win_keys_finder_visible(void) {
    @autoreleasepool {
        NSRunningApplication *finder =
            [NSRunningApplication runningApplicationsWithBundleIdentifier:@"com.apple.finder"].firstObject;
        if (!finder) return false;
        pid_t pid = finder.processIdentifier;
        NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
        for (NSDictionary *window in windows) {
            if ([window[(__bridge NSString *)kCGWindowOwnerPID] intValue] == pid &&
                [window[(__bridge NSString *)kCGWindowLayer] intValue] == kCGNormalWindowLevel) {
                return true;
            }
        }
        return false;
    }
}

void win_keys_open_finder(bool visible) {
    @autoreleasepool {
        NSWorkspace *workspace = NSWorkspace.sharedWorkspace;
        NSWorkspaceOpenConfiguration *config = NSWorkspaceOpenConfiguration.configuration;
        NSURL *finder = [NSURL fileURLWithPath:@"/System/Library/CoreServices/Finder.app" isDirectory:YES];
        if (visible) {
            [workspace openApplicationAtURL:finder configuration:config completionHandler:nil];
        } else {
            // Activating Finder alone can leave just the desktop in front.
            NSURL *home = [NSURL fileURLWithPath:NSHomeDirectory() isDirectory:YES];
            [workspace openURLs:@[home] withApplicationAtURL:finder configuration:config completionHandler:nil];
        }
    }
}
