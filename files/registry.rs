//! Windows registry read helpers for Polyverse Manipulator.

pub const APP_KEY: &str = "Software\\Polyverse\\Polyverse Manipulator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Polyverse Manipulator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Polyverse Manipulator") },
        RegValue { name: "Version",     value: String::from("v4.1.13") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Polyverse Manipulator") },
        RegValue { name: "Publisher",       value: String::from("Polyverse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Polyverse Manipulator\\uninstall.exe\"") },
    ]
}
