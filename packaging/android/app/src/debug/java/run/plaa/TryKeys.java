package run.plaa;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.os.Bundle;

/** Keeps a key, reads it back, and has it deleted, for packaging/tests/android.sh. */
public final class TryKeys extends Instrumentation {
    @Override
    public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        start();
    }

    @Override
    public void onStart() {
        Bundle result = new Bundle();
        result.putString("keys", tried());
        finish(Activity.RESULT_OK, result);
    }

    private String tried() {
        Context context = getTargetContext().getApplicationContext();
        String name = "try/ключ";
        String secret = "sk-tried-ü-0123456789";
        try {
            Keys.set(context, name, "another");
            Keys.set(context, name, secret);
            if (!secret.equals(Keys.get(context, name))) {
                return "another key came back";
            }
            for (Object kept : context.getSharedPreferences("keys", Context.MODE_PRIVATE)
                    .getAll().values()) {
                if (kept.toString().contains("tried")) {
                    return "the key is kept as it is";
                }
            }
            Keys.delete(context, name);
            return Keys.get(context, name) == null ? "good" : "the key was not deleted";
        } catch (Exception error) {
            return error.toString();
        }
    }
}
