import Foundation
import Sentry

@objc(SurfaceReportingBridge)
public final class ReportingBridge: NSObject {
    private static var activeDSN: String?

    @objc(call:args:done:)
    public static func call(_ op: String, args: [String: Any], done: @escaping (Any?, String?) -> Void) {
        switch op {
        case "enable":
            guard let dsn = args["dsn"] as? String, dsn.utf8.count <= 2048,
                  dsn.range(of: #"\Ahttps://[a-zA-Z0-9]+@[a-zA-Z0-9.-]{1,253}(:[1-9][0-9]{0,4})?/[0-9]+\z"#,
                            options: .regularExpression) != nil,
                  let parts = URLComponents(string: dsn), (parts.port ?? 443) <= 65535,
                  let host = parts.host, host.split(separator: ".", omittingEmptySubsequences: false).allSatisfy({
                      (1...63).contains($0.utf8.count) && !$0.hasPrefix("-") && !$0.hasSuffix("-")
                  }) else {
                done(nil, "invalid_dsn"); return
            }
            if let activeDSN {
                if activeDSN == dsn { done(true, nil) }
                else { done(nil, "disable_first") }
                return
            }
            guard !SentrySDK.isEnabled else { done(nil, "reporting_unavailable"); return }
            SentrySDK.start { options in
                options.dsn = dsn
                options.sendDefaultPii = false
                options.attachScreenshot = false
                options.attachViewHierarchy = false
                options.maxBreadcrumbs = 0
                options.enableAutoSessionTracking = false
            }
            guard SentrySDK.isEnabled else { done(nil, "reporting_unavailable"); return }
            activeDSN = dsn
            done(true, nil)
        case "disable":
            if activeDSN != nil { SentrySDK.close() }
            activeDSN = nil
            done(true, nil)
        case "capture":
            guard activeDSN != nil, SentrySDK.isEnabled, let type = args["type"] as? String, let file = args["file"] as? String,
                  let line = args["line"] as? Int else { done(nil, "reporting_unavailable"); return }
            let event = Event(level: .error)
            event.message = SentryMessage(formatted: "PHP \(type) at \((file as NSString).lastPathComponent):\(line)")
            done(SentrySDK.capture(event: event).sentryIdString, nil)
        default: done(nil, "unknown_operation")
        }
    }
}
