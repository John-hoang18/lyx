//! Windows registry read helpers for Lyx.

pub const APP_KEY: &str = "Software\\Lyx\\Lyx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lyx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lyx") },
        RegValue { name: "Version",     value: String::from("v4.5.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lyx") },
        RegValue { name: "Publisher",       value: String::from("Lyx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lyx\\uninstall.exe\"") },
    ]
}
