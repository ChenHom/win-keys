#import <AppKit/AppKit.h>

// Resolve only the system copy, even if another app registers the same bundle ID.
static NSURL *settingsURL(void) {
    for (NSString *name in @[@"System Settings", @"System Preferences"]) {
        NSString *path = [NSString stringWithFormat:@"/System/Applications/%@.app", name];
        NSBundle *bundle = [NSBundle bundleWithPath:path];
        if ([bundle.bundleIdentifier isEqualToString:@"com.apple.systempreferences"])
            return bundle.bundleURL;
    }
    return nil;
}

void win_keys_open_settings(void) {
    @autoreleasepool {
        NSURL *url = settingsURL();
        if (!url) {
            fprintf(stderr, "System Settings unavailable\n");
            return;
        }
        NSWorkspaceOpenConfiguration *config = [NSWorkspaceOpenConfiguration configuration];
        config.activates = YES;
        config.createsNewApplicationInstance = NO;
        [NSWorkspace.sharedWorkspace openApplicationAtURL:url configuration:config
            completionHandler:^(NSRunningApplication *app, NSError *error) {
                if (error) fprintf(stderr, "cannot open System Settings\n");
            }];
    }
}
