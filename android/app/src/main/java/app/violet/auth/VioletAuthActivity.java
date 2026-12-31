package app.violet.auth;

import android.app.NativeActivity;
import android.os.Bundle;

import app.violet.auth.crypto.VaultKeyStore;

/**
 * NativeActivity entry point that initializes the Rust-to-Java platform bridge.
 */
public final class VioletAuthActivity extends NativeActivity {
    private static native void nativeInitialize();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        VaultKeyStore.initialize(getApplicationContext());
        nativeInitialize();
    }
}
