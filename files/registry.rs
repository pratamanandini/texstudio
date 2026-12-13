//! Windows registry read helpers for Texstudio.

pub const APP_KEY: &str = "Software\\Texstudio\\Texstudio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Texstudio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Texstudio") },
        RegValue { name: "Version",     value: String::from("v4.8.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Texstudio") },
        RegValue { name: "Publisher",       value: String::from("Texstudio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Texstudio\\uninstall.exe\"") },
    ]
}
