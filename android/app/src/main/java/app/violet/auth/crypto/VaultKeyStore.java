package app.violet.auth.crypto;

import android.content.Context;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;

import java.io.File;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.Key;
import java.security.KeyStore;
import java.util.Arrays;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Android Keystore-backed wrapper for the Rust vault's 32-byte DEK.
 *
 * The AES key never leaves Android Keystore. Callers must persist only the
 * returned wrapped envelope and must clear DEK byte arrays when finished.
 */
public final class VaultKeyStore {
    private static final String ANDROID_KEY_STORE = "AndroidKeyStore";
    private static final VaultKeyStore BRIDGE_INSTANCE = new VaultKeyStore();
    private static volatile Context applicationContext;
    private static final String DEFAULT_ALIAS = "app.violet.auth.vault.wrap.v1";
    private static final byte[] MAGIC = new byte[] {'V', 'A', 'K', 'W'};
    private static final byte FORMAT_VERSION = 1;
    private static final int IV_LENGTH = 12;
    private static final int DEK_LENGTH = 32;
    private static final int TAG_LENGTH_BITS = 128;
    private static final int TAG_LENGTH_BYTES = TAG_LENGTH_BITS / 8;
    private static final int HEADER_LENGTH = MAGIC.length + 2;
    private static final int ENVELOPE_LENGTH =
            HEADER_LENGTH + IV_LENGTH + DEK_LENGTH + TAG_LENGTH_BYTES;
    private static final int MAX_ENVELOPE_LENGTH = 128;
    private static final byte[] AAD = (
            "app.violet.auth|violet-auth-vault|dek-wrap|v1"
    ).getBytes(StandardCharsets.UTF_8);

    private final String alias;

    public VaultKeyStore() {
        this(DEFAULT_ALIAS);
    }

    /** Package-visible alias injection keeps instrumentation tests isolated. */
    VaultKeyStore(String alias) {
        if (alias == null || alias.trim().isEmpty()) {
            throw new IllegalArgumentException("Keystore alias must not be empty");
        }
        this.alias = alias;
    }

    /**
     * Creates the wrapping key for a new vault, or returns if it already exists.
     * Do not call this as a recovery action when an existing vault key is missing.
     */
    public synchronized void createWrappingKey() throws GeneralSecurityException {
        KeyStore keyStore = loadKeyStore();
        if (keyStore.containsAlias(alias)) {
            Key existing = keyStore.getKey(alias, null);
            if (!(existing instanceof SecretKey)) {
                throw new GeneralSecurityException("Vault wrapping key is unavailable");
            }
            return;
        }

        KeyGenerator generator = KeyGenerator.getInstance(
                KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEY_STORE);
        KeyGenParameterSpec spec = new KeyGenParameterSpec.Builder(
                alias,
                KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(256)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setRandomizedEncryptionRequired(true)
                .build();
        generator.init(spec);
        generator.generateKey();
    }

    /** Encrypts exactly one 256-bit DEK; requires an already-created key. */
    public synchronized byte[] wrapDek(byte[] dek) throws GeneralSecurityException {
        requireDek(dek);
        SecretKey key = requireExistingKey();
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE, key);
        cipher.updateAAD(AAD);
        byte[] ciphertext = cipher.doFinal(dek);
        byte[] iv = cipher.getIV();

        if (iv == null || iv.length != IV_LENGTH
                || ciphertext.length != DEK_LENGTH + TAG_LENGTH_BYTES) {
            throw new GeneralSecurityException("Unexpected AES-GCM output parameters");
        }

        ByteBuffer envelope = ByteBuffer.allocate(ENVELOPE_LENGTH);
        envelope.put(MAGIC);
        envelope.put(FORMAT_VERSION);
        envelope.put((byte) IV_LENGTH);
        envelope.put(iv);
        envelope.put(ciphertext);
        return envelope.array();
    }

