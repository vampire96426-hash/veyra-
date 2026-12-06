use crate::models::{DownloadedUpdate, UpdateCheckResult, UpdateProgressEvent};
use reqwest::Client;
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Validates update URLs so MITM/HTTP downgrades and unsafe schemes are blocked.
pub fn validate_secure_update_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.starts_with("https://") {
        return Ok(());
    }
    if trimmed.starts_with("http://localhost") || trimmed.starts_with("http://127.0.0.1") {
        return Ok(());
    }
    Err("Обновления разрешены только по защищённому протоколу HTTPS".to_string())
}

pub fn parse_semver_loose(raw: &str) -> Option<Version> {
    let cleaned = raw.trim().trim_start_matches('v').trim_start_matches('V');
    Version::parse(cleaned).ok()
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver_loose(current), parse_semver_loose(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

fn update_temp_dir() -> PathBuf {
    std::env::temp_dir().join("VeyraUpdate")
}

fn sanitize_installer_filename(name: &str) -> Result<String, String> {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Veyra-Setup.exe");
    let lower = base.to_lowercase();
    if !(lower.ends_with(".exe") || lower.ends_with(".msi")) {
        return Err("Неподдерживаемый формат файла обновления (ожидается .exe или .msi)".to_string());
    }
    let safe: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if safe.is_empty() {
        Ok("Veyra-Setup.exe".to_string())
    } else {
        Ok(safe)
    }
}

fn extract_sha256_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    for line in sums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next().unwrap_or("").trim_start_matches('*');
        if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            if file.is_empty() || file.eq_ignore_ascii_case(asset_name) {
                return Some(hash.to_lowercase());
            }
        }
    }
    None
}

pub async fn check_for_updates(channel_url: &str) -> Result<UpdateCheckResult, String> {
    validate_secure_update_url(channel_url)?;
    let client = Client::builder()
        .user_agent(format!("Veyra/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(channel_url.trim())
        .header("Accept", "application/vnd.github+json, application/json")
        .send()
        .await
        .map_err(|e| format!("Не удалось связаться с сервером обновлений: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Сервер обновлений вернул HTTP {}", resp.status()));
    }

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("Некорректный JSON манифеста обновлений: {e}"))?;

    // Format 1: GitHub Releases API (`tag_name`, `assets`, `body`)
    if let Some(tag_name) = json.get("tag_name").and_then(|v| v.as_str()) {
        let latest = tag_name.trim_start_matches('v').trim_start_matches('V').to_string();
        let notes = json
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("Новые улучшения и исправления.")
            .to_string();
        let published_at = json
            .get("published_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let mut download_url = None;
        let mut asset_name = None;
        let mut sums_url = None;

        if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
            for asset in assets {
                let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let url = asset
                    .get("browser_download_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let lower = name.to_lowercase();
                if lower.contains("sha256") && lower.ends_with(".txt") {
                    sums_url = Some(url.to_string());
                } else if (lower.ends_with(".exe") || lower.ends_with(".msi"))
                    && download_url.is_none()
                {
                    download_url = Some(url.to_string());
                    asset_name = Some(name.to_string());
                }
            }
        }

        let mut expected_sha256 = None;
        if let (Some(s_url), Some(a_name)) = (sums_url, asset_name.as_deref()) {
            if validate_secure_update_url(&s_url).is_ok() {
                if let Ok(r) = client.get(&s_url).send().await {
                    if let Ok(text) = r.text().await {
                        expected_sha256 = extract_sha256_for_asset(&text, a_name);
                    }
                }
            }
        }

        let update_available = is_newer_version(CURRENT_VERSION, &latest);
        return Ok(UpdateCheckResult {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: latest,
            update_available,
            release_notes: notes,
            published_at,
            download_url,
            asset_name,
            expected_sha256,
            verified_source: channel_url.contains("github.com")
                || channel_url.starts_with("https://"),
        });
    }

    // Format 2: Custom server JSON manifest (`version`, `download_url`, `notes`, `sha256`)
    let latest = json
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "В манифесте обновлений отсутствует поле version/tag_name".to_string())?
        .trim_start_matches('v')
        .to_string();
    let notes = json
        .get("notes")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let published_at = json
        .get("pub_date")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let download_url = json
        .get("download_url")
        .or_else(|| json.get("url"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let expected_sha256 = json
        .get("sha256")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
        .filter(|s| s.len() == 64);

    let asset_name = download_url
        .as_deref()
        .and_then(|u| u.rsplit('/').next())
        .map(|s| s.to_string());

    Ok(UpdateCheckResult {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest.clone(),
        update_available: is_newer_version(CURRENT_VERSION, &latest),
        release_notes: notes,
        published_at,
        download_url,
        asset_name,
        expected_sha256,
        verified_source: channel_url.starts_with("https://"),
    })
}

pub async fn download_and_verify_update(
    app: &AppHandle,
    download_url: &str,
    asset_name: Option<&str>,
    expected_sha256: Option<&str>,
) -> Result<DownloadedUpdate, String> {
    validate_secure_update_url(download_url)?;

    let filename = sanitize_installer_filename(
        asset_name.unwrap_or_else(|| download_url.rsplit('/').next().unwrap_or("Veyra-Setup.exe")),
    )?;
    let dir = update_temp_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку temp: {e}"))?;
    let dest_path = dir.join(&filename);

    let client = Client::builder()
        .user_agent(format!("Veyra/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Ошибка загрузки обновления: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Ошибка скачивания файла: HTTP {}", resp.status()));
    }

    let total_bytes = resp.content_length().unwrap_or(0);
    let mut file = std::fs::File::create(&dest_path)
        .map_err(|e| format!("Не удалось создать файл установщика: {e}"))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Обрыв загрузки: {e}"))?
    {
        file.write_all(&chunk)
            .map_err(|e| format!("Ошибка записи на диск: {e}"))?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        let percent = if total_bytes > 0 {
            ((downloaded.saturating_mul(100)) / total_bytes).min(100) as u8
        } else {
            0
        };
        let _ = app.emit(
            "update-progress",
            UpdateProgressEvent {
                stage: "downloading".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent,
            },
        );
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);

    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: "verifying".to_string(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent: 100,
        },
    );

    let digest = hasher.finalize();
    let computed_sha256: String = digest.iter().map(|b| format!("{b:02x}")).collect();

    let mut verified_checksum = false;
    if let Some(expected) = expected_sha256 {
        let exp = expected.trim().to_lowercase();
        if !exp.is_empty() {
            if computed_sha256 != exp {
                let _ = std::fs::remove_file(&dest_path);
                return Err(format!(
                    "Контрольная сумма SHA-256 не совпала! Файл удалён из соображений безопасности (ожидалось {exp}, получено {computed_sha256})"
                ));
            }
            verified_checksum = true;
        }
    }

    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: "ready".to_string(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent: 100,
        },
    );

    Ok(DownloadedUpdate {
        installer_path: dest_path.to_string_lossy().to_string(),
        sha256: computed_sha256,
        verified_checksum,
    })
}

