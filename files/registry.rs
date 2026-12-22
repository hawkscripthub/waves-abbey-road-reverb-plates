//! Windows registry read helpers for Waves Abbey Road Reverb Plates.

pub const APP_KEY: &str = "Software\\Waves\\Waves Abbey Road Reverb Plates";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Abbey Road Reverb Plates";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Abbey Road Reverb Plates") },
        RegValue { name: "Version",     value: String::from("v3.2.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Abbey Road Reverb Plates") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Abbey Road Reverb Plates\\uninstall.exe\"") },
    ]
}
