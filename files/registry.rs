//! Windows registry read helpers for Skylum Noiseless Ai.

pub const APP_KEY: &str = "Software\\Skylum\\Skylum Noiseless Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Skylum Noiseless Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Skylum Noiseless Ai") },
        RegValue { name: "Version",     value: String::from("v1.5.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Skylum Noiseless Ai") },
        RegValue { name: "Publisher",       value: String::from("Skylum") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Skylum Noiseless Ai\\uninstall.exe\"") },
    ]
}
