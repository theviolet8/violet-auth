package app.violet.auth;

import android.app.NativeActivity;
import android.os.Bundle;

/**
 * NativeActivity entry point that initializes the Rust-to-Java platform bridge.
 *
 * NativeActivity loads the library declared by android.app.lib_name before
 * onCreate returns; nativeInitialize then captures the VM for Rust callers.
 */
public final class VioletAuthActivity extends NativeActivity {
    private static native void nativeInitialize();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        nativeInitialize();
    }
}
