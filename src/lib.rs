pub mod otp;
pub mod otpauth;
pub mod vault;
pub mod store;

slint::slint! {
    export component MainWindow inherits Window {
        title: "Violet Auth";
        preferred-width: 390px;
        preferred-height: 844px;
        background: #052f25;

        in-out property<bool> splash-visible: true;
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
            background: #052f25;

            Rectangle {
                width: 270px;
                height: 270px;
                border-radius: 135px;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2 - 22px;
                background: root.pulse ? #104b38 : #073a2c;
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
                border-color: root.pulse ? #d9b75b : #94783b;
                background: #073629;
                opacity: root.pulse ? 0.9 : 0.62;
                animate border-color { duration: 1000ms; easing: ease-in-out; }
                animate opacity { duration: 1000ms; easing: ease-in-out; }
                Text {
                    text: "VA";
                    color: #e6c56d;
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
                    color: #e6c56d;
                    font-size: 20px;
                    font-weight: 600;
                    letter-spacing: 3px;
                    horizontal-alignment: center;
                }
                Text {
                    text: "AUTHENTICATION";
                    color: #a8c5b7;
                    font-size: 10px;
                    letter-spacing: 3px;
                    horizontal-alignment: center;
                }
                Rectangle {
                    width: 46px;
                    height: 2px;
                    border-radius: 1px;
                    background: root.pulse ? #36d6a0 : #b89542;
                    animate background { duration: 1000ms; easing: ease-in-out; }
                }
            }
        }

        // Main screen fades in after the timed splash.
        Rectangle {
            opacity: root.splash-visible ? 0 : 1;
            animate opacity { duration: 520ms; easing: ease-in-out; }
            background: #052f25;

            VerticalLayout {
                padding: 26px;
                spacing: 22px;
                Text {
                    text: "VIOLET AUTH";
                    color: #e6c56d;
                    font-size: 13px;
                    letter-spacing: 2px;
                    horizontal-alignment: center;
                }
                Text {
                    text: "Your codes,\nyour device.";
                    color: #f1f6f3;
                    font-size: 32px;
                    font-weight: 700;
                    horizontal-alignment: center;
                }
                Rectangle {
                    background: #0c4031;
                    border-radius: 18px;
                    border-width: 1px;
                    border-color: #1b5a45;
                    VerticalLayout {
                        padding: 22px;
                        spacing: 12px;
                        Text {
                            text: "No accounts yet";
                            color: #f1f6f3;
                            font-size: 20px;
                            font-weight: 600;
                            horizontal-alignment: center;
                        }
                        Text {
                            text: "Add an authenticator account to see your one-time codes here.";
                            color: #b6c9bf;
                            font-size: 14px;
                            horizontal-alignment: center;
                            wrap: word-wrap;
                        }
                    }
                }
                Rectangle {
                    background: #13845e;
                    border-radius: 14px;
                    height: 52px;
                    border-width: 1px;
                    border-color: #35b887;
                    Text {
                        text: "Add account";
                        color: #ffffff;
                        font-size: 16px;
                        font-weight: 600;
                        horizontal-alignment: center;
                        vertical-alignment: center;
                    }
                }
                Text {
                    text: "Offline by design · Local storage";
                    color: #8eaa9c;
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
    slint::android::init(app).expect("initialize Slint Android backend");
    let ui = MainWindow::new().expect("create Violet Auth window");
    let weak_ui = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(2_100), move || {
        if let Some(ui) = weak_ui.upgrade() {
            ui.set_splash_visible(false);
        }
    });
    ui.run().expect("run Violet Auth window");
}

#[cfg(not(target_os = "android"))]
pub fn host_build_marker() {}
