//! Windows registry read helpers for Wolfram System Modeler.

pub const APP_KEY: &str = "Software\\Wolfram\\Wolfram System Modeler";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wolfram System Modeler";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wolfram System Modeler") },
        RegValue { name: "Version",     value: String::from("v1.8.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wolfram System Modeler") },
        RegValue { name: "Publisher",       value: String::from("Wolfram") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wolfram System Modeler\\uninstall.exe\"") },
    ]
}
