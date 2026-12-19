import Foundation
import Sentry

@objc(SurfaceReportingBridge)
public final class ReportingBridge: NSObject {
    private static var enabled = false

    @objc(call:args:done:)
    public static func call(_ op: String, args: [String: Any], done: @escaping (Any?, String?) -> Void) {
        switch op {
        case "enable":
            guard let dsn = args["dsn"] as? String,
                  dsn.range(of: #"\Ahttps://[a-zA-Z0-9]+@[a-zA-Z0-9.-]+/[0-9]+\z"#,
                            options: .regularExpression) != nil else {
                done(nil, "invalid_dsn"); return
            }
            if enabled { SentrySDK.close() }
            SentrySDK.start { options in
                options.dsn = dsn
                options.sendDefaultPii = false
                options.attachScreenshot = false
                options.attachViewHierarchy = false
                options.maxBreadcrumbs = 0
                options.enableAutoSessionTracking = false
            }
            enabled = true
            done(true, nil)
        case "disable":
            if enabled { SentrySDK.close() }
            enabled = false
            done(true, nil)
        case "capture":
            guard enabled, let type = args["type"] as? String, let file = args["file"] as? String,
                  let line = args["line"] as? Int else { done(nil, "reporting_unavailable"); return }
            let event = Event(level: .error)
            event.message = SentryMessage(formatted: "PHP \(type) at \((file as NSString).lastPathComponent):\(line)")
            done(SentrySDK.capture(event: event).sentryIdString, nil)
        default: done(nil, "unknown_operation")
        }
    }
}
