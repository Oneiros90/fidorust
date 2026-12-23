//! Drawings and libraries that the system asks to open.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use tauri::State;

/// Files to open that the interface has not taken yet: the first ones come before it is ready.
pub struct PendingOpens(Mutex<Vec<PathBuf>>);

#[derive(Serialize)]
pub struct OpenedFile {
    name: String,
    /// In base64.
    data: String,
}

impl PendingOpens {
    /// On macOS the files are not arguments: they come to `on_opened`.
    pub fn from_command_line() -> Self {
        let paths = std::env::args_os().skip(1).map(PathBuf::from);
        Self(Mutex::new(paths.filter(|path| is_openable(path)).collect()))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<PathBuf>> {
        self.0.lock().expect("no panics while it is locked")
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn on_opened(app: &tauri::AppHandle, urls: Vec<tauri::Url>) {
    use tauri::{Emitter, Manager};

    let files: Vec<PathBuf> = urls
        .into_iter()
        .filter_map(|url| url.to_file_path().ok())
        .filter(|path| is_openable(path))
        .collect();
    if files.is_empty() {
        return;
    }
    app.state::<PendingOpens>().lock().extend(files);
    // It fails when there is no window, which asks for the files when it is created.
    let _ = app.emit("open-files-ready", ());
}

#[tauri::command]
pub fn take_pending_opens(pending: State<PendingOpens>) -> Vec<OpenedFile> {
    read_all(std::mem::take(&mut *pending.lock()))
}

#[tauri::command]
pub fn read_open_files(paths: Vec<PathBuf>) -> Vec<OpenedFile> {
    read_all(paths)
}

/// The files that are not drawings or libraries, or cannot be read, are left out.
fn read_all(paths: Vec<PathBuf>) -> Vec<OpenedFile> {
    paths
        .iter()
        .filter(|path| is_openable(path))
        .filter_map(|path| {
            Some(OpenedFile {
                name: path.file_name()?.to_string_lossy().into_owned(),
                data: STANDARD.encode(std::fs::read(path).ok()?),
            })
        })
        .collect()
}

fn is_openable(path: &Path) -> bool {
    let known = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("fcd") || ext.eq_ignore_ascii_case("fcl"));
    known && path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_drawings_and_libraries_are_read() {
        let dir = std::env::temp_dir().join(format!("fidorust-open-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("folder.fcd")).unwrap();
        for name in ["a.fcd", "B.FCL", "notes.txt", "fcd"] {
            std::fs::write(dir.join(name), name).unwrap();
        }
        let names = [
            "a.fcd",
            "B.FCL",
            "notes.txt",
            "fcd",
            "folder.fcd",
            "gone.fcd",
        ];
        let files = read_all(names.iter().map(|name| dir.join(name)).collect());
        std::fs::remove_dir_all(&dir).unwrap();

        let read: Vec<_> = files
            .iter()
            .map(|file| (file.name.as_str(), STANDARD.decode(&file.data).unwrap()))
            .collect();
        assert_eq!(
            read,
            [("a.fcd", b"a.fcd".to_vec()), ("B.FCL", b"B.FCL".to_vec())]
        );
    }
}
