//! Platform boundary for protecting the vault data-encryption key (DEK).
//!
//! The Rust vault owns content encryption. Platform providers own wrapping
//! and unwrapping the 32-byte DEK. The raw DEK must be zeroized by callers.

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyProviderError {
    NotInitialized,
    InvalidDek,
    InvalidWrappedDek,
    PlatformFailure,
}

impl fmt::Display for KeyProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotInitialized => "platform key provider is not initialized",
            Self::InvalidDek => "invalid data-encryption key",
            Self::InvalidWrappedDek => "invalid wrapped data-encryption key",
            Self::PlatformFailure => "platform key operation failed",
        })
    }
}

impl std::error::Error for KeyProviderError {}

/// Platform implementation that protects a vault DEK at rest.
pub trait DekKeyProvider {
    fn create_wrapping_key(&self) -> Result<(), KeyProviderError>;
    fn wrap_dek(&self, dek: &[u8; 32]) -> Result<Vec<u8>, KeyProviderError>;
    fn unwrap_dek(&self, envelope: &[u8]) -> Result<[u8; 32], KeyProviderError>;
    fn delete_wrapping_key(&self) -> Result<(), KeyProviderError>;
}

#[cfg(target_os = "android")]
mod android {
    use super::{DekKeyProvider, KeyProviderError};
    use jni::{
        JNIEnv, JavaVM,
        objects::{GlobalRef, JByteArray, JClass, JString, JValue},
        sys::{JNIEnv as RawJNIEnv, jclass},
    };
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};
    use zeroize::Zeroize;

    static ANDROID_VM: OnceLock<JavaVM> = OnceLock::new();
    // Resolve app classes on the Java-created NativeActivity thread. FindClass
    // from a native-attached Rust thread may use the system class loader.
    static VAULT_KEY_STORE_CLASS: OnceLock<GlobalRef> = OnceLock::new();

    /// Called by VioletAuthActivity after NativeActivity has loaded the Rust library.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_app_violet_auth_VioletAuthActivity_nativeInitialize(
        raw_env: *mut RawJNIEnv,
        _class: jclass,
    ) {
        let Ok(mut env) = (unsafe { JNIEnv::from_raw(raw_env) }) else {
            return;
        };
        if let Ok(class) = env.find_class("app/violet/auth/crypto/VaultKeyStore") {
            if let Ok(global_class) = env.new_global_ref(class) {
                let _ = VAULT_KEY_STORE_CLASS.set(global_class);
            }
        } else {
            let _ = env.exception_clear();
        }
        if let Ok(vm) = env.get_java_vm() {
            let _ = ANDROID_VM.set(vm);
        }
    }

    pub struct AndroidKeyProvider;

    impl AndroidKeyProvider {
        /// Wait briefly for NativeActivity's onCreate callback to publish JavaVM.
        pub fn wait_until_initialized(timeout: Duration) -> Result<(), KeyProviderError> {
            let started = Instant::now();
            while ANDROID_VM.get().is_none() && started.elapsed() < timeout {
                std::thread::sleep(Duration::from_millis(10));
            }
            if ANDROID_VM.get().is_some() {
                Ok(())
            } else {
                Err(KeyProviderError::NotInitialized)
            }
        }

        /// Copies an OTP code through Android's system clipboard service.
        pub fn copy_otp(code: &str) -> Result<(), KeyProviderError> {
            Self::with_env(|env| {
                let class = Self::local_class(env)?;
                let value = env
                    .new_string(code)
                    .map_err(|_| KeyProviderError::PlatformFailure)?;
                env.call_static_method(
                    class,
                    "bridgeCopyOtp",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&value)],
                )
                .map_err(|_| {
                    let _ = env.exception_clear();
                    KeyProviderError::PlatformFailure
                })?;
                Ok(())
            })
        }

        /// Resolves the app-private no-backup directory supplied by Android.
        pub fn vault_path() -> Result<PathBuf, KeyProviderError> {
            Self::with_env(|env| {
                let class = Self::local_class(env)?;
                let value = env
                    .call_static_method(class, "bridgeVaultPath", "()Ljava/lang/String;", &[])
                    .map_err(|_| {
                        let _ = env.exception_clear();
                        KeyProviderError::PlatformFailure
                    })?
                    .l()
                    .map_err(|_| KeyProviderError::PlatformFailure)?;
                if value.is_null() {
                    return Err(KeyProviderError::PlatformFailure);
                }
                let value = JString::from(value);
                let path: String = env
                    .get_string(&value)
                    .map_err(|_| KeyProviderError::PlatformFailure)?
                    .into();
                if path.is_empty() {
                    return Err(KeyProviderError::PlatformFailure);
                }
                Ok(PathBuf::from(path))
            })
        }

        fn with_env<T>(
            operation: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, KeyProviderError>,
        ) -> Result<T, KeyProviderError> {
            let vm = ANDROID_VM.get().ok_or(KeyProviderError::NotInitialized)?;
            let mut env = vm
                .attach_current_thread()
                .map_err(|_| KeyProviderError::PlatformFailure)?;
            operation(&mut env)
        }

        fn local_class<'local>(
            env: &mut JNIEnv<'local>,
        ) -> Result<JClass<'local>, KeyProviderError> {
            let global = VAULT_KEY_STORE_CLASS
                .get()
                .ok_or(KeyProviderError::NotInitialized)?;
            let local = env
                .new_local_ref(global.as_obj())
                .map_err(|_| KeyProviderError::PlatformFailure)?;
            Ok(JClass::from(local))
        }

        fn call_void(env: &mut JNIEnv<'_>, method: &str) -> Result<(), KeyProviderError> {
            let class = Self::local_class(env)?;
            env.call_static_method(class, method, "()V", &[])
                .map_err(|_| {
                    let _ = env.exception_clear();
                    KeyProviderError::PlatformFailure
                })?;
            Ok(())
        }

        fn call_bytes(
            env: &mut JNIEnv<'_>,
            method: &str,
            input: &[u8],
        ) -> Result<Vec<u8>, KeyProviderError> {
            let class = Self::local_class(env)?;
            let input_array = env
                .byte_array_from_slice(input)
                .map_err(|_| KeyProviderError::PlatformFailure)?;
            let result = env
                .call_static_method(class, method, "([B)[B", &[JValue::Object(&input_array)])
                .map_err(|_| {
                    let _ = env.exception_clear();
                    KeyProviderError::PlatformFailure
                })?
                .l()
                .map_err(|_| KeyProviderError::PlatformFailure)?;
            if result.is_null() {
                return Err(KeyProviderError::PlatformFailure);
            }
            let output = JByteArray::from(result);
            let converted = env.convert_byte_array(&output);
            if method == "bridgeUnwrapDek" {
                if converted.is_err() {
                    let _ = env.exception_clear();
                }
                if let Ok(clear_class) = Self::local_class(env) {
                    if env
                        .call_static_method(
                            clear_class,
                            "bridgeClearBytes",
                            "([B)V",
                            &[JValue::Object(&output)],
                        )
                        .is_err()
                    {
                        let _ = env.exception_clear();
                    }
                } else {
                    let _ = env.exception_clear();
                }
            }
            converted.map_err(|_| KeyProviderError::PlatformFailure)
        }
    }

    impl DekKeyProvider for AndroidKeyProvider {
        fn create_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Self::with_env(|env| Self::call_void(env, "bridgeCreateWrappingKey"))
        }

        fn wrap_dek(&self, dek: &[u8; 32]) -> Result<Vec<u8>, KeyProviderError> {
            Self::with_env(|env| Self::call_bytes(env, "bridgeWrapDek", dek))
        }

        fn unwrap_dek(&self, envelope: &[u8]) -> Result<[u8; 32], KeyProviderError> {
            let mut bytes =
                Self::with_env(|env| Self::call_bytes(env, "bridgeUnwrapDek", envelope))?;
            if bytes.len() != 32 {
                bytes.zeroize();
                return Err(KeyProviderError::InvalidDek);
            }
            let mut dek = [0u8; 32];
            dek.copy_from_slice(&bytes);
            bytes.zeroize();
            Ok(dek)
        }

        fn delete_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Self::with_env(|env| Self::call_void(env, "bridgeDeleteWrappingKey"))
        }
    }

    pub use AndroidKeyProvider as Provider;
}

