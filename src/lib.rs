pub mod otp;
pub mod otpauth;

slint::slint! {
    export component MainWindow inherits Window {
        title: "Violet Auth";
        preferred-width: 390px;
        preferred-height: 844px;
        background: #101116;
        VerticalLayout {
            padding: 24px;
            spacing: 20px;
            Text { text: "VIOLET AUTH"; color: #c4a7ff; font-size: 13px; horizontal-alignment: center; }
            Text { text: "Your codes,\nyour device."; color: #f4f1fa; font-size: 32px; font-weight: 700; horizontal-alignment: center; }
            Rectangle {
                background: #1b1c25;
                border-radius: 18px;
                VerticalLayout {
                    padding: 20px;
                    spacing: 12px;
                    Text { text: "No accounts yet"; color: #f4f1fa; font-size: 20px; font-weight: 600; horizontal-alignment: center; }
                    Text { text: "Add an authenticator account to see your one-time codes here."; color: #aaa6b5; font-size: 14px; horizontal-alignment: center; wrap: word-wrap; }
                }
            }
            Rectangle {
                background: #8b5cf6;
                border-radius: 14px;
                height: 52px;
                Text { text: "Add account"; color: white; font-size: 16px; font-weight: 600; horizontal-alignment: center; vertical-alignment: center; }
            }
            Text { text: "Offline by design · Local storage"; color: #777382; font-size: 12px; horizontal-alignment: center; }
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("initialize Slint Android backend");
    MainWindow::new().expect("create Violet Auth window").run().expect("run Violet Auth window");
}

#[cfg(not(target_os = "android"))]
pub fn host_build_marker() {}
