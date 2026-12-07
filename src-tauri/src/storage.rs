use crate::models::{
    AppSettings, DisplayMode, GameProfile, GlossaryEntry, HistoryItem, RoiZone,
};
use rusqlite::{params, Connection};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Storage {
    conn: Mutex<Connection>,
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn hash_cache_key(source_lang: &str, target_lang: &str, text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    source_lang.hash(&mut hasher);
    target_lang.hash(&mut hasher);
    text.trim().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

impl Storage {
    pub fn open(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create app data dir: {e}"))?;
        }
        let conn = Connection::open(db_path).map_err(|e| format!("SQLite open failed: {e}"))?;
        let storage = Self {
            conn: Mutex::new(conn),
        };
        storage.init_schema()?;
        storage.seed_defaults()?;
        Ok(storage)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                json TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS translation_cache (
                cache_key TEXT PRIMARY KEY,
                source_lang TEXT NOT NULL,
                target_lang TEXT NOT NULL,
                original TEXT NOT NULL,
                translated TEXT NOT NULL,
                hits INTEGER NOT NULL DEFAULT 1,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                profile_name TEXT NOT NULL,
                game_title TEXT NOT NULL,
                original TEXT NOT NULL,
                translated TEXT NOT NULL,
                source_lang TEXT NOT NULL,
                target_lang TEXT NOT NULL,
                engine TEXT NOT NULL,
                from_cache INTEGER NOT NULL,
                created_at INTEGER NOT NULL
            );
            ",
        )
        .map_err(|e| format!("SQLite schema init failed: {e}"))?;
        Ok(())
    }

    fn seed_defaults(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let profile_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM profiles", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;

        if profile_count == 0 {
            let defaults = vec![
                GameProfile {
                    id: "universal-ar".to_string(),
                    name: "Универсальный AR (RPG / Экшн)".to_string(),
                    exe_name: String::new(),
                    display_mode: DisplayMode::Ar,
                    source_lang: "en-US".to_string(),
                    target_lang: "ru".to_string(),
                    poll_interval_ms: 280,
                    debounce_ms: 120,
                    rois: vec![RoiZone {
                        id: "ar-main".to_string(),
                        name: "Основная зона экрана".to_string(),
                        x: 0.14,
                        y: 0.12,
                        width: 0.72,
                        height: 0.72,
                        role: "area".to_string(),
                    }],
                    glossary: vec![GlossaryEntry {
                        id: "g-hp".to_string(),
                        source: "HP".to_string(),
                        target: "HP".to_string(),
                        case_sensitive: true,
                    }],
                },
                GameProfile {
                    id: "visual-novel".to_string(),
                    name: "Визуальные новеллы (VN Dock)".to_string(),
                    exe_name: String::new(),
                    display_mode: DisplayMode::Dock,
                    source_lang: "ja".to_string(),
                    target_lang: "ru".to_string(),
                    poll_interval_ms: 220,
                    debounce_ms: 160,
                    rois: vec![
                        RoiZone {
                            id: "vn-speaker".to_string(),
                            name: "Имя персонажа".to_string(),
                            x: 0.16,
                            y: 0.67,
                            width: 0.22,
                            height: 0.06,
                            role: "speaker".to_string(),
                        },
                        RoiZone {
                            id: "vn-dialogue".to_string(),
                            name: "Окно диалога".to_string(),
                            x: 0.16,
                            y: 0.74,
                            width: 0.68,
                            height: 0.21,
                            role: "dialogue".to_string(),
                        },
                    ],
                    glossary: vec![],
                },
                GameProfile {
                    id: "minecraft-lens".to_string(),
                    name: "Minecraft / Инвентарь и моды (Линза)".to_string(),
                    exe_name: "javaw.exe".to_string(),
                    display_mode: DisplayMode::Lens,
                    source_lang: "en-US".to_string(),
                    target_lang: "ru".to_string(),
                    poll_interval_ms: 350,
                    debounce_ms: 80,
                    rois: vec![RoiZone {
                        id: "mc-area".to_string(),
                        name: "Квесты и описания".to_string(),
                        x: 0.20,
                        y: 0.15,
                        width: 0.60,
                        height: 0.65,
                        role: "area".to_string(),
                    }],
                    glossary: vec![
                        GlossaryEntry {
                            id: "g-creeper".to_string(),
                            source: "Creeper".to_string(),
                            target: "Крипер".to_string(),
                            case_sensitive: false,
                        },
                        GlossaryEntry {
                            id: "g-redstone".to_string(),
                            source: "Redstone".to_string(),
                            target: "Редстоун".to_string(),
                            case_sensitive: false,
                        },
                    ],
                },
                GameProfile {
                    id: "strategy-hud".to_string(),
                    name: "Стратегии / Карточки / Субтитры".to_string(),
                    exe_name: String::new(),
                    display_mode: DisplayMode::Dock,
                    source_lang: "en-US".to_string(),
                    target_lang: "ru".to_string(),
                    poll_interval_ms: 260,
                    debounce_ms: 100,
                    rois: vec![RoiZone {
                        id: "strat-sub".to_string(),
                        name: "Нижние субтитры / описания".to_string(),
                        x: 0.18,
                        y: 0.78,
                        width: 0.64,
                        height: 0.16,
                        role: "dialogue".to_string(),
                    }],
                    glossary: vec![],
                },
            ];

            for (idx, p) in defaults.into_iter().enumerate() {
                let json = serde_json::to_string(&p).map_err(|e| e.to_string())?;
                conn.execute(
                    "INSERT INTO profiles (id, json, sort_order) VALUES (?1, ?2, ?3)",
                    params![p.id, json, idx as i64],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        let settings_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .map_err(|e| e.to_string())?;

        if settings_count == 0 {
            let default_settings = AppSettings::default();
            let json = serde_json::to_string(&default_settings).map_err(|e| e.to_string())?;
            conn.execute(
                "INSERT INTO settings (id, json) VALUES (1, ?1)",
                params![json],
            )
            .map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let json_opt: Option<String> = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.query_row("SELECT json FROM settings WHERE id = 1", [], |row| row.get(0))
                .ok()
        };

        if let Some(json) = json_opt {
            if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&json) {
                if parsed.update_channel_url.contains("veyra-app/veyra") {
                    parsed.update_channel_url =
                        "https://api.github.com/repos/vampire96426-hash/veyra-/releases/latest"
                            .to_string();
                    let _ = self.save_settings(&parsed);
                }
                return Ok(parsed);
            }
        }

        // Self-heal missing or incompatible settings JSON from older versions
        let fallback = AppSettings::default();
        let _ = self.save_settings(&fallback);
        Ok(fallback)
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
            params![json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_profiles(&self) -> Result<Vec<GameProfile>, String> {
        let mut profiles = self.query_profiles_inner()?;
        if profiles.is_empty() {
            let _ = self.seed_defaults();
            profiles = self.query_profiles_inner()?;
        }
        Ok(profiles)
    }

    fn query_profiles_inner(&self) -> Result<Vec<GameProfile>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT json FROM profiles ORDER BY sort_order ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut profiles = Vec::new();
        for row in rows {
            let json = row.map_err(|e| e.to_string())?;
            if let Ok(profile) = serde_json::from_str::<GameProfile>(&json) {
                profiles.push(profile);
            }
        }
        Ok(profiles)
    }

    pub fn get_profile(&self, id: &str) -> Result<Option<GameProfile>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT json FROM profiles WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query_map(params![id], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        if let Some(row) = rows.next() {
            let json = row.map_err(|e| e.to_string())?;
            let profile = serde_json::from_str(&json).map_err(|e| e.to_string())?;
            Ok(Some(profile))
        } else {
            Ok(None)
        }
    }

    pub fn upsert_profile(&self, profile: &GameProfile) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let json = serde_json::to_string(profile).map_err(|e| e.to_string())?;
        let existing_order: Option<i64> = conn
            .query_row(
                "SELECT sort_order FROM profiles WHERE id = ?1",
                params![profile.id],
                |row| row.get(0),
            )
            .ok();
        let order = existing_order.unwrap_or_else(|| {
            conn.query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM profiles",
                [],
                |r| r.get(0),
            )
            .unwrap_or(10)
        });
        conn.execute(
            "INSERT OR REPLACE INTO profiles (id, json, sort_order) VALUES (?1, ?2, ?3)",
            params![profile.id, json, order],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_profile(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM profiles WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_cached_translation(
        &self,
        source_lang: &str,
        target_lang: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        let key = hash_cache_key(source_lang, target_lang, text);
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let found: Option<String> = conn
            .query_row(
                "SELECT translated FROM translation_cache WHERE cache_key = ?1",
                params![key],
                |row| row.get(0),
            )
            .ok();
        if found.is_some() {
            let _ = conn.execute(
                "UPDATE translation_cache SET hits = hits + 1, updated_at = ?2 WHERE cache_key = ?1",
                params![key, now_millis() as i64],
            );
        }
        Ok(found)
    }

    pub fn save_cached_translation(
        &self,
        source_lang: &str,
        target_lang: &str,
        original: &str,
        translated: &str,
    ) -> Result<(), String> {
        let key = hash_cache_key(source_lang, target_lang, original);
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO translation_cache
             (cache_key, source_lang, target_lang, original, translated, hits, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, COALESCE((SELECT hits FROM translation_cache WHERE cache_key = ?1), 1), ?6)",
            params![
                key,
                source_lang,
                target_lang,
                original.trim(),
                translated,
                now_millis() as i64
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_history(
        &self,
        profile_name: &str,
        game_title: &str,
        original: &str,
        translated: &str,
        source_lang: &str,
        target_lang: &str,
        engine: &str,
        from_cache: bool,
    ) -> Result<HistoryItem, String> {
        let created_at = now_millis();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO history
             (profile_name, game_title, original, translated, source_lang, target_lang, engine, from_cache, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                profile_name,
                game_title,
                original,
                translated,
                source_lang,
                target_lang,
                engine,
                if from_cache { 1 } else { 0 },
                created_at as i64
            ],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(HistoryItem {
            id,
            profile_name: profile_name.to_string(),
            game_title: game_title.to_string(),
            original: original.to_string(),
            translated: translated.to_string(),
            source_lang: source_lang.to_string(),
            target_lang: target_lang.to_string(),
            engine: engine.to_string(),
            from_cache,
            created_at,
        })
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, profile_name, game_title, original, translated, source_lang, target_lang, engine, from_cache, created_at
                 FROM history ORDER BY id DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit as i64], |row| {
                Ok(HistoryItem {
                    id: row.get(0)?,
                    profile_name: row.get(1)?,
                    game_title: row.get(2)?,
                    original: row.get(3)?,
                    translated: row.get(4)?,
                    source_lang: row.get(5)?,
                    target_lang: row.get(6)?,
                    engine: row.get(7)?,
                    from_cache: row.get::<_, i64>(8)? != 0,
                    created_at: row.get::<_, i64>(9)? as u64,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(|e| e.to_string())?);
        }
        Ok(items)
    }

    pub fn clear_history(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM history", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn cache_count(&self) -> Result<u64, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM translation_cache", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        Ok(count as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_profiles_and_caches_translations() {
        let tmp = std::env::temp_dir().join(format!("veyra_test_{}.db", now_millis()));
        let storage = Storage::open(tmp.clone()).expect("open sqlite");
        let profiles = storage.list_profiles().expect("list profiles");
        assert!(profiles.len() >= 4);

        storage
            .save_cached_translation("en-US", "ru", "Press E", "Нажмите E")
            .expect("save cache");
        let hit = storage
            .get_cached_translation("en-US", "ru", "Press E")
            .expect("get cache");
        assert_eq!(hit.as_deref(), Some("Нажмите E"));
        let _ = std::fs::remove_file(tmp);
    }
}
