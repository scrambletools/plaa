package run.plaa;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.hardware.display.DisplayManager;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import io.github.santuzius.icedandroid.IcedActivity;

import java.util.ArrayList;
import java.util.List;

/**
 * plaa's activity: what only Java reaches, for crates/plaa/src/android.rs.
 *
 * Methods without "native" are called from Rust, on plaa's own thread.
 */
public class PlaaActivity extends IcedActivity {
    /** The files chosen, each address followed by its name; none when left. */
    static native void nativeChosen(String[] pairs);

    /** Files or an address another app opened plaa with, in pairs as above. */
    static native void nativeOpened(String[] pairs);

    /** How far the display is turned, a Surface.ROTATION_ value. */
    static native void nativeTurned(int rotation);

    /** The question about permissions was answered. */
    static native void nativeAnswered();

    /** How plaa last had the screen, for an activity that follows another. */
    private static boolean awake;
    private static boolean full;
    private static boolean sideways;
    private static boolean dark;

    private static final int CHOOSE_FILES = 1;
    private static final int ASK = 2;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getSystemService(DisplayManager.class).registerDisplayListener(turning, null);
        turned();
        dress();
        // Only as it first starts: turned or brought back, it opened them.
        if (state == null) {
            open(getIntent());
        }
    }

    @Override
    protected void onDestroy() {
        getSystemService(DisplayManager.class).unregisterDisplayListener(turning);
        super.onDestroy();
    }

    /** Hears each turn, also from one side to the other, which is no
     * change of configuration. */
    private final DisplayManager.DisplayListener turning = new DisplayManager.DisplayListener() {
        @Override
        public void onDisplayAdded(int display) {}

        @Override
        public void onDisplayRemoved(int display) {}

        @Override
        public void onDisplayChanged(int display) {
            turned();
        }
    };

    private void turned() {
        if (getDisplay() != null) {
            nativeTurned(getDisplay().getRotation());
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        open(intent);
    }

    private void open(Intent intent) {
        if (!Intent.ACTION_VIEW.equals(intent.getAction()) || intent.getData() == null) {
            return;
        }
        List<Uri> files = new ArrayList<>();
        files.add(intent.getData());
        nativeOpened(pairs(files));
    }

    /** Shows Android's file picker, for sound and video. */
    void chooseFiles() {
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*")
                    .putExtra(Intent.EXTRA_MIME_TYPES, new String[] {"video/*", "audio/*", "application/ogg"})
                    .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
            try {
                startActivityForResult(intent, CHOOSE_FILES);
            } catch (ActivityNotFoundException error) {
                nativeChosen(new String[0]);
            }
        });
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != CHOOSE_FILES) {
            return;
        }
        List<Uri> files = new ArrayList<>();
        if (result == Activity.RESULT_OK && data != null) {
            ClipData several = data.getClipData();
            if (several != null) {
                for (int index = 0; index < several.getItemCount(); index++) {
                    files.add(several.getItemAt(index).getUri());
                }
            } else if (data.getData() != null) {
                files.add(data.getData());
            }
        }
        nativeChosen(pairs(files));
    }

    /** Whether plaa may use all of these, such as the microphone. */
    boolean allowed(String[] permissions) {
        for (String permission : permissions) {
            if (checkSelfPermission(permission) != PackageManager.PERMISSION_GRANTED) {
                return false;
            }
        }
        return true;
    }

    /** Asks for these permissions; nativeAnswered follows. */
    void ask(String[] permissions) {
        runOnUiThread(() -> requestPermissions(permissions, ASK));
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(request, permissions, results);
        if (request == ASK) {
            nativeAnswered();
        }
    }

    private String[] pairs(List<Uri> files) {
        String[] pairs = new String[files.size() * 2];
        for (int index = 0; index < files.size(); index++) {
            Uri file = files.get(index);
            pairs[2 * index] = file.toString();
            pairs[2 * index + 1] = name(file);
        }
        return pairs;
    }

    /** What a file is called, or null where its app does not say. */
    private String name(Uri file) {
        if (!ContentResolver.SCHEME_CONTENT.equals(file.getScheme())) {
            return null;
        }
        String[] columns = {OpenableColumns.DISPLAY_NAME};
        try (Cursor cursor = getContentResolver().query(file, columns, null, null, null)) {
            return cursor != null && cursor.moveToFirst() ? cursor.getString(0) : null;
        } catch (RuntimeException error) {
            // Another app's provider may fail in any way it likes.
            return null;
        }
    }

    void openLink(String address) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(address)));
            } catch (ActivityNotFoundException ignored) {
                // No browser: there is nothing to open it with.
            }
        });
    }

    void keepScreenOn(boolean on) {
        runOnUiThread(() -> {
            awake = on;
            dress();
        });
    }

    void dressScreen(boolean full, boolean sideways, boolean dark) {
        runOnUiThread(() -> {
            PlaaActivity.full = full;
            PlaaActivity.sideways = sideways;
            PlaaActivity.dark = dark;
            dress();
        });
    }

    private void dress() {
        if (awake) {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
        setRequestedOrientation(sideways
                ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                : ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
        WindowInsetsController bars = getWindow().getInsetsController();
        if (bars == null) {
            return;
        }
        bars.setSystemBarsBehavior(
                WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        if (full) {
            bars.hide(WindowInsets.Type.systemBars());
        } else {
            bars.show(WindowInsets.Type.systemBars());
        }
        int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
        bars.setSystemBarsAppearance(dark ? 0 : light, light);
    }
}
