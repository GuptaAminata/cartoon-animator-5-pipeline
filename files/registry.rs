//! Windows registry read helpers for Cartoon Animator 5 Pipeline.

pub const APP_KEY: &str = "Software\\Cartoon\\Cartoon Animator 5 Pipeline";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cartoon Animator 5 Pipeline";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cartoon Animator 5 Pipeline") },
        RegValue { name: "Version",     value: String::from("v1.6.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cartoon Animator 5 Pipeline") },
        RegValue { name: "Publisher",       value: String::from("Cartoon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cartoon Animator 5 Pipeline\\uninstall.exe\"") },
    ]
}
