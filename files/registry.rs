//! Windows registry read helpers for Hsmworks.

pub const APP_KEY: &str = "Software\\Hsmworks\\Hsmworks";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hsmworks";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hsmworks") },
        RegValue { name: "Version",     value: String::from("v4.5.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hsmworks") },
        RegValue { name: "Publisher",       value: String::from("Hsmworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hsmworks\\uninstall.exe\"") },
    ]
}
