use gc_core::{HistoryEntry, PlanInput, Settings};
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

use crate::tauri::{args, invoke};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveCook {
    pub input: PlanInput,
    pub settings: Settings,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Data {
    pub settings: Settings,
    pub history: Vec<HistoryEntry>,
    pub active: Option<ActiveCook>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub commit: String,
    pub identifier: String,
    pub data_dir: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct StepDue {
    pub title: String,
    pub body: String,
}

pub async fn app_info() -> Result<AppInfo, String> {
    invoke("app_info", JsValue::UNDEFINED).await
}

pub async fn load_state() -> Result<Data, String> {
    invoke("load_state", JsValue::UNDEFINED).await
}

pub async fn save_settings(settings: Settings) -> Result<(), String> {
    #[derive(Serialize)]
    struct A {
        settings: Settings,
    }
    invoke("save_settings", args(&A { settings })).await
}

pub async fn save_history(history: Vec<HistoryEntry>) -> Result<(), String> {
    #[derive(Serialize)]
    struct A {
        history: Vec<HistoryEntry>,
    }
    invoke("save_history", args(&A { history })).await
}

pub async fn start_cook(input: PlanInput) -> Result<(), String> {
    #[derive(Serialize)]
    struct A {
        input: PlanInput,
    }
    invoke("start_cook", args(&A { input })).await
}

pub async fn stop_cook() -> Result<(), String> {
    invoke("stop_cook", JsValue::UNDEFINED).await
}

pub async fn test_reminder() -> Result<(), String> {
    invoke("test_reminder", JsValue::UNDEFINED).await
}

pub async fn export_schedule(input: PlanInput, kind: &str) -> Result<Option<String>, String> {
    #[derive(Serialize)]
    struct A<'a> {
        input: PlanInput,
        kind: &'a str,
    }
    invoke("export_schedule", args(&A { input, kind })).await
}

pub async fn print_page() -> Result<(), String> {
    invoke("print_page", JsValue::UNDEFINED).await
}

pub async fn open_link(url: &str) -> Result<(), String> {
    #[derive(Serialize)]
    struct A<'a> {
        url: &'a str,
    }
    invoke("open_link", args(&A { url })).await
}

pub async fn quit_app() -> Result<(), String> {
    invoke("quit_app", JsValue::UNDEFINED).await
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateState {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub checked_at: i64,
    pub newer: bool,
    pub error: Option<String>,
}

pub async fn get_update_state() -> Result<UpdateState, String> {
    invoke("get_update_state", JsValue::UNDEFINED).await
}

pub async fn check_updates_now() -> Result<UpdateState, String> {
    invoke("check_updates_now", JsValue::UNDEFINED).await
}

pub async fn get_update_consent() -> Result<Option<bool>, String> {
    invoke("get_update_consent", JsValue::UNDEFINED).await
}

pub async fn set_update_consent(approved: bool) -> Result<(), String> {
    #[derive(Serialize)]
    struct A {
        approved: bool,
    }
    invoke("set_update_consent", args(&A { approved })).await
}

pub async fn get_update_check_interval() -> Result<u32, String> {
    invoke("get_update_check_interval", JsValue::UNDEFINED).await
}

pub async fn set_update_check_interval(minutes: u32) -> Result<(), String> {
    #[derive(Serialize)]
    struct A {
        minutes: u32,
    }
    invoke("set_update_check_interval", args(&A { minutes })).await
}
