//! Windows registry read helpers for Dmitry Sches Tantra 2.

pub const APP_KEY: &str = "Software\\Dmitry\\Dmitry Sches Tantra 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmitry Sches Tantra 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmitry Sches Tantra 2") },
        RegValue { name: "Version",     value: String::from("v4.0.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmitry Sches Tantra 2") },
        RegValue { name: "Publisher",       value: String::from("Dmitry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmitry Sches Tantra 2\\uninstall.exe\"") },
    ]
}
