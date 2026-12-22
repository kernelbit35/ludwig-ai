//! Windows registry read helpers for Ludwig Ai.

pub const APP_KEY: &str = "Software\\Ludwig\\Ludwig Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ludwig Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ludwig Ai") },
        RegValue { name: "Version",     value: String::from("v4.3.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ludwig Ai") },
        RegValue { name: "Publisher",       value: String::from("Ludwig") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ludwig Ai\\uninstall.exe\"") },
    ]
}