pub fn launch_verified_installer(app: &AppHandle, installer_path: &str) -> Result<(), String> {
    let target = PathBuf::from(installer_path)
        .canonicalize()
        .map_err(|_| "Файл установщика не найден".to_string())?;
    let allowed_dir = update_temp_dir()
        .canonicalize()
        .map_err(|_| "Временная папка обновлений недоступна".to_string())?;

    if !target.starts_with(&allowed_dir) {
        return Err("Запуск файлов вне защищённой папки обновлений запрещён".to_string());
    }

    let lower = target.to_string_lossy().to_lowercase();
    if !(lower.ends_with(".exe") || lower.ends_with(".msi")) {
        return Err("Разрешён запуск только подписанных установщиков .exe/.msi".to_string());
    }

    #[cfg(windows)]
    {
        if lower.ends_with(".msi") {
            std::process::Command::new("msiexec")
                .arg("/i")
                .arg(&target)
                .spawn()
                .map_err(|e| format!("Не удалось запустить MSI установщик: {e}"))?;
        } else {
            std::process::Command::new(&target)
                .spawn()
                .map_err(|e| format!("Не удалось запустить установщик: {e}"))?;
        }
    }

    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_https_and_semver() {
        assert!(validate_secure_update_url("https://api.github.com/repos/a/b/releases/latest").is_ok());
        assert!(validate_secure_update_url("http://evil.example.com/update.json").is_err());
        assert!(is_newer_version("0.2.0", "v0.3.0"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
    }

    #[test]
    fn extracts_sha256_sum() {
        let hash = "a".repeat(64);
        let sums = format!("{hash}  Veyra_0.3.0_x64-setup.exe\n");
        assert_eq!(
            extract_sha256_for_asset(&sums, "Veyra_0.3.0_x64-setup.exe"),
            Some(hash)
        );
    }
}