#[cfg(target_os = "android")]
pub use android::Provider as AndroidKeyProvider;

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeProvider {
        key: [u8; 32],
    }

    impl DekKeyProvider for FakeProvider {
        fn create_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }

        fn wrap_dek(&self, dek: &[u8; 32]) -> Result<Vec<u8>, KeyProviderError> {
            Ok(dek.iter().zip(self.key).map(|(a, b)| a ^ b).collect())
        }

        fn unwrap_dek(&self, envelope: &[u8]) -> Result<[u8; 32], KeyProviderError> {
            if envelope.len() != 32 {
                return Err(KeyProviderError::InvalidWrappedDek);
            }
            let mut dek = [0u8; 32];
            for (index, byte) in envelope.iter().enumerate() {
                dek[index] = byte ^ self.key[index];
            }
            Ok(dek)
        }

        fn delete_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }
    }

    #[test]
    fn provider_contract_round_trips_a_dek() {
        let provider = FakeProvider { key: [0xA5; 32] };
        let original = [0x37; 32];
        let wrapped = provider.wrap_dek(&original).unwrap();
        assert_ne!(wrapped, original);
        assert_eq!(provider.unwrap_dek(&wrapped).unwrap(), original);
    }

    #[test]
    fn provider_contract_rejects_wrong_envelope_length() {
        let provider = FakeProvider { key: [0xA5; 32] };
        assert_eq!(
            provider.unwrap_dek(&[0u8; 31]),
            Err(KeyProviderError::InvalidWrappedDek)
        );
    }
}
