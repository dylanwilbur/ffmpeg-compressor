// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri_plugin_shell::ShellExt;
use tauri_plugin_shell::process::CommandEvent;

// fn main() {
//   app_lib::run();
// }
#[tauri::command]
fn greet(name: &str) -> String {
   format!("Hello, {}!", name)
}

#[tauri::command]
async fn ffmpeg_version(app: tauri::AppHandle) -> Result<String, String> {
    println!("FFmpeg version called!");
    
    let sidecar_result = app.shell().sidecar("ffmpeg");
    if let Err(e) = &sidecar_result {
        println!("Error creating sidecar: {}", e);
        return Err(e.to_string());
    }
    
    let sidecar = sidecar_result.unwrap();
    println!("Sidecar created successfully");
    
    let output = sidecar
        .args(["-version"])
        .output()
        .await;
        
    match output {
        Ok(result) => {
            println!("FFmpeg executed successfully");
            let version_string = String::from_utf8_lossy(&result.stdout).into_owned();
            println!("Version output: {}", version_string);
            Ok(version_string)
        }
        Err(e) => {
            println!("Error executing FFmpeg: {}", e);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
async fn ffmpeg_compress(app: tauri::AppHandle, input_path: &str, output_path: &str, resolution: &str) -> Result<String, String> {

fn main() {
  tauri::Builder::default()
    .plugin(tauri_plugin_shell::init())
    .invoke_handler(tauri::generate_handler![greet, ffmpeg_version])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
