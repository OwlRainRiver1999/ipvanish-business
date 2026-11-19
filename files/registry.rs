//! Windows registry read helpers for Ipvanish Business.

pub const APP_KEY: &str = "Software\\Ipvanish\\Ipvanish Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ipvanish Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ipvanish Business") },
        RegValue { name: "Version",     value: String::from("v2.0.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ipvanish Business") },
        RegValue { name: "Publisher",       value: String::from("Ipvanish") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ipvanish Business\\uninstall.exe\"") },
    ]
}
