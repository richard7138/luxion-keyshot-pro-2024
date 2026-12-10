//! Windows registry read helpers for Luxion Keyshot Pro 2024.

pub const APP_KEY: &str = "Software\\Luxion\\Luxion Keyshot Pro 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Luxion Keyshot Pro 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Luxion Keyshot Pro 2024") },
        RegValue { name: "Version",     value: String::from("v1.9.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Luxion Keyshot Pro 2024") },
        RegValue { name: "Publisher",       value: String::from("Luxion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Luxion Keyshot Pro 2024\\uninstall.exe\"") },
    ]
}
