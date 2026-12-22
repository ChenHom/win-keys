// Offline target checks. No Accessibility access or menu commands.
// clang -fobjc-arc -framework AppKit -framework Carbon tests/apple-menu.m -o target/menu-test
#import "../src/macos/apple_menu.m"
#include <assert.h>

int main(void) {
    @autoreleasepool {
        for (NSString *title in @[@"Apple", @"Apple Menu", @"Apple 選單", @""]) {
            assert(appleItem(@"AXMenuBarItem", title));
            assert(!appleItem(@"AXMenuItem", title));
        }
        assert(!appleItem(@"AXMenuBarItem", @"File"));
        assert(!appleItem(@"AXMenuBarItem", nil));
        assert(!appleItem(nil, @"Apple"));
        assert(!attribute(nil, kAXMenuBarAttribute));
        assert(!attribute(@"invalid", kAXTitleAttribute));
    }
}
