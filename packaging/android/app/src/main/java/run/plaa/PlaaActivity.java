package run.plaa;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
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

    private static final int CHOOSE_FILES = 1;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        // Only as it first starts: turned or brought back, it opened them.
        if (state == null) {
            open(getIntent());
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
            if (on) {
                getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            } else {
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            }
        });
    }
}
