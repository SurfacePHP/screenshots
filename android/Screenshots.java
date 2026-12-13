package dev.surfacephp.plugins.screenshots;

import android.app.Activity;
import dev.surfacephp.app.SurfacePlugin;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;
import android.view.Window;
import android.view.WindowManager;
import android.view.PixelCopy;
import android.graphics.Bitmap;
import android.os.Handler;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;

public final class Screenshots implements SurfacePlugin {
    private static void reply(Consumer<JSONObject> done, Object value, String error) {
        try {
            JSONObject response = new JSONObject().put("ok", error == null);
            if (error != null) response.put("error", error);
            else response.put("value", value == null ? JSONObject.NULL : value);
            done.accept(response);
        } catch (JSONException invalid) {
            throw new IllegalStateException(invalid);
        }
    }

    @Override
    public void call(Activity a, String op, JSONObject p, Consumer<JSONObject> done) {
        try {
            Window window = a.getWindow();
            int flag = WindowManager.LayoutParams.FLAG_SECURE;
            boolean secure = (window.getAttributes().flags & flag) != 0;
            if ("protect".equals(op)) {
                if (p.getBoolean("enabled")) window.addFlags(flag);
                else window.clearFlags(flag);
                reply(done, true, null);
            } else if ("isProtected".equals(op)) {
                reply(done, secure, null);
            } else if ("capture".equals(op)) {
                if (secure) throw new IllegalStateException("Window is protected");
                int w = window.getDecorView().getWidth(), h = window.getDecorView().getHeight();
                if (w <= 0 || h <= 0 || (long) w * h > 16000000 || capturing)
                    throw new IllegalStateException("Capture unavailable");
                Bitmap image = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
                PixelCopy.request(window, image, status -> {
                    if (status != PixelCopy.SUCCESS) {
                        image.recycle();
                        capturing = false;
                        reply(done, null, "Window capture failed: " + status);
                        return;
                    }
                    new Thread(() -> {
                        File file = null;
                        try {
                            file = File.createTempFile("capture-", ".png", a.getCacheDir());
                            try (FileOutputStream stream = new FileOutputStream(file)) {
                                if (!image.compress(Bitmap.CompressFormat.PNG, 100, stream)) throw new IOException("PNG failed");
                            }
                            reply(done, file.getAbsolutePath(), null);
                        } catch (Exception e) {
                            if (file != null) file.delete();
                            reply(done, null, e.toString());
                        } finally {
                            image.recycle();
                            capturing = false;
                        }
                    }).start();
                }, new Handler(a.getMainLooper()));
                capturing = true;
            } else throw new IllegalArgumentException("Unknown operation");
        } catch (Exception error) {
            reply(done, null, error.toString());
        }
    }
    private volatile boolean capturing;
}
