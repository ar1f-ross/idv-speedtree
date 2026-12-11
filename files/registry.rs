//! Windows registry read helpers for Idv Speedtree.

pub const APP_KEY: &str = "Software\\Idv\\Idv Speedtree";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Idv Speedtree";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Idv Speedtree") },
        RegValue { name: "Version",     value: String::from("v4.2.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Idv Speedtree") },
        RegValue { name: "Publisher",       value: String::from("Idv") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Idv Speedtree\\uninstall.exe\"") },
    ]
}
