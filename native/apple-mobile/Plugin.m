#import "SurfaceApplePlugin.h"
#define SurfacePendingOperation SurfaceReportingOperation
#include "../apple-operation.h"
@protocol SurfaceReportingHandler <NSObject>
+ (void)call:(NSString *)op args:(NSDictionary *)args done:(SurfaceCompletion)done;
@end

static BOOL validCapture(NSDictionary *args) {
    NSNumber *line = args[@"line"];
    NSString *file = args[@"file"];
    return args.count == 3 && surfaceText(args[@"type"], 512) && surfaceText(file, 1024) &&
        [args[@"type"] rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location == NSNotFound &&
        [file rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location == NSNotFound &&
        ![file containsString:@"/"] && ![file containsString:@"\\"] &&
        [line isKindOfClass:NSNumber.class] && !surfaceBoolean(line) && line.doubleValue >= 0 &&
        line.doubleValue <= INT_MAX && line.intValue == line.doubleValue;
}

SURFACE_APPLE_PLUGIN(crash_reporting, ^(NSString *op, NSDictionary *args, SurfaceCompletion done) {
    BOOL capture = [op isEqual:@"capture"];
    if (!capture && ![op isEqual:@"enable"] && ![op isEqual:@"disable"]) { done(nil, @"unknown_operation"); return; }
    if (capture && !validCapture(args)) { done(nil, @"invalid_request"); return; }
    SurfaceReportingOperation *request = [SurfaceReportingOperation begin:^(id value, NSString *error) {
        if (!error && !(capture ? (surfaceMatches(value, @"\\A[0-9a-fA-F]{32}\\z") &&
                ![value isEqual:@"00000000000000000000000000000000"]) : (surfaceBoolean(value) && [value boolValue])))
            error = @"reporting_unavailable";
        done(error ? nil : value, error);
    } seconds:30 timeout:@"reporting_timeout"];
    @try {
        NSURL *path = [NSBundle.mainBundle.privateFrameworksURL URLByAppendingPathComponent:@"SurfaceReporting.framework"];
        NSBundle *bundle = path ? [NSBundle bundleWithURL:path] : nil;
        Class<SurfaceReportingHandler> handler = [bundle load]
            ? (Class<SurfaceReportingHandler>)[bundle classNamed:@"SurfaceReportingBridge"] : Nil;
        if (![handler respondsToSelector:@selector(call:args:done:)]) {
            [request resolve:nil error:@"missing_framework"]; return;
        }
        [handler call:op args:args done:request.callback];
    } @catch (NSException *exception) {
        [request resolve:nil error:@"reporting_unavailable"];
    }
})
