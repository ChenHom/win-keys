#import "../src/macos/space_row.h"
#include <assert.h>

int main(int argc, char **argv) {
    @autoreleasepool {
        NSArray *spaces = @[@{@"id64":@7}, @{@"id64":@1, @"type":@4}, @{@"id64":@2}];
        NSMutableDictionary *sample = [@{@"Display Identifier":@"A", @"Spaces":spaces} mutableCopy];
        for (NSUInteger i = 0; i < 3; i++) {
            sample[@"Current Space"] = spaces[i];
            SpaceRow row = parseRow(@[@{@"Display Identifier":@"B"}, sample], @"A");
            assert(row.left == i && row.right == 2 - i);
        }
        assert(!parseRow(@[sample], @"B").left);
        NSArray *duplicate = @[sample, sample];
        assert(!parseRow(duplicate, @"A").left);
        for (id bad in @[@[], @[spaces[2], spaces[2]], @[spaces[1]], @[NSNull.null], @1]) {
            sample[@"Spaces"] = bad;
            SpaceRow row = parseRow(@[sample], @"A");
            assert(!row.left && !row.right);
        }
        if (argc == 2 && !strcmp(argv[1], "--live")) {
            for (NSScreen *s in NSScreen.screens) {
                SpaceRow row = readRow([s.deviceDescription[@"NSScreenNumber"] unsignedIntValue]);
                printf("left=%lu right=%lu\n", row.left, row.right);
            }
        }
    }
}
