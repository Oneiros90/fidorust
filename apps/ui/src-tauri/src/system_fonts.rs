use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;

#[derive(Serialize)]
pub struct SystemMonoFont {
    family: String,
    /// In base64.
    data: String,
}

#[tauri::command]
pub fn system_mono_fonts() -> Vec<SystemMonoFont> {
    fidorust_gpu::font::load_system_monospace()
        .into_iter()
        .map(|(family, data)| SystemMonoFont {
            family,
            data: STANDARD.encode(data),
        })
        .collect()
}
