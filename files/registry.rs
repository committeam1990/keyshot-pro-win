//! Windows registry read helpers for Keyshot Pro.

pub const APP_KEY: &str = "Software\\Keyshot\\Keyshot Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keyshot Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keyshot Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keyshot Pro") },
        RegValue { name: "Publisher",       value: String::from("Keyshot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keyshot Pro\\uninstall.exe\"") },
    ]
}
