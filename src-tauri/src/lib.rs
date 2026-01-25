pub mod api;
pub mod credentials;
pub mod icon;
pub mod platform;
pub mod positioner;
pub mod settings;
pub mod tray;
pub mod usage;
pub mod validation;

use api::{ClaudeApiClient, UsageState};
use credentials::{delete_session_key, get_session_key, store_session_key};
use settings::AppSettings;
use validation::SessionKeyInput;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tauri::Manager;
use tauri::WebviewWindowBuilder;
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_store::StoreExt;
use tauri_plugin_updater::UpdaterExt;
use usage::{determine_color, process_usage_response};

#[tauri::command]
async fn get_settings(app: tauri::AppHandle) -> Result<AppSettings, String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    let settings = store
        .get("settings")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    Ok(settings)
}

#[tauri::command]
async fn save_settings(app: tauri::AppHandle, settings: AppSettings) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    store.set(
        "settings",
        serde_json::to_value(&settings).map_err(|e| e.to_string())?,
    );
    store.save().map_err(|e| e.to_string())?;
    let _ = app.emit("settings-changed", &settings);
    Ok(())
}

#[tauri::command]
async fn get_stored_session_key(app: tauri::AppHandle) -> Result<Option<String>, String> {
    match get_session_key() {
        Ok(Some(key)) => return Ok(Some(key)),
        Ok(None) => {}
        Err(_) => {}
    }
    
    let store = app.store("credentials.json").map_err(|e| e.to_string())?;
    let key = store
        .get("session_key")
        .and_then(|v| v.as_str().map(|s| s.to_string()));
    Ok(key)
}

