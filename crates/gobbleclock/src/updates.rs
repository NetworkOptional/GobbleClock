//! Update awareness: informs the user when a newer Gobble Clock release exists and nothing more.
//! It never downloads and never installs. The download, checksum verification and install
//! stay manual and deliberate because an update mechanism that fetches code is an attack
//! surface, as supply chain incidents in other projects have shown.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const RELEASES_API: &str = "https://api.github.com/repos/NetworkOptional/GobbleClock/releases?per_page=20";

/// Off, daily or weekly. Manual checks always work regardless.
pub const INTERVALS: [u32; 3] = [0, 1440, 10080];

#[derive(Clone, Serialize, Deserialize)]
pub struct UpdateState {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub checked_at: i64,
    pub newer: bool,
    pub error: Option<String>,
}

/// Everything about update checks persisted in update.json beside the other data files.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct UpdateFile {
    #[serde(default)]
    pub consent: Option<bool>,
    #[serde(default)]
    pub interval_minutes: u32,
    #[serde(default)]
    pub checked_at: i64,
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

pub fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn path(dir: &Path) -> PathBuf {
    dir.join("update.json")
}

pub fn load(dir: &Path) -> UpdateFile {
    std::fs::read_to_string(path(dir))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save(dir: &Path, f: &UpdateFile) -> Result<(), String> {
    crate::store::write(&path(dir), f)
}

pub fn state_from(f: &UpdateFile) -> UpdateState {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let newer = match (&f.latest, parse_tag(&current)) {
        (Some(latest), Some(cur)) => parse_tag(latest).map(|v| v > cur).unwrap_or(false),
        _ => false,
    };
    UpdateState {
        current,
        latest: f.latest.clone(),
        url: f.url.clone(),
        checked_at: f.checked_at,
        newer,
        error: f.error.clone().filter(|e| !e.is_empty()),
    }
}

fn parse_tag(tag: &str) -> Option<semver::Version> {
    semver::Version::parse(tag.trim_start_matches('v')).ok()
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
}

/// Queries the GitHub release listing and returns the newest published version, its page
/// and whether it is newer than the running build. The only information leaving the machine
/// is the HTTPS request itself: no identifiers, no counters, nothing about the user.
pub fn check_now() -> Result<(String, String, bool), String> {
    let resp = ureq::get(RELEASES_API)
        .set("User-Agent", concat!("gobbleclock/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| format!("the update check could not reach GitHub: {e}"))?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let releases: Vec<Release> = serde_json::from_str(&body)
        .map_err(|_| "GitHub returned an unexpected answer".to_string())?;
    let mut best: Option<(semver::Version, String)> = None;
    for r in releases.into_iter().filter(|r| !r.draft) {
        if let Some(v) = parse_tag(&r.tag_name) {
            if best.as_ref().map(|(bv, _)| v > *bv).unwrap_or(true) {
                best = Some((v, r.html_url));
            }
        }
    }
    let Some((v, url)) = best else {
        return Err("no published releases found".into());
    };
    let current = parse_tag(env!("CARGO_PKG_VERSION"))
        .ok_or_else(|| "the running version string is invalid".to_string())?;
    Ok((v.to_string(), url, v > current))
}

/// Records one check result into update.json, reloading first so a manual check
/// and the timer never clobber each other's consent or interval.
pub fn record(dir: &Path, result: Result<(String, String, bool), String>) {
    let mut f = load(dir);
    f.checked_at = now_ts();
    match result {
        Ok((latest, url, _)) => {
            f.latest = Some(latest);
            f.url = Some(url);
            f.error = None;
        }
        Err(e) => {
            f.error = Some(e);
        }
    }
    let _ = save(dir, &f);
}

/// The automatic check timer. Runs only when the user gave network approval and picked
/// an interval; off means off and no traffic ever happens without both.
pub fn start_timer(dir: PathBuf) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            let f = load(&dir);
            if f.consent != Some(true) || f.interval_minutes == 0 {
                continue;
            }
            let due = f.checked_at + (f.interval_minutes as i64) * 60 <= now_ts();
            if !due {
                continue;
            }
            let d = dir.clone();
            let result = tauri::async_runtime::spawn_blocking(check_now).await;
            match result {
                Ok(r) => record(&d, r),
                Err(e) => record(&d, Err(e.to_string())),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "hits the real GitHub API; run explicitly to verify the check end to end"]
    fn live_github_check() {
        let (latest, url, _newer) = super::check_now().expect("check should succeed");
        assert!(!latest.is_empty());
        assert!(url.starts_with("https://github.com/NetworkOptional/GobbleClock/releases"));
        println!("latest: {latest} at {url}");
    }

    #[test]
    fn parses_tags() {
        assert!(super::parse_tag("v1.2.1").is_some());
        assert!(super::parse_tag("1.2.1").is_some());
        assert!(super::parse_tag("junk").is_none());
        let a = super::parse_tag("v1.2.1").unwrap();
        let b = super::parse_tag("v1.2.2").unwrap();
        assert!(b > a);
    }
}
