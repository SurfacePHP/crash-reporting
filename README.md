<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Crash Reporting" width="100%"></a>
</p>

<p align="center"><strong>Opt-in Sentry reporting on Android and iOS for native crashes and handled PHP exceptions</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/crash-reporting"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/crash-reporting?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center"><a href="LICENSE">MIT</a> · <a href="https://opencollective.com/surfacephp">Sponsor SurfacePHP</a></p>

Opt-in Sentry Android reporting for JVM, NDK and handled PHP exceptions.

Install with `composer require surfacephp/crash-reporting`. Rebuild the native app.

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
