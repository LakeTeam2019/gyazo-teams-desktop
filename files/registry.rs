//! Windows registry read helpers for Gyazo Teams Desktop.

pub const APP_KEY: &str = "Software\\Gyazo\\Gyazo Teams Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gyazo Teams Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gyazo Teams Desktop") },
        RegValue { name: "Version",     value: String::from("v2.0.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gyazo Teams Desktop") },
        RegValue { name: "Publisher",       value: String::from("Gyazo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gyazo Teams Desktop\\uninstall.exe\"") },
    ]
}
