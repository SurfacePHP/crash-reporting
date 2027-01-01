<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Crash Reporting" width="100%"></a>
</p>

<p align="center"><strong>Opt-in Sentry reporting on Android and iOS for native crashes and handled PHP exceptions</strong></p>

<p align="center"><a href="LICENSE">MIT</a> · <a href="https://opencollective.com/surfacephp">Sponsor SurfacePHP</a></p>

Opt-in Sentry Android reporting for JVM, NDK and handled PHP exceptions.

With the private catalog configured, run `surface plugin add crash-reporting`
in the project. Rebuild the native app. Use the `cloud` example with its
synthetic exception and local observer before configuring a test DSN.

```php
use Surface\CrashReporting\CrashReporting;

// After consent. Supply closures for $recordEventId and $onError.
CrashReporting::enable('https://abc123@example.org/1')->then(
    static function () use ($recordEventId, $onError) {
        CrashReporting::capture(new RuntimeException('omitted'))->then($recordEventId, $onError);
    },
    $onError,
);
```

Call enable only after consent, once per launch. Wait for completion before capture. capture reports the PHP exception class, basename and line; it omits arguments, absolute paths and messages. It does not catch PHP fatals. Upload native symbols separately. disable closes the SDK. Do not grant preview servers access to enable or to production crash data.

On Android, rebuild the host on upgrade. Use `disable()` before changing
the DSN; enabling the same DSN twice is safe. The plugin will not take over
another Sentry instance. It closes its own SDK on host destruction and
reports `reporting_unavailable` on startup failure, capture without opt-in,
or a discarded event. A nonzero event ID indicates local SDK acceptance.
Delivery is asynchronous, subject to network availability and SDK caching.
Disable prevents new reports; it cannot recall an event already submitted.

Run `composer test` for the PHP bridge contract. Native behavior requires a device.
 Regenerate the manifest AAR with `php bin/manifest` after editing XML.


## Additional platforms

iOS: use the platform-bridges SDK. Build `ios/Bridge.swift` in a Swift 5 iOS dynamic framework target named `SurfaceReporting`. Link Sentry Cocoa 8. Upload matching dSYMs for symbolication. Call enable only after consent on each launch. Embed and sign the framework and dependencies under Frameworks before signing the app. Device testing required.

Rebuild both targets together (Sentry Cocoa 8.55.0 API). `disable_first`
requires an explicit `disable()` before changing the DSN. A discarded event
or an existing SDK owned by another component reports `reporting_unavailable`.
The iOS adapter accepts a nonzero 32-digit hexadecimal event ID as the SDK's
local receipt. After `reporting_timeout` (30 seconds) or `host_closed`, avoid
resending automatically: the provider may already have received the event.


## Desktop support

Desktop supports opt-in handled PHP exception reporting using the Sentry HTTPS Store endpoint. Sends type, basename and line only. No native crash or signal interception, offline queue or screenshots. Requires a Sentry deployment accepting Store events.

An explicit HTTPS port in the public DSN is supported. For a private CA, set
`SURFACE_CRASH_REPORTING_CA_FILE` to an absolute path to one PEM CA certificate
when building your desktop app. Leave it unset for normal public roots.
The package includes only the exported certificate. Always protect the app
and plugin directory against modifications. Capture fails if the reported
event ID differs from the one sent, the 15-second deadline expires or TLS
fails. Call `disable()` before changing the DSN. Disabling cancels pending
work; a request already received by the service cannot be recalled.
