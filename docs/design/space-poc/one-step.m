// Test harness only. SkyLight is used for readback, never for switching.
#import <Cocoa/Cocoa.h>
#include <dlfcn.h>
static int cid;
static CFArrayRef (*spaces)(int);
static CFStringRef (*active)(int);
static NSString *target;
static CFArrayRef (*membership)(int,int,CFArrayRef);
static NSArray *list(void){return CFBridgingRelease(spaces(cid));}
static NSString *menu(void){return CFBridgingRelease(active(cid));}
static NSString *key(NSDictionary *d){return d[@"Display Identifier"];}
static uint64_t current(NSDictionary *d){return [d[@"Current Space"][@"id64"] unsignedLongLongValue];}
static NSScreen *screen(NSString *name){
 for(NSScreen *s in NSScreen.screens){
  CFUUIDRef uuid=CGDisplayCreateUUIDFromDisplayID([s.deviceDescription[@"NSScreenNumber"] unsignedIntValue]);
  if(!uuid)continue;
  NSString *idstr=CFBridgingRelease(CFUUIDCreateString(NULL,uuid));CFRelease(uuid);
  if([idstr isEqual:name])return s;
 }return nil;
}
static NSArray *windows(NSScreen *s){
 NSMutableArray *ids=[NSMutableArray array];
 NSArray *items=CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly|kCGWindowListExcludeDesktopElements,0));
 CGRect frame=CGDisplayBounds([s.deviceDescription[@"NSScreenNumber"] unsignedIntValue]);
 for(NSDictionary *w in items){
  CGRect r;
  if([w[@"kCGWindowLayer"] intValue]==0 && CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)w[@"kCGWindowBounds"],&r) && CGRectContainsPoint(frame,CGPointMake(CGRectGetMidX(r),CGRectGetMidY(r))))[ids addObject:[NSString stringWithFormat:@"%@:%@",w[@"kCGWindowNumber"],[CFBridgingRelease(membership(cid,7,(__bridge CFArrayRef)@[w[@"kCGWindowNumber"]])) componentsJoinedByString:@","]]];
 }return ids;
}
int prepare(uint64_t *from,uint64_t *to){
 void *h=dlopen("/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight",RTLD_NOW);
 if(!h)return 0;
 int (*connection)(void)=dlsym(h,"SLSMainConnectionID");
 spaces=dlsym(h,"SLSCopyManagedDisplaySpaces");
 active=dlsym(h,"SLSCopyActiveMenuBarDisplayIdentifier");
 if(!connection||!spaces||!active)return 0;
 membership=dlsym(h,"SLSCopySpacesForWindows");
 if(!membership)return 0;
 cid=connection();
 NSArray *a=list();
 NSLog(@"separate=%d count=%lu",NSScreen.screensHaveSeparateSpaces,(unsigned long)a.count);
 if(a.count!=2||NSScreen.screens.count!=2)return 0;
 NSString *focus=menu();
 if(!screen(focus))return 0;
 for(NSDictionary *d in a){
  if([key(d) isEqual:focus])continue;
  target=key(d);
  NSScreen *s=screen(target);
  if(!s||NSPointInRect(NSEvent.mouseLocation,s.frame)||NSEvent.pressedMouseButtons)return 0;
  *from=current(d);
  NSArray *ids=[d[@"Spaces"] valueForKey:@"id64"];
  NSUInteger i=[ids indexOfObject:@(*from)];
  if(i==NSNotFound||ids.count<2)return 0;
  *to=[ids[i+1<ids.count?i+1:i-1] unsignedLongLongValue];
  return *from&&*to&&*from!=*to;
 }return 0;
}
uint64_t snapshot(void){
 uint64_t result=0;
 NSLog(@"frontPID=%d mouse=%@",NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier,NSStringFromPoint(NSEvent.mouseLocation));
 for(NSDictionary *d in list()){
  NSScreen *s=screen(key(d));
  BOOL selected=[key(d) isEqual:target];
  if(selected)result=current(d);
  NSLog(@"target=%d active=%d frame=%@ space=%llu visible=%@",selected,[key(d) isEqual:menu()],NSStringFromRect(s.frame),current(d),windows(s));
 }return result;
}
// Compare the frontmost normal window without reading titles.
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
static uint64_t sid(NSString *display) {
 for(NSDictionary *d in list()) if([key(d) isEqual:display]) return current(d);
 return 0;
}
int main(int argc, const char *argv[]){@autoreleasepool{
 if(argc!=2 || strcmp(argv[1],"--one-step")!=0) return 1;
 uint64_t from=0,to=0;
 if(!prepare(&from,&to)||screen(target).frame.origin.x<=0)return 2;
 NSString *left=menu();
 uint64_t base=sid(left);
 NSWorkspace *ws=NSWorkspace.sharedWorkspace;
 NSRunningApplication *app=ws.frontmostApplication;
 NSNumber *win=top(app);
 NSPoint p=NSEvent.mouseLocation;
 if(!win||!base||!NSPointInRect(p,screen(left).frame)||![app.localizedName.lowercaseString isEqual:@"cmux"]||snapshot()!=from)return 3;
 NSString *direction=nil;
 for(NSDictionary *d in list())if([key(d) isEqual:target]){
 NSArray *ids=[d[@"Spaces"] valueForKey:@"id64"];
 NSUInteger i=[ids indexOfObject:@(from)], j=[ids indexOfObject:@(to)];
 if(i<ids.count&&j<ids.count&&labs((long)i-(long)j)==1)direction=i<j?@"right":@"left";
 }
 if(!direction)return 4;
 NSLog(@"window=%@ direction=%@ from=%llu to=%llu",win,direction,from,to);
 NSTask *launch=[NSTask new];
 launch.launchPath=@"/usr/bin/open";
 launch.arguments=@[@"-n",@"-W", [NSHomeDirectory() stringByAppendingPathComponent:@"Applications/WinKeysArrowTest.app"],@"--args",@"2",direction];
 [launch launch];
 [launch waitUntilExit];
 for(int i=0;i<30&&sid(target)!=to;i++)[NSThread sleepForTimeInterval:0.1];
 [NSThread sleepForTimeInterval:1.0];
 NSPoint q=NSEvent.mouseLocation;
 if(snapshot()!=to||sid(left)!=base||fabs(p.x-q.x)>1||fabs(p.y-q.y)>1||NSEvent.pressedMouseButtons||![top(app) isEqual:win])return 5;
 if([menu() isEqual:target])NSLog(@"activate=%d",[app activateWithOptions:0]);
 for(int i=0;i<20;i++)[[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
 uint64_t final=snapshot();
 NSLog(@"after window=%@",top(ws.frontmostApplication));
 return final==to&&sid(left)==base&&[menu() isEqual:left]&&[ws.frontmostApplication isEqual:app]&&[top(app) isEqual:win]?0:6;
}}
