//! Tauri 2 desktop host for the existing GitHub Pixel Studio editor.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pixel_studio_backend::{
    AppState, api_router,
    auth::{OsTokenStore, config_dir, load_client_id},
    serve_editor,
};
use std::{fs, net::SocketAddr, path::PathBuf, sync::Arc};
use tauri::Manager;

mod oauth;

fn preferred_port(config_dir: &std::path::Path) -> u16 {
    fs::read_to_string(config_dir.join("desktop.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.get("port")?.as_u64())
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port != 0)
        .unwrap_or(8090)
}

fn persist_port(config_dir: &std::path::Path, port: u16) {
    let _ = fs::create_dir_all(config_dir);
    let _ = fs::write(
        config_dir.join("desktop.json"),
        serde_json::json!({ "port": port }).to_string(),
    );
}

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Tokio runtime");
    let config_dir = config_dir();
    let _ = fs::create_dir_all(&config_dir);
    let store = Arc::new(OsTokenStore::new(&config_dir));
    let client_id = Some(oauth::client_id(load_client_id(&config_dir)));
    let state = AppState::desktop(store, client_id).expect("HTTP client");
    let preferred = preferred_port(&config_dir);
    let (listener, addr) = runtime.block_on(async {
        let mut candidate = SocketAddr::from(([127, 0, 0, 1], preferred));
        for fallback in [preferred, 18090, 0] {
            candidate.set_port(fallback);
            if let Ok(listener) = tokio::net::TcpListener::bind(candidate).await {
                let addr = listener.local_addr().expect("loopback address");
                return (listener, addr);
            }
        }
        panic!("Unable to bind a loopback port for GitHub Pixel Studio");
    });
    persist_port(&config_dir, addr.port());
    let dist = if cfg!(feature = "embed") {
        None
    } else {
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend/dist"))
    };
    let app = serve_editor(api_router(state), dist);
    runtime.spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("local editor server");
    });
    let url = format!("http://{addr}");
    tauri::Builder::default()
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                window.navigate(url.parse().expect("local studio URL"))?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("GitHub Pixel Studio desktop window");
}
