package game.goldinsideout;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager.LayoutParams;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/**
 * The game is Rust. This gives it the whole screen: no bars, and the picture goes under the camera's
 * hole. It also shows what went wrong the last time, if anything did.
 */
public class Main extends NativeActivity {
    @Override
    protected void onCreate(Bundle state) {
        // Read it first: the game starts a new file.
        String trouble = trouble();
        LayoutParams p = getWindow().getAttributes();
        p.layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
        getWindow().setAttributes(p);
        getWindow().setDecorFitsSystemWindows(false);
        super.onCreate(state);
        if (trouble != null) {
            String all = "Gold Inside Out, " + Build.MANUFACTURER + " " + Build.MODEL + ", Android " + Build.VERSION.RELEASE + "\n" + trouble;
            new AlertDialog.Builder(this)
                .setTitle("Something went wrong last time")
                .setMessage(all)
                .setPositiveButton("Close", null)
                .setNeutralButton("Copy", (d, w) -> getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Gold Inside Out", all)))
                .show();
        }
    }

    private String trouble() {
        File f = new File(getFilesDir(), "trouble.txt");
        try {
            String s = f.exists() ? new String(Files.readAllBytes(f.toPath()), StandardCharsets.UTF_8) : null;
            f.delete();
            return s;
        } catch (IOException e) {
            return null;
        }
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        WindowInsetsController bars = getWindow().getInsetsController();
        if (focused && bars != null) {
            bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            bars.hide(WindowInsets.Type.systemBars());
        }
    }
}
