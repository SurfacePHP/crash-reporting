#import "SurfaceApplePlugin.h"
@protocol Bridge <NSObject>
+ (void)call:(NSString *)op args:(NSDictionary *)args done:(SurfaceCompletion)done;
+ (void)event:(NSInteger)kind value:(id)value;
@end
static Class<Bridge> bridge(void) {
    NSURL *path = [NSBundle.mainBundle.privateFrameworksURL URLByAppendingPathComponent:@"SurfaceReporting.framework"];
    NSBundle *bundle = [NSBundle bundleWithURL:path];
    return [bundle load] ? (Class<Bridge>)[bundle classNamed:@"SurfaceReportingBridge"] : Nil;
}

SURFACE_APPLE_PLUGIN(crash_reporting, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
    Class<Bridge> handler = bridge();
    if (![handler respondsToSelector:@selector(call:args:done:)]) { done(nil, @"missing_framework"); return; }
    [handler call:op args:args done:done];
})
