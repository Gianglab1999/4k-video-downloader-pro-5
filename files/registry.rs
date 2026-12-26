//! Windows registry read helpers for 4K Video Downloader Pro 5.

pub const APP_KEY: &str = "Software\\4K\\4K Video Downloader Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\4K Video Downloader Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\4K Video Downloader Pro 5") },
        RegValue { name: "Version",     value: String::from("v2.4.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("4K Video Downloader Pro 5") },
        RegValue { name: "Publisher",       value: String::from("4K") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\4K Video Downloader Pro 5\\uninstall.exe\"") },
    ]
}
