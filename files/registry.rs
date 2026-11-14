//! Windows registry read helpers for Civil 3D 2026.

pub const APP_KEY: &str = "Software\\Civil\\Civil 3D 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Civil 3D 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Civil 3D 2026") },
        RegValue { name: "Version",     value: String::from("v2.1.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Civil 3D 2026") },
        RegValue { name: "Publisher",       value: String::from("Civil") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Civil 3D 2026\\uninstall.exe\"") },
    ]
}
