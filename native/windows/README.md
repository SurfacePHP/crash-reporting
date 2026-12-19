Desktop supports opt-in handled PHP exception reporting using the Sentry HTTPS Store endpoint. Sends type, basename and line only. No native crash or signal interception, offline queue or screenshots. Requires a Sentry deployment accepting Store events.

Build with `cargo build --release --manifest-path native/windows/Cargo.toml`. Install the library in the SDK plugin cache for this target.
