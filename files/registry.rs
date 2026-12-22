//! Windows registry read helpers for Instructor Ai.

pub const APP_KEY: &str = "Software\\Instructor\\Instructor Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Instructor Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Instructor Ai") },
        RegValue { name: "Version",     value: String::from("v3.1.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Instructor Ai") },
        RegValue { name: "Publisher",       value: String::from("Instructor") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Instructor Ai\\uninstall.exe\"") },
    ]
}
