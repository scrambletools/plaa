package run.plaa;

import android.content.Context;
import android.content.SharedPreferences;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.Key;
import java.security.KeyStore;
import java.util.Arrays;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.spec.GCMParameterSpec;

/**
 * The assistant's API keys, for crates/plaa/src/android.rs: in plaa's own
 * preferences, encrypted with a key that Android's Keystore makes and never
 * lets out.
 */
final class Keys {
    private static final String STORE = "AndroidKeyStore";
    private static final String ALIAS = "plaa";
    private static final int IV = 12;
    private static final int TAG_BITS = 128;

    private static SharedPreferences kept(Context context) {
        return context.getSharedPreferences("keys", Context.MODE_PRIVATE);
    }

    private static Cipher cipher() throws GeneralSecurityException {
        return Cipher.getInstance("AES/GCM/NoPadding");
    }

    private static KeyStore store() throws Exception {
        KeyStore store = KeyStore.getInstance(STORE);
        store.load(null);
        return store;
    }

    private static Key master() throws Exception {
        Key key = store().getKey(ALIAS, null);
        if (key != null) {
            return key;
        }
        KeyGenerator maker = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE);
        maker.init(new KeyGenParameterSpec.Builder(
                ALIAS, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build());
        return maker.generateKey();
    }

    static synchronized void set(Context context, String name, String secret) throws Exception {
        Cipher cipher = cipher();
        cipher.init(Cipher.ENCRYPT_MODE, master());
        cipher.updateAAD(name.getBytes(StandardCharsets.UTF_8));
        byte[] sealed = cipher.doFinal(secret.getBytes(StandardCharsets.UTF_8));
        byte[] iv = cipher.getIV();
        byte[] all = Arrays.copyOf(iv, iv.length + sealed.length);
        System.arraycopy(sealed, 0, all, iv.length, sealed.length);
        String text = Base64.encodeToString(all, Base64.NO_WRAP);
        if (!kept(context).edit().putString(name, text).commit()) {
            throw new java.io.IOException("the key was not written");
        }
    }

    /** The secret kept as name, or null when there is none. */
    static synchronized String get(Context context, String name) throws Exception {
        String text = kept(context).getString(name, null);
        if (text == null) {
            return null;
        }
        byte[] all = Base64.decode(text, Base64.NO_WRAP);
        Cipher cipher = cipher();
        cipher.init(Cipher.DECRYPT_MODE, master(), new GCMParameterSpec(TAG_BITS, all, 0, IV));
        cipher.updateAAD(name.getBytes(StandardCharsets.UTF_8));
        return new String(cipher.doFinal(all, IV, all.length - IV), StandardCharsets.UTF_8);
    }

    static synchronized void delete(Context context, String name) throws Exception {
        if (!kept(context).edit().remove(name).commit()) {
            throw new java.io.IOException("the key was not removed");
        }
    }
}
