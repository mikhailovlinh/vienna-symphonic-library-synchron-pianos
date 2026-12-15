//! Windows registry read helpers for Vienna Symphonic Library Synchron Pianos.

pub const APP_KEY: &str = "Software\\Vienna\\Vienna Symphonic Library Synchron Pianos";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vienna Symphonic Library Synchron Pianos";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vienna Symphonic Library Synchron Pianos") },
        RegValue { name: "Version",     value: String::from("v3.3.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vienna Symphonic Library Synchron Pianos") },
        RegValue { name: "Publisher",       value: String::from("Vienna") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vienna Symphonic Library Synchron Pianos\\uninstall.exe\"") },
    ]
}
