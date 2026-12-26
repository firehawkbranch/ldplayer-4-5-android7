//! Windows registry read helpers for Ldplayer 4 5 Android7.

pub const APP_KEY: &str = "Software\\Ldplayer\\Ldplayer 4 5 Android7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ldplayer 4 5 Android7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ldplayer 4 5 Android7") },
        RegValue { name: "Version",     value: String::from("v2.1.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ldplayer 4 5 Android7") },
        RegValue { name: "Publisher",       value: String::from("Ldplayer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ldplayer 4 5 Android7\\uninstall.exe\"") },
    ]
}
