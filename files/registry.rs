//! Windows registry read helpers for Axure Rp 11 Team.

pub const APP_KEY: &str = "Software\\Axure\\Axure Rp 11 Team";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Axure Rp 11 Team";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Axure Rp 11 Team") },
        RegValue { name: "Version",     value: String::from("v4.6.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Axure Rp 11 Team") },
        RegValue { name: "Publisher",       value: String::from("Axure") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Axure Rp 11 Team\\uninstall.exe\"") },
    ]
}
