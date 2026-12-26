//! Windows registry read helpers for Nord Piano Manager 3.

pub const APP_KEY: &str = "Software\\Nord\\Nord Piano Manager 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nord Piano Manager 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nord Piano Manager 3") },
        RegValue { name: "Version",     value: String::from("v4.9.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nord Piano Manager 3") },
        RegValue { name: "Publisher",       value: String::from("Nord") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nord Piano Manager 3\\uninstall.exe\"") },
    ]
}
