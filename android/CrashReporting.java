package dev.surfacephp.plugins.crashreporting;

import android.app.Activity;
import dev.surfacephp.app.SurfacePlugin;
import java.net.URI;
import java.util.function.Consumer;
import org.json.*;
import io.sentry.*;
import io.sentry.android.core.SentryAndroid;
import io.sentry.protocol.SentryId;

public final class CrashReporting implements SurfacePlugin {
    private String destination;
    private boolean destroyed;

    static JSONObject result(Object value, String error) {
        try {
            return new JSONObject().put("ok", error == null)
                .put(error == null ? "value" : "error", error != null ? error : value == null ? JSONObject.NULL : value);
        } catch (JSONException impossible) { throw new AssertionError(impossible); }
    }

    private void disable() {
        if (destination == null) return;
        Sentry.close();
        destination = null;
    }

    @Override public void onHostDestroyed() {
        destroyed = true;
        disable();
    }

    private static String field(JSONObject args, String name) {
        Object entry = args.opt(name);
        if (!(entry instanceof String)) throw new IllegalArgumentException();
        String value = (String)entry;
        if (value.isEmpty() || value.length() > 1024 || value.matches("(?s).*\\p{Cntrl}.*"))
            throw new IllegalArgumentException();
        return value;
    }

    @Override public void call(Activity host, String op, JSONObject args, Consumer<JSONObject> done) {
        if (destroyed) { done.accept(result(null, "cancelled")); return; }
        JSONObject response;
        try {
            Object value = true;
            switch (op) {
                case "enable":
                    String dsn = (String)args.get("dsn");
                    if (dsn.length() > 2048 || !dsn.matches("https://[a-zA-Z0-9]+@[a-zA-Z0-9.-]{1,253}(:[1-9][0-9]{0,4})?/[0-9]+"))
                        throw new IllegalArgumentException();
                    URI uri = URI.create(dsn);
                    if (uri.getHost() == null || uri.getHost().endsWith(".") || uri.getPort() > 65535)
                        throw new IllegalArgumentException();
                    // Do not capture through, replace or close an SDK initialized
                    // by the embedding app or by another plugin.
                    if (destination != null) {
                        if (!destination.equals(dsn) || !Sentry.isEnabled()) throw new IllegalStateException();
                        break;
                    }
                    if (Sentry.isEnabled()) throw new IllegalStateException();
                    SentryAndroid.init(host.getApplicationContext(), options -> {
                        options.setDsn(dsn);
                        options.setSendDefaultPii(false);
                        options.setEnableNdk(true);
                        options.setAttachScreenshot(false);
                        options.setAttachViewHierarchy(false);
                        options.setEnableAutoSessionTracking(false);
                        options.setSendClientReports(false);
                        options.setShutdownTimeoutMillis(1500);
                        options.setConnectionTimeoutMillis(10000);
                        options.setReadTimeoutMillis(10000);
                        // Sentry 8.16 can crash in sentry_add_breadcrumb with a zero-sized
                        // native queue. Drop breadcrumbs before the NDK observer sees them.
                        options.setBeforeBreadcrumb((breadcrumb, hint) -> null);
                    });
                    if (!Sentry.isEnabled()) throw new IllegalStateException();
                    destination = dsn;
                    break;
                case "disable": disable(); break;
                case "capture":
                    if (destination == null || !Sentry.isEnabled()) throw new IllegalStateException();
                    String file = field(args, "file").replace('\\', '/');
                    file = file.substring(file.lastIndexOf('/') + 1);
                    if (file.isEmpty() || !(args.opt("line") instanceof Integer) || args.getInt("line") < 0)
                        throw new IllegalArgumentException();
                    String message = "PHP " + field(args, "type") + " at " + file + ":" + args.getInt("line");
                    SentryId id = Sentry.captureMessage(message, SentryLevel.ERROR);
                    if (id == null || id.equals(SentryId.EMPTY_ID)) throw new IllegalStateException();
                    value = id.toString();
                    break;
                default: throw new IllegalArgumentException();
            }
            response = result(value, null);
        } catch (Exception | LinkageError e) { response = result(null, "reporting_unavailable"); }
        done.accept(response);
    }
}
