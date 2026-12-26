//! Windows registry read helpers for Tansee Whatsapp Transfer.

pub const APP_KEY: &str = "Software\\Tansee\\Tansee Whatsapp Transfer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tansee Whatsapp Transfer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tansee Whatsapp Transfer") },
        RegValue { name: "Version",     value: String::from("v4.6.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tansee Whatsapp Transfer") },
        RegValue { name: "Publisher",       value: String::from("Tansee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tansee Whatsapp Transfer\\uninstall.exe\"") },
    ]
}
