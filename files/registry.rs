//! Windows registry read helpers for Scummvm 2 10.

pub const APP_KEY: &str = "Software\\Scummvm\\Scummvm 2 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scummvm 2 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scummvm 2 10") },
        RegValue { name: "Version",     value: String::from("v2.7.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scummvm 2 10") },
        RegValue { name: "Publisher",       value: String::from("Scummvm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scummvm 2 10\\uninstall.exe\"") },
    ]
}
