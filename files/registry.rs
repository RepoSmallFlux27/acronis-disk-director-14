//! Windows registry read helpers for Acronis Disk Director 14.

pub const APP_KEY: &str = "Software\\Acronis\\Acronis Disk Director 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acronis Disk Director 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acronis Disk Director 14") },
        RegValue { name: "Version",     value: String::from("v3.2.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acronis Disk Director 14") },
        RegValue { name: "Publisher",       value: String::from("Acronis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acronis Disk Director 14\\uninstall.exe\"") },
    ]
}
