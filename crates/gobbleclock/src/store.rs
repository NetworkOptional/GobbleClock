use std::path::{Path, PathBuf};

use gc_core::{seed_history, HistoryEntry, PlanInput, Settings};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// A cook in progress. Reminders resume from this after a restart.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveCook {
    pub input: PlanInput,
    pub settings: Settings,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Data {
    pub settings: Settings,
    pub history: Vec<HistoryEntry>,
    pub active: Option<ActiveCook>,
}

const SETTINGS: &str = "settings.json";
const HISTORY: &str = "history.json";
const ACTIVE: &str = "active.json";
const DATA_FILES: [&str; 3] = [SETTINGS, HISTORY, ACTIVE];

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("gobbleclock: ignoring {}: {e}", path.display());
            None
        }
    }
}

/// Writes through a temporary file so a crash never leaves half a file.
pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("Could not save {}: {e}", path.display()))
}

impl Data {
    pub fn load(dir: &Path) -> Data {
        let history = match read::<Vec<HistoryEntry>>(&dir.join(HISTORY)) {
            Some(h) => h,
            None => {
                let seeded = seed_history();
                let _ = write(&dir.join(HISTORY), &seeded);
                seeded
            }
        };
        Data {
            settings: read(&dir.join(SETTINGS)).unwrap_or_default(),
            history,
            active: read(&dir.join(ACTIVE)),
        }
    }
}

pub fn settings_path(dir: &Path) -> PathBuf {
    dir.join(SETTINGS)
}

pub fn history_path(dir: &Path) -> PathBuf {
    dir.join(HISTORY)
}

pub fn active_path(dir: &Path) -> PathBuf {
    dir.join(ACTIVE)
}

pub fn has_data(dir: &Path) -> bool {
    DATA_FILES.iter().any(|f| dir.join(f).is_file())
}

/// Copies settings, history and a cook in progress from the data folder of an older app
/// ID. It runs only while `dir` has none of them, so it happens once. The old folder is
/// left as it is, as a backup. Returns whether anything was copied.
pub fn copy_old_data(old: &Path, dir: &Path) -> Result<bool, String> {
    if has_data(dir) {
        return Ok(false);
    }
    let found: Vec<&str> = DATA_FILES
        .into_iter()
        .filter(|f| old.join(f).is_file())
        .collect();
    if found.is_empty() {
        return Ok(false);
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    for f in &found {
        let from = old.join(f);
        std::fs::copy(&from, dir.join(f).with_extension("json.tmp"))
            .map_err(|e| format!("Could not copy {}: {e}", from.display()))?;
    }
    for f in &found {
        let path = dir.join(f);
        std::fs::rename(path.with_extension("json.tmp"), &path)
            .map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    }
    Ok(true)
}

/// Picks the new data folder, copying the newest old folder that has data. If copying
/// fails, the old folder is returned instead so no data goes missing.
pub fn choose_data_dir(new_dir: &Path, old_dirs: &[PathBuf]) -> (PathBuf, Option<String>) {
    if has_data(new_dir) {
        return (new_dir.to_path_buf(), None);
    }
    for old_dir in old_dirs {
        if !has_data(old_dir) {
            continue;
        }
        return match copy_old_data(old_dir, new_dir) {
            Ok(_) => (new_dir.to_path_buf(), None),
            Err(e) => (old_dir.clone(), Some(e)),
        };
    }
    (new_dir.to_path_buf(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("gobbleclock-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write_settings(dir: &Path, sound: bool) {
        std::fs::create_dir_all(dir).unwrap();
        write(
            &dir.join(SETTINGS),
            &Settings {
                sound,
                ..Settings::default()
            },
        )
        .unwrap();
    }

    #[test]
    fn copies_old_data_once_and_keeps_the_old_folder() {
        let root = temp("copy");
        let old = root.join("dev.quietwire.gobbleclock");
        let dir = root.join("com.networkoptional.gobbleclock");
        std::fs::create_dir_all(&old).unwrap();
        write(
            &old.join(SETTINGS),
            &Settings {
                sound: false,
                ..Settings::default()
            },
        )
        .unwrap();
        write(&old.join(HISTORY), &Vec::<HistoryEntry>::new()).unwrap();
        // The window can create the new folder for its cache before setup runs.
        std::fs::create_dir_all(dir.join("storage")).unwrap();

        assert_eq!(copy_old_data(&old, &dir), Ok(true));
        let data = Data::load(&dir);
        assert!(!data.settings.sound);
        assert!(data.history.is_empty());
        assert!(data.active.is_none());
        assert!(old.join(SETTINGS).is_file() && old.join(HISTORY).is_file());
        assert!(!dir.join("settings.json.tmp").exists());

        write(&dir.join(SETTINGS), &Settings::default()).unwrap();
        assert_eq!(copy_old_data(&old, &dir), Ok(false));
        assert!(Data::load(&dir).settings.sound);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn copies_nothing_on_a_new_install() {
        let root = temp("new");
        let dir = root.join("com.networkoptional.gobbleclock");
        assert_eq!(
            copy_old_data(&root.join("dev.quietwire.gobbleclock"), &dir),
            Ok(false)
        );
        assert!(!dir.exists());
    }

    #[test]
    fn chooses_the_newest_old_folder_with_data() {
        let root = temp("choose-newest");
        let new_dir = root.join("com.networkoptional.gobbleclock");
        let captain = root.join("com.thecaptaindumbass.gobbleclock");
        let original = root.join("dev.quietwire.gobbleclock");
        write_settings(&captain, false);
        write_settings(&original, true);

        let (dir, error) = choose_data_dir(&new_dir, &[captain.clone(), original]);
        assert_eq!(dir, new_dir);
        assert_eq!(error, None);
        assert!(!Data::load(&dir).settings.sound);
        assert!(captain.join(SETTINGS).is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn falls_back_to_the_original_folder() {
        let root = temp("choose-original");
        let new_dir = root.join("com.networkoptional.gobbleclock");
        let captain = root.join("com.thecaptaindumbass.gobbleclock");
        let original = root.join("dev.quietwire.gobbleclock");
        write_settings(&original, false);

        let (dir, error) = choose_data_dir(&new_dir, &[captain, original]);
        assert_eq!(dir, new_dir);
        assert_eq!(error, None);
        assert!(!Data::load(&dir).settings.sound);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn keeps_existing_new_data() {
        let root = temp("keep-new");
        let new_dir = root.join("com.networkoptional.gobbleclock");
        let previous = root.join("com.thecaptaindumbass.gobbleclock");
        write_settings(&new_dir, true);
        write_settings(&previous, false);

        let (dir, error) = choose_data_dir(&new_dir, &[previous]);
        assert_eq!(dir, new_dir);
        assert_eq!(error, None);
        assert!(Data::load(&dir).settings.sound);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
