#import <AppKit/AppKit.h>
#include <dlfcn.h>

// Unknown layouts have no neighbors. Never infer a move from posted keys.
typedef struct { NSUInteger left, right; } SpaceRow;

static NSNumber *spaceID(id space) {
    if (![space isKindOfClass:NSDictionary.class]) return nil;
    NSNumber *value = space[@"id64"];
    return [value isKindOfClass:NSNumber.class] && value.longLongValue > 0 ? value : nil;
}

static SpaceRow parseRow(id snapshot, NSString *uuid) {
    SpaceRow empty = {0, 0};
    if (![snapshot isKindOfClass:NSArray.class] || !uuid.length) return empty;
    NSDictionary *match = nil;
    for (id entry in snapshot) {
        if (![entry isKindOfClass:NSDictionary.class]) return empty;
        if (![uuid isEqual:entry[@"Display Identifier"]]) continue;
        if (match) return empty;
        match = entry;
    }
    NSNumber *active = spaceID(match[@"Current Space"]);
    NSArray *spaces = match[@"Spaces"];
    if (!active || ![spaces isKindOfClass:NSArray.class] || spaces.count > 256) return empty;
    NSMutableSet *seen = [NSMutableSet set];
    NSUInteger index = NSNotFound;
    for (id space in spaces) {
        NSNumber *key = spaceID(space);
        if (!key || [seen containsObject:key]) return empty;
        if ([active isEqual:key]) index = seen.count;
        [seen addObject:key];
    }
    if (index == NSNotFound) return empty;
    return (SpaceRow){index, spaces.count - index - 1};
}

static SpaceRow readRow(CGDirectDisplayID display) {
    static int (*connection)(void);
    static CFArrayRef (*copySpaces)(int);
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        void *handle = dlopen("/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight", RTLD_LAZY);
        if (handle) {
            connection = dlsym(handle, "SLSMainConnectionID");
            copySpaces = dlsym(handle, "SLSCopyManagedDisplaySpaces");
        }
    });
    if (!connection || !copySpaces) return (SpaceRow){0,0};
    CFUUIDRef uuid = CGDisplayCreateUUIDFromDisplayID(display);
    if (!uuid) return (SpaceRow){0,0};
    NSString *name = CFBridgingRelease(CFUUIDCreateString(NULL, uuid));
    CFRelease(uuid);
    int cid = connection();
    return cid ? parseRow(CFBridgingRelease(copySpaces(cid)), name) : (SpaceRow){0,0};
}
