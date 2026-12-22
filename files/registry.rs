//! Windows registry read helpers for Qodo Gen.

pub const APP_KEY: &str = "Software\\Qodo\\Qodo Gen";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Qodo Gen";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Qodo Gen") },
        RegValue { name: "Version",     value: String::from("v4.7.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Qodo Gen") },
        RegValue { name: "Publisher",       value: String::from("Qodo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Qodo Gen\\uninstall.exe\"") },
    ]
}
