#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::{Command, Child};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;
use std::sync::{Arc, Mutex};

use tauri::Manager;

fn find_free_port() -> u16 {
    let listener =
        TcpListener::bind("127.0.0.1:0").expect("failed to bind to find free port");
    listener.local_addr().unwrap().port()
}

fn wait_for_port(port: u16) {
    for _ in 0..40 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn start_backend(port: u16, app: &tauri::AppHandle) -> Child {
    let resource_dir = app
        .path()
        .resource_dir()
        .expect("failed to locate resource dir");

    let python = resource_dir
        .join("python-runtime")
        .join("bin")
        .join("python3");

    let launcher = resource_dir
        .join("backend")
        .join("launcher.py");

    Command::new(python)
        .args([
            launcher.to_str().unwrap(),
            &port.to_string(),
        ])
        .spawn()
        .expect("failed to start backend")
}

fn main() {

    tauri::Builder::default()
        .setup(move |app| {

            let port = find_free_port();

            let backend = Arc::new(Mutex::new(start_backend(port, app.handle())));

            wait_for_port(port);

            let url = format!("http://localhost:{}", port);

            if let Some(window) = app.get_webview_window("main") {
                let target = url.parse::<tauri::Url>().unwrap();
                window.navigate(target)?;
            }

            app.manage(backend);

            Ok(())
        })
        .on_window_event(|window, event| {

            if let tauri::WindowEvent::CloseRequested { .. } = event {

                let app = window.app_handle();

                if let Some(backend) = app.try_state::<Arc<Mutex<Child>>>() {

                    if let Ok(mut child) = backend.lock() {
                        let _ = child.kill();
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error running tauri application");
}