#[tauri::command]
async fn save_session_key(app: tauri::AppHandle, key: String) -> Result<(), String> {
    let validated = SessionKeyInput::new(key).map_err(|e| e.to_string())?;
    
    let _ = store_session_key(&validated.key);
    
    let store = app.store("credentials.json").map_err(|e| e.to_string())?;
    store.set("session_key", serde_json::json!(validated.key));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn clear_session_key(app: tauri::AppHandle) -> Result<(), String> {
    let _ = delete_session_key();
    
    let store = app.store("credentials.json").map_err(|e| e.to_string())?;
    store.delete("session_key");
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[derive(Clone, serde::Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: Option<String>,
    pub date: Option<String>,
}

#[tauri::command]
async fn check_for_updates(app: tauri::AppHandle) -> Result<Option<UpdateInfo>, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;

    match updater.check().await {
        Ok(Some(update)) => Ok(Some(UpdateInfo {
            version: update.version.clone(),
            notes: update.body.clone(),
            date: update.date.map(|d| d.to_string()),
        })),
        Ok(None) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
async fn open_login_window(app: tauri::AppHandle) -> Result<(), String> {
    if app.get_webview_window("login").is_some() {
        if let Some(win) = app.get_webview_window("login") {
            let _ = win.set_focus();
        }
        return Ok(());
    }

    let key_extracted = Arc::new(AtomicBool::new(false));
    let key_extracted_clone = key_extracted.clone();
    let app_handle = app.clone();

    let data_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join("webview-data");

    #[cfg(target_os = "windows")]
    let builder = WebviewWindowBuilder::new(
        &app,
        "login",
        tauri::WebviewUrl::External("https://claude.ai/login".parse().expect("Invalid claude.ai URL")),
    )
    .title("Login to Claude")
    .inner_size(900.0, 750.0)
    .resizable(true)
    .center()
    .data_directory(data_dir)
    .additional_browser_args("--disable-blink-features=AutomationControlled --disable-features=IsolateOrigins,site-per-process");

    #[cfg(not(target_os = "windows"))]
    let builder = WebviewWindowBuilder::new(
        &app,
        "login",
        tauri::WebviewUrl::External("https://claude.ai/login".parse().expect("Invalid claude.ai URL")),
    )
    .title("Login to Claude")
    .inner_size(900.0, 750.0)
    .resizable(true)
    .center()
    .data_directory(data_dir);

    builder
        .on_navigation(move |url| {
            let url_str = url.as_str();

            let is_on_claude_main = url_str == "https://claude.ai/"
                || url_str == "https://claude.ai"
                || url_str.starts_with("https://claude.ai/new")
                || url_str.starts_with("https://claude.ai/chat");

            if is_on_claude_main && !key_extracted_clone.load(Ordering::SeqCst) {
                key_extracted_clone.store(true, Ordering::SeqCst);
                let app_for_extraction = app_handle.clone();

                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_millis(1500)).await;

                    if let Some(login_win) = app_for_extraction.get_webview_window("login") {
                        let script = r#"
                            (function() {
                                const cookies = document.cookie;
                                const sessionKeyMatch = cookies.match(/sessionKey=([^;]+)/);
                                if (sessionKeyMatch) {
                                    window.__TAURI__.core.invoke('receive_session_key', { key: sessionKeyMatch[1] });
                                }
                            })();
                        "#;

                        let _ = login_win.eval(script);
                    }
                });
            }

            true
        })
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn receive_session_key(app: tauri::AppHandle, key: String) -> Result<(), String> {
    let validated = SessionKeyInput::new(key).map_err(|e| e.to_string())?;

    let _ = store_session_key(&validated.key);
    
    let store = app.store("credentials.json").map_err(|e| e.to_string())?;
    store.set("session_key", serde_json::json!(validated.key));
    store.save().map_err(|e| e.to_string())?;

    if let Some(login_window) = app.get_webview_window("login") {
        let _ = login_window.close();
    }

    if let Some(onboarding) = app.get_webview_window("onboarding") {
        let _ = onboarding.close();
    }

    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.emit("login-complete", ());
        let _ = main_window.show();
        let _ = main_window.set_focus();
    }

    Ok(())
}

#[tauri::command]
async fn close_login_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(login_window) = app.get_webview_window("login") {
        login_window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn open_external_login(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url("https://claude.ai/login", None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_usage(app: tauri::AppHandle) -> Result<UsageState, String> {
    let session_key = match get_session_key() {
        Ok(Some(key)) => key,
        _ => {
            let store = app.store("credentials.json").map_err(|e| e.to_string())?;
            store
                .get("session_key")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .ok_or_else(|| "No session key stored".to_string())?
        }
    };

    let client = ClaudeApiClient::new(session_key).map_err(|e| e.to_string())?;

    let orgs = client.fetch_organizations().await.map_err(|e| e.to_string())?;
    let org = orgs.first().ok_or_else(|| "No organization found".to_string())?;
    let org_id = org.uuid.clone();
    let org_name = org.name.clone();

    let usage_response = client.fetch_usage(&org_id).await.map_err(|e| e.to_string())?;
    let extra_response = client.fetch_extra_usage(&org_id).await.ok();

    let usage_state = process_usage_response(&usage_response, extra_response.as_ref(), org_name);

    Ok(usage_state)
}

#[tauri::command]
async fn validate_session_key(key: String) -> Result<String, String> {
    let validated = SessionKeyInput::new(key).map_err(|e| e.to_string())?;

    let client = ClaudeApiClient::new(validated.key).map_err(|e| e.to_string())?;

    let orgs = client.fetch_organizations().await.map_err(|e| {
        match e {
            api::ApiError::Unauthorized => "Session key is invalid or expired".to_string(),
            api::ApiError::NetworkError(msg) => format!("Network error: {}", msg),
            _ => e.to_string(),
        }
    })?;

    let org_name = orgs
        .first()
        .map(|o| o.name.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    Ok(org_name)
}

#[tauri::command]
async fn update_tray_icon(app: tauri::AppHandle, percentage: u8) -> Result<(), String> {
    let color = determine_color(percentage);
    
    if let Some(tray) = app.tray_by_id("main-tray") {
        tray::update_tray_icon(&tray, percentage, color).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

#[tauri::command]
async fn open_onboarding_window(app: tauri::AppHandle) -> Result<(), String> {
    if app.get_webview_window("onboarding").is_some() {
        if let Some(win) = app.get_webview_window("onboarding") {
            let _ = win.set_focus();
        }
        return Ok(());
    }

    WebviewWindowBuilder::new(
        &app,
        "onboarding",
        tauri::WebviewUrl::App("/?view=onboarding".into()),
    )
    .title("Welcome to Usage4Claude")
    .inner_size(400.0, 580.0)
    .resizable(false)
    .center()
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .build()
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn close_onboarding_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("onboarding") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn complete_onboarding(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(onboarding) = app.get_webview_window("onboarding") {
        let _ = onboarding.close();
    }
    
    if let Some(main_window) = app.get_webview_window("main") {
        main_window.emit("onboarding-complete", ()).map_err(|e| e.to_string())?;
        let _ = main_window.show();
        let _ = main_window.set_focus();
    }
    
    Ok(())
}

#[tauri::command]
async fn hide_popover(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn open_settings_window(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_positioner::{Position, WindowExt};
    
    if app.get_webview_window("settings").is_some() {
        if let Some(win) = app.get_webview_window("settings") {
            let _ = win.set_focus();
        }
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(
        &app,
        "settings",
        tauri::WebviewUrl::App("/?view=settings".into()),
    )
    .title("Settings")
    .inner_size(320.0, 400.0)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .visible(false)
    .build()
    .map_err(|e| e.to_string())?;

    let _ = window.move_window(Position::TopRight);
    let _ = window.show();

    Ok(())
}

#[tauri::command]
async fn close_settings_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("settings") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            tray::create_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            get_stored_session_key,
            save_session_key,
            clear_session_key,
            get_app_version,
            check_for_updates,
            open_login_window,
            receive_session_key,
            close_login_window,
            open_external_login,
            fetch_usage,
            validate_session_key,
            update_tray_icon,
            open_onboarding_window,
            close_onboarding_window,
            complete_onboarding,
            hide_popover,
            open_settings_window,
            close_settings_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
