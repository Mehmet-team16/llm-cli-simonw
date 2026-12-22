//! Windows registry read helpers for Llm Cli Simonw.

pub const APP_KEY: &str = "Software\\Llm\\Llm Cli Simonw";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llm Cli Simonw";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llm Cli Simonw") },
        RegValue { name: "Version",     value: String::from("v1.6.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llm Cli Simonw") },
        RegValue { name: "Publisher",       value: String::from("Llm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llm Cli Simonw\\uninstall.exe\"") },
    ]
}
