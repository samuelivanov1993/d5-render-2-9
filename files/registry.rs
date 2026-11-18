//! Windows registry read helpers for D5 Render 2 9.

pub const APP_KEY: &str = "Software\\D5\\D5 Render 2 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\D5 Render 2 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\D5 Render 2 9") },
        RegValue { name: "Version",     value: String::from("v2.3.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("D5 Render 2 9") },
        RegValue { name: "Publisher",       value: String::from("D5") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\D5 Render 2 9\\uninstall.exe\"") },
    ]
}