    /** Authenticates and unwraps a DEK; never creates a replacement key. */
    public synchronized byte[] unwrapDek(byte[] envelope)
            throws GeneralSecurityException {
        if (envelope == null || envelope.length > MAX_ENVELOPE_LENGTH
                || envelope.length != ENVELOPE_LENGTH) {
            throw new GeneralSecurityException("Invalid wrapped DEK envelope");
        }

        ByteBuffer input = ByteBuffer.wrap(envelope);
        byte[] magic = new byte[MAGIC.length];
        input.get(magic);
        byte version = input.get();
        int ivLength = input.get() & 0xff;
        if (!Arrays.equals(magic, MAGIC)
                || version != FORMAT_VERSION
                || ivLength != IV_LENGTH) {
            throw new GeneralSecurityException("Unsupported wrapped DEK envelope");
        }

        byte[] iv = new byte[IV_LENGTH];
        input.get(iv);
        byte[] ciphertext = new byte[input.remaining()];
        input.get(ciphertext);

        SecretKey key = requireExistingKey();
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, key, new GCMParameterSpec(TAG_LENGTH_BITS, iv));
        cipher.updateAAD(AAD);
        byte[] dek = cipher.doFinal(ciphertext);
        if (dek.length != DEK_LENGTH) {
            Arrays.fill(dek, (byte) 0);
            throw new GeneralSecurityException("Unwrapped DEK has an invalid length");
        }
        return dek;
    }

    /** Supplies the app-private context before Rust asks for the vault location. */
    public static void initialize(Context context) {
        if (context == null) throw new IllegalArgumentException("Context is required");
        applicationContext = context.getApplicationContext();
    }

    /** Returns a non-backed-up, app-private vault file path. */
    public static String bridgeVaultPath() {
        Context context = applicationContext;
        if (context == null) throw new IllegalStateException("Vault context is not initialized");
        return new File(context.getNoBackupFilesDir(), "vault.dat").getAbsolutePath();
    }

    /** JNI entry points. DEK input/output arrays are cleared after crossing the bridge. */
    public static void bridgeCreateWrappingKey() throws GeneralSecurityException {
        BRIDGE_INSTANCE.createWrappingKey();
    }

    public static byte[] bridgeWrapDek(byte[] dek) throws GeneralSecurityException {
        try {
            return BRIDGE_INSTANCE.wrapDek(dek);
        } finally {
            if (dek != null) Arrays.fill(dek, (byte) 0);
        }
    }

    public static byte[] bridgeUnwrapDek(byte[] envelope) throws GeneralSecurityException {
        return BRIDGE_INSTANCE.unwrapDek(envelope);
    }

    /** Copies a one-time code without logging or persisting it in app storage. */
    public static void bridgeCopyOtp(String code) {
        Context context = applicationContext;
        if (context == null) throw new IllegalStateException("Vault context is not initialized");
        if (code == null || !code.matches("[0-9]{6,8}")) {
            throw new IllegalArgumentException("Invalid OTP code");
        }
        android.content.ClipboardManager clipboard =
                (android.content.ClipboardManager) context.getSystemService(Context.CLIPBOARD_SERVICE);
        if (clipboard == null) throw new IllegalStateException("Clipboard service unavailable");
        clipboard.setPrimaryClip(android.content.ClipData.newPlainText("Violet Auth code", code));
    }

    public static void bridgeDeleteWrappingKey() throws GeneralSecurityException {
        BRIDGE_INSTANCE.deleteWrappingKey();
    }

    public static void bridgeClearBytes(byte[] value) {
        if (value != null) Arrays.fill(value, (byte) 0);
    }

    /** Deletes a key only when the caller has confirmed a vault reset. */
    public synchronized void deleteWrappingKey() throws GeneralSecurityException {
        KeyStore keyStore = loadKeyStore();
        keyStore.deleteEntry(alias);
    }

    private SecretKey requireExistingKey() throws GeneralSecurityException {
        KeyStore keyStore = loadKeyStore();
        Key key = keyStore.getKey(alias, null);
        if (!(key instanceof SecretKey)) {
            throw new GeneralSecurityException("Vault wrapping key is missing");
        }
        return (SecretKey) key;
    }

    private static KeyStore loadKeyStore() throws GeneralSecurityException {
        KeyStore keyStore = KeyStore.getInstance(ANDROID_KEY_STORE);
        try {
            keyStore.load(null);
        } catch (java.io.IOException e) {
            throw new GeneralSecurityException("Unable to access Android Keystore", e);
        } catch (java.security.cert.CertificateException e) {
            throw new GeneralSecurityException("Unable to access Android Keystore", e);
        }
        return keyStore;
    }

    private static void requireDek(byte[] dek) throws GeneralSecurityException {
        if (dek == null || dek.length != DEK_LENGTH) {
            throw new GeneralSecurityException("DEK must be exactly 32 bytes");
        }
    }
}
