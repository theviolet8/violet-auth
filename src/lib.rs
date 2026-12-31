pub mod app_vault;
pub mod key_provider;
pub mod otp;
pub mod otpauth;
pub mod secure_store;
pub mod store;
pub mod vault;

slint::slint! {
    #[edition = "1.19"]
    export component MainWindow inherits Window {
        title: "Violet Auth";
        preferred-width: 390px;
        preferred-height: 844px;
        background: rgb(5, 47, 37);

        in-out property<bool> splash-visible: true;
        in-out property<string> account-uri: "";
        in-out property<string> account-summary: "Preparing secure vault…";
        in-out property<string> vault-status: "Opening local vault…";
        callback add-account-requested(string);
        private property<bool> pulse: false;

        Timer {
            interval: 1100ms;
            running: root.splash-visible;
            triggered() => { root.pulse = !root.pulse; }
        }

        // Animated emerald-and-gold brand introduction.
        Rectangle {
            opacity: root.splash-visible ? 1 : 0;
            animate opacity { duration: 520ms; easing: ease-in-out; }
            background: rgb(5, 47, 37);

            Rectangle {
                width: 270px;
                height: 270px;
                border-radius: 135px;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2 - 22px;
                background: root.pulse ? rgb(16, 75, 56) : rgb(7, 58, 44);
                opacity: root.pulse ? 0.72 : 0.34;
                animate background { duration: 1000ms; easing: ease-in-out; }
                animate opacity { duration: 1000ms; easing: ease-in-out; }
            }

            Rectangle {
                width: 206px;
                height: 206px;
                border-radius: 103px;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2 - 22px;
                border-width: 1px;
                border-color: root.pulse ? rgb(217, 183, 91) : rgb(148, 120, 59);
                background: rgb(7, 54, 41);
                opacity: root.pulse ? 0.9 : 0.62;
                animate border-color { duration: 1000ms; easing: ease-in-out; }
                animate opacity { duration: 1000ms; easing: ease-in-out; }
                Text {
                    text: "VA";
                    color: rgb(230, 197, 109);
                    font-size: 92px;
                    font-weight: 700;
                    font-family: "serif";
                    horizontal-alignment: center;
                    vertical-alignment: center;
                }
            }

            VerticalLayout {
                alignment: center;
                spacing: 9px;
                y: parent.height / 2 + 142px;
                Text {
                    text: "VIOLET AUTH";
                    color: rgb(230, 197, 109);
                    font-size: 20px;
                    font-weight: 600;
                    letter-spacing: 3px;
                    horizontal-alignment: center;
                }
                Text {
                    text: "AUTHENTICATION";
                    color: rgb(168, 197, 183);
                    font-size: 10px;
                    letter-spacing: 3px;
                    horizontal-alignment: center;
                }
                Rectangle {
                    width: 46px;
                    height: 2px;
                    border-radius: 1px;
                    background: root.pulse ? rgb(54, 214, 160) : rgb(184, 149, 66);
                    animate background { duration: 1000ms; easing: ease-in-out; }
                }
            }
        }

        // Main screen fades in after the timed splash.
        Rectangle {
            opacity: root.splash-visible ? 0 : 1;
            animate opacity { duration: 520ms; easing: ease-in-out; }
            background: rgb(5, 47, 37);

            VerticalLayout {
                padding: 26px;
                spacing: 22px;
                Text {
                    text: "VIOLET AUTH";
                    color: rgb(230, 197, 109);
                    font-size: 13px;
                    letter-spacing: 2px;
                    horizontal-alignment: center;
                }
                Text {
                    text: "Your codes,\nyour device.";
                    color: rgb(241, 246, 243);
                    font-size: 32px;
                    font-weight: 700;
                    horizontal-alignment: center;
                }
                Rectangle {
                    background: rgb(12, 64, 49);
                    border-radius: 18px;
                    border-width: 1px;
                    border-color: rgb(27, 90, 69);
                    VerticalLayout {
                        padding: 22px;
                        spacing: 12px;
                        Text {
                            text: root.account-summary;
                            color: rgb(241, 246, 243);
                            font-size: 20px;
                            font-weight: 600;
                            horizontal-alignment: center;
                            wrap: word-wrap;
                        }
                    }
                }
                TextInput {
                    text <=> root.account-uri;
                    color: rgb(241, 246, 243);
                    font-size: 13px;
                }
                Text {
                    text: root.vault-status;
                    color: rgb(168, 197, 183);
                    font-size: 12px;
                    horizontal-alignment: center;
                }
                Rectangle {
                    background: rgb(19, 132, 94);
                    border-radius: 14px;
                    height: 52px;
                    border-width: 1px;
                    border-color: rgb(53, 184, 135);
                    Text {
                        text: "Add account";
                        color: rgb(255, 255, 255);
                        font-size: 16px;
                        font-weight: 600;
                        horizontal-alignment: center;
                        vertical-alignment: center;
                    }
                    TouchArea {
                        clicked => { root.add-account-requested(root.account-uri); }
                    }
                }
                Text {
                    text: "Offline by design · Local storage";
                    color: rgb(142, 170, 156);
                    font-size: 12px;
                    horizontal-alignment: center;
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    use crate::app_vault::VaultSession;
    use crate::key_provider::AndroidKeyProvider;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    slint::android::init(app).expect("initialize Slint Android backend");
    let ui = MainWindow::new().expect("create Violet Auth window");
    let weak_ui = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(2_100), move || {
        if let Some(ui) = weak_ui.upgrade() {
            ui.set_splash_visible(false);
        }
    });

    let provider = AndroidKeyProvider;
    // Keep the repeated timer alive for the full UI event-loop lifetime.
    let mut refresh_timer = slint::Timer::default();
    let session_result = AndroidKeyProvider::wait_until_initialized(Duration::from_secs(5))
        .and_then(|()| {
            AndroidKeyProvider::vault_path()
                .map_err(|_| crate::key_provider::KeyProviderError::PlatformFailure)
        });
    match session_result {
        Ok(path) => match VaultSession::open_or_create(path, provider) {
            Ok(session) => {
                let session = Rc::new(RefCell::new(session));
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);
                ui.set_account_summary(session.borrow().display_summary(now).into());
                ui.set_vault_status("Secure local vault ready".into());

                // Recompute TOTP values once per second. HOTP values remain
                // stable until their counter is explicitly advanced.
                let weak_refresh = ui.as_weak();
                let session_for_refresh = Rc::clone(&session);
                refresh_timer.start(
                    slint::TimerMode::Repeated,
                    Duration::from_secs(1),
                    move || {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|duration| duration.as_secs())
                            .unwrap_or(0);
                        if let Some(ui) = weak_refresh.upgrade() {
                            ui.set_account_summary(
                                session_for_refresh.borrow().display_summary(now).into(),
                            );
                        }
                    },
                );

                let weak = ui.as_weak();
                let session_for_import = Rc::clone(&session);
                ui.on_add_account_requested(move |uri| {
                    let result = session_for_import.borrow_mut().import_uri(uri.as_str());
                    if let Some(ui) = weak.upgrade() {
                        match result {
                            Ok(()) => {
                                let now = SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .map(|duration| duration.as_secs())
                                    .unwrap_or(0);
                                ui.set_account_summary(
                                    session_for_import.borrow().display_summary(now).into(),
                                );
                                ui.set_vault_status("Account saved securely".into());
                                ui.set_account_uri("".into());
                            }
                            Err(crate::app_vault::AppVaultError::DuplicateAccount) => {
                                ui.set_vault_status("That account is already added".into());
                            }
                            Err(_) => {
                                ui.set_vault_status("Could not import or save account".into())
                            }
                        }
                    }
                });
            }
            Err(_) => ui.set_vault_status("Vault unavailable — existing data was not reset".into()),
        },
        Err(_) => ui.set_vault_status("Secure storage unavailable on this device".into()),
    }

    ui.run().expect("run Violet Auth window");
}

#[cfg(not(target_os = "android"))]
pub fn host_build_marker() {}
