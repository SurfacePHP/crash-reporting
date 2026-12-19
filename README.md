# CrashReporting

Opt-in Sentry Android reporting for JVM, NDK and handled PHP exceptions. Private development package, `composer require surfacephp/crash-reporting:dev-main`
after registering this repository as a Composer VCS source. Rebuild the native app.

```php
use Surface\CrashReporting\CrashReporting;

CrashReporting::enable('https://abc123@example.org/1');
CrashReporting::capture(new RuntimeException('not sent'));
```

Call enable only after consent, once per launch. Wait for completion before capture. capture reports the PHP exception class, basename and line; it omits arguments, absolute paths and messages. It does not catch PHP fatals. Upload native symbols separately. disable closes the SDK. Do not grant preview servers access to enable or to production crash data.

Run `composer test` for the PHP bridge contract. Native behavior requires a device.
 Regenerate the manifest AAR with `python3 bin/manifest` after editing XML.


## Additional platforms

iOS: use the platform-bridges SDK. Build `ios/Bridge.swift` in a Swift 5 iOS dynamic framework target named `SurfaceReporting`. Link Sentry Cocoa 8. Upload matching dSYMs for symbolication. Call enable only after consent on each launch. Embed and sign the framework and dependencies under Frameworks before signing the app. Device testing required.


## Desktop support

Desktop supports opt-in handled PHP exception reporting using the Sentry HTTPS Store endpoint. Sends type, basename and line only. No native crash or signal interception, offline queue or screenshots. Requires a Sentry deployment accepting Store events.
