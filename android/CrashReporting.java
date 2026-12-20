package dev.surfacephp.plugins.crashreporting;

import android.app.*;
import android.content.*;
import android.net.Uri;
import android.os.*;
import dev.surfacephp.app.SurfacePlugin;
import java.util.function.Consumer;
import org.json.*;
import io.sentry.*;
import io.sentry.android.core.SentryAndroid;

public final class CrashReporting implements SurfacePlugin {
    static JSONObject result(Object value, String error) {
        try {
            return new JSONObject().put("ok", error == null)
                .put(error == null ? "value" : "error", error != null ? error : value == null ? JSONObject.NULL : value);
        } catch (JSONException impossible) { throw new AssertionError(impossible); }
    }

    public void call(Activity host, String op, JSONObject args, Consumer<JSONObject> done) {
        JSONObject response;
        try {
            Object value = true;
            switch (op) {
                case "enable":
                    String dsn = args.getString("dsn");
                    if (!dsn.matches("https://[a-zA-Z0-9]+@[a-zA-Z0-9.-]+/[0-9]+")) throw new IllegalArgumentException();
                    SentryAndroid.init(host.getApplicationContext(), options -> {
                        options.setDsn(dsn);
                        options.setSendDefaultPii(false);
                        options.setEnableNdk(true);
                        options.setAttachScreenshot(false);
                        options.setAttachViewHierarchy(false);
                        // Sentry 8.16 can crash in sentry_add_breadcrumb with a zero-sized
                        // native queue. Drop breadcrumbs before the NDK observer sees them.
                        options.setBeforeBreadcrumb((breadcrumb, hint) -> null);
                    });
                    break;
                case "disable": Sentry.close(); break;
                case "capture":
                    if (!Sentry.isEnabled()) throw new IllegalStateException();
                    String message = "PHP " + args.getString("type") + " at " + args.getString("file")
                            + ":" + args.getInt("line");
                    value = Sentry.captureMessage(message, SentryLevel.ERROR).toString();
                    break;
                default: throw new IllegalArgumentException();
            }
            response = result(value, null);
        } catch (Exception e) { response = result(null, "reporting_unavailable"); }
        done.accept(response);
    }
}
