use std::path::{Path, PathBuf};

use sshterm_core::config::{AppearanceSettings, WindowBackdrop};
use sshterm_core::paths;

const MAX_BACKGROUND_BYTES: u64 = 20 * 1024 * 1024;

pub fn background_image_path(value: &str) -> Result<Option<PathBuf>, &'static str> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }

    let input = PathBuf::from(value);
    let path = if input.is_absolute() {
        input
    } else {
        paths::resolve_config_path(&input)
    };
    validate_background_file(&path)?;
    Ok(Some(path))
}

fn validate_background_file(path: &Path) -> Result<(), &'static str> {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp") => {}
        _ => return Err("background_format"),
    }
    let metadata = std::fs::metadata(path).map_err(|_| "background_missing")?;
    if !metadata.is_file() {
        return Err("background_missing");
    }
    if metadata.len() > MAX_BACKGROUND_BYTES {
        return Err("background_too_large");
    }
    Ok(())
}

pub fn has_backdrop(settings: &AppearanceSettings, active_backdrop: WindowBackdrop) -> bool {
    active_backdrop != WindowBackdrop::Off
        || background_image_path(&settings.background_image)
            .ok()
            .flatten()
            .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "sshterm-appearance-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn image_path_accepts_supported_extensions_and_rejects_missing_files() {
        let dir = test_dir("supported");
        let image = dir.join("background.webp");
        fs::write(&image, b"image bytes").unwrap();
        assert_eq!(
            background_image_path(image.to_str().unwrap()).unwrap(),
            Some(image)
        );
        assert_eq!(
            background_image_path(dir.join("missing.png").to_str().unwrap()),
            Err("background_missing")
        );
        assert_eq!(
            background_image_path(dir.join("unsupported.svg").to_str().unwrap()),
            Err("background_format")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn image_path_enforces_the_size_limit() {
        let dir = test_dir("large");
        let image = dir.join("large.png");
        let file = fs::File::create(&image).unwrap();
        file.set_len(MAX_BACKGROUND_BYTES + 1).unwrap();
        assert_eq!(
            background_image_path(image.to_str().unwrap()),
            Err("background_too_large")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn active_window_backdrop_counts_as_a_backdrop_without_an_image() {
        assert!(has_backdrop(
            &AppearanceSettings::default(),
            WindowBackdrop::Transparent
        ));
        assert!(!has_backdrop(
            &AppearanceSettings::default(),
            WindowBackdrop::Off
        ));
    }
}
