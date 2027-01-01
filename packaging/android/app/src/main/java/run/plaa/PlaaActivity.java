package run.plaa;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.PictureInPictureParams;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Rect;
import android.hardware.display.DisplayManager;
import android.media.projection.MediaProjectionConfig;
import android.media.projection.MediaProjectionManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import android.os.ext.SdkExtensions;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.util.Rational;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import io.github.santuzius.icedandroid.IcedActivity;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/** Methods without "native" are called from Rust, on plaa's own thread. */
public class PlaaActivity extends IcedActivity {
    static native void nativeChosen(String[] pairs);

    static native void nativeOpened(String[] pairs);

    static native void nativeTurned(int rotation);

    static native void nativeAnswered();

    static native void nativeAccent(int color);

    static native void nativeLeaving();

    static native void nativeFloating(boolean floating, boolean closed);

    private static boolean awake;
    private static boolean full;
    private static boolean filled;
    private static boolean sideways;
    private static boolean dark;

    private boolean started;

    private static final int CHOOSE_FILES = 1;
    private static final int ASK = 2;
    private static final int SHARE_SCREEN = 3;

    private String[] screenLabels;
    private boolean screenSound;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getSystemService(DisplayManager.class).registerDisplayListener(turning, null);
        turned();
        dress();
        if (state == null) {
            open(getIntent());
        }
    }

    @Override
    protected void onStart() {
        super.onStart();
        started = true;
        reportAccent();
    }

    @Override
    protected void onPause() {
        nativeLeaving();
        super.onPause();
    }

    @Override
    protected void onStop() {
        started = false;
        super.onStop();
    }

    @Override
    public void onPictureInPictureModeChanged(boolean floating, Configuration config) {
        super.onPictureInPictureModeChanged(floating, config);
        nativeFloating(floating, !floating && !started);
    }

    boolean canFloat() {
        return getPackageManager().hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE);
    }

    void floatPicture(int width, int height) {
        runOnUiThread(() -> {
            View view = getWindow().getDecorView();
            int wide = Math.min(view.getWidth(), view.getHeight() * width / height);
            int tall = Math.min(view.getHeight(), view.getWidth() * height / width);
            int left = (view.getWidth() - wide) / 2;
            int top = (view.getHeight() - tall) / 2;
            try {
                enterPictureInPictureMode(new PictureInPictureParams.Builder()
                        .setAspectRatio(new Rational(width, height))
                        .setSourceRectHint(new Rect(left, top, left + wide, top + tall))
                        .build());
            } catch (IllegalStateException | IllegalArgumentException ignored) {
            }
        });
    }

    @Override
    public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        reportAccent();
    }

    private void reportAccent() {
        nativeAccent(Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
                ? getColor(android.R.color.system_accent1_500)
                : 0);
    }

    @Override
    protected void onDestroy() {
        getSystemService(DisplayManager.class).unregisterDisplayListener(turning);
        super.onDestroy();
    }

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

    void chooseFiles(String library, String files, String cancel) {
        runOnUiThread(() -> new AlertDialog.Builder(this, dark
                        ? android.R.style.Theme_DeviceDefault_Dialog_Alert
                        : android.R.style.Theme_DeviceDefault_Light_Dialog_Alert)
                .setItems(new String[] {library, files}, (dialog, choice) -> {
                    if (choice == 0) {
                        chooseFrom(photoPicker(), gallery(), documents("video/*"));
                    } else {
                        chooseFrom(documents("video/*", "audio/*", "application/ogg"));
                    }
                })
                .setNegativeButton(cancel, (dialog, button) -> nativeChosen(new String[0]))
                .setOnCancelListener(dialog -> nativeChosen(new String[0]))
                .show());
    }

    private void chooseFrom(Intent... pickers) {
        for (Intent picker : pickers) {
            if (picker == null) {
                continue;
            }
            try {
                startActivityForResult(picker, CHOOSE_FILES);
                return;
            } catch (ActivityNotFoundException ignored) {
            }
        }
        nativeChosen(new String[0]);
    }

    private static Intent photoPicker() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU
                && SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) < 2) {
            return null;
        }
        return new Intent(MediaStore.ACTION_PICK_IMAGES)
                .setType("video/*")
                .putExtra(MediaStore.EXTRA_PICK_IMAGES_MAX, MediaStore.getPickImagesMaxLimit());
    }

    private static Intent gallery() {
        return new Intent(Intent.ACTION_PICK)
                .setDataAndType(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, "video/*")
                .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
    }

    private static Intent documents(String... types) {
        return new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*")
                .putExtra(Intent.EXTRA_MIME_TYPES, types)
                .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == SHARE_SCREEN) {
            if (result == Activity.RESULT_OK && data != null) {
                ScreenService.start(this, data, screenSound, screenLabels);
            } else {
                ScreenService.nativeShared(false);
            }
            return;
        }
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

    void shareScreen(boolean sound, String[] labels) {
        runOnUiThread(() -> {
            screenSound = sound;
            screenLabels = labels;
            MediaProjectionManager manager = getSystemService(MediaProjectionManager.class);
            Intent asking = Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE
                    ? manager.createScreenCaptureIntent(
                            MediaProjectionConfig.createConfigForDefaultDisplay())
                    : manager.createScreenCaptureIntent();
            try {
                startActivityForResult(asking, SHARE_SCREEN);
            } catch (ActivityNotFoundException error) {
                ScreenService.nativeShared(false);
            }
        });
    }

    boolean allowed(String[] permissions) {
        for (String permission : permissions) {
            if (checkSelfPermission(permission) != PackageManager.PERMISSION_GRANTED) {
                return false;
            }
        }
        return true;
    }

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

    private String name(Uri file) {
        if (!ContentResolver.SCHEME_CONTENT.equals(file.getScheme())) {
            return null;
        }
        String[] columns = {OpenableColumns.DISPLAY_NAME};
        try (Cursor cursor = getContentResolver().query(file, columns, null, null, null)) {
            return cursor != null && cursor.moveToFirst() ? cursor.getString(0) : null;
        } catch (RuntimeException error) {
            return null;
        }
    }

    static int openFile(Context context, String address) {
        try (ParcelFileDescriptor file =
                context.getContentResolver().openFileDescriptor(Uri.parse(address), "r")) {
            return file == null ? -1 : file.detachFd();
        } catch (IOException | RuntimeException error) {
            return -1;
        }
    }

    void openLink(String address) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(address)));
            } catch (ActivityNotFoundException ignored) {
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
        fillScreen();
        int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
        bars.setSystemBarsAppearance(dark ? 0 : light, light);
    }

    private void fillScreen() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE || full == filled) {
            return;
        }
        if (full && !isInMultiWindowMode()) {
            return;
        }
        filled = full;
        requestFullscreenMode(
                full ? FULLSCREEN_MODE_REQUEST_ENTER : FULLSCREEN_MODE_REQUEST_EXIT, null);
    }
}
