//! Windows registry read helpers for Cerbero Suite Advanced.

pub const APP_KEY: &str = "Software\\Cerbero\\Cerbero Suite Advanced";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cerbero Suite Advanced";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cerbero Suite Advanced") },
        RegValue { name: "Version",     value: String::from("v2.7.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cerbero Suite Advanced") },
        RegValue { name: "Publisher",       value: String::from("Cerbero") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cerbero Suite Advanced\\uninstall.exe\"") },
    ]
}
