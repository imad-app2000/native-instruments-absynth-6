//! Windows registry read helpers for Native Instruments Absynth 6.

pub const APP_KEY: &str = "Software\\Native\\Native Instruments Absynth 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Native Instruments Absynth 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Native Instruments Absynth 6") },
        RegValue { name: "Version",     value: String::from("v1.1.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Native Instruments Absynth 6") },
        RegValue { name: "Publisher",       value: String::from("Native") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Native Instruments Absynth 6\\uninstall.exe\"") },
    ]
}
