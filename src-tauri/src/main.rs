// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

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

    let output = sidecar.args(["-version"]).output().await;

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
async fn ffmpeg_compress(
    app: tauri::AppHandle,
    inputPath: &str,
    outputPath: &str,
    resolution: &str,
) -> Result<String, String> {
    println!("FFmpeg compress called!");

    let sidecar_result = app.shell().sidecar("ffmpeg");
    if let Err(e) = &sidecar_result {
        println!("Error creating sidecar: {}", e);
        return Err(e.to_string());
    }

    let sidecar = sidecar_result.unwrap();
    println!("Sidecar created successfully");

    // Extract numeric value from resolution (e.g., "720p" -> "720")
    let resolution_number = resolution
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    let resolution_height = if resolution_number.is_empty() {
        "720"
    } else {
        &resolution_number
    };

    // Adjust these args as needed — this compresses to the specified resolution using H.264
    let scale_filter = format!("scale=-2:{}", resolution_height);
    let args = [
        "-i",
        inputPath,
        "-vf",
        &scale_filter, // Maintain aspect ratio
        "-c:v",
        "libx264", // H.264 video codec
        "-preset",
        "fast", // Encoding speed/quality tradeoff
        "-crf",
        "28", // Quality factor (lower = better quality)
        "-c:a",
        "aac", // Audio codec
        "-b:a",
        "128k", // Audio bitrate
        outputPath,
    ];

    let output = sidecar.args(args).output().await;

    match output {
        Ok(result) => {
            if result.status.success() {
                println!("Compression successful");
                Ok(String::from("Compression completed successfully."))
            } else {
                let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
                println!("Compression failed: {}", stderr);
                Err(stderr)
            }
        }
        Err(e) => {
            println!("Error running FFmpeg: {}", e);
            Err(e.to_string())
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            ffmpeg_version,
            ffmpeg_compress
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
