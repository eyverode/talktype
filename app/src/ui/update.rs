//! Looks for a newer release, downloads its installer, checks it and runs it.

use super::{
    hub::Hub,
    i18n::{t, tf},
    pages::about::open,
    post, theme, widgets,
};
use crate::settings::update_checks_effectively_enabled;
use eframe::egui::{Context, RichText, Ui};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;

const LATEST: &str = "https://eyver.top/talktype/version.json";
const DOWNLOAD: &str = "https://eyver.top/talktype/talktype-setup.exe";
const SETUP: &str = "talktype-setup.exe";

#[derive(Clone, Serialize, Deserialize)]
struct Found {
    version: String,
    sha256: String,
}

enum State {
    Idle,
    Checking { asked: bool },
    UpToDate { since: f64 },
    Available(Found),
    Downloading(f32),
    Installing,
}

pub struct Updater {
    state: State,
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim_start_matches('v').splitn(3, '.');
    let mut next = || parts.next()?.parse().ok();
    Some([next()?, next()?, next()?])
}

fn is_newer(tag: &str, current: &str) -> bool {
    match (numbers(tag), numbers(current)) {
        (Some(tag), Some(current)) => tag > current,
        _ => false,
    }
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("talktype")
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}

async fn look() -> Result<Option<Found>, String> {
    let response = client()?.get(LATEST).send().await;
    let response = response.map_err(|e| e.to_string())?;
    let response = response.error_for_status().map_err(|e| e.to_string())?;
    let release: Found = response.json().await.map_err(|e| e.to_string())?;
    offer(release, env!("CARGO_PKG_VERSION"))
}

fn offer(mut release: Found, current: &str) -> Result<Option<Found>, String> {
    if numbers(&release.version).is_none()
        || release.sha256.len() != 64
        || !release.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Invalid update manifest".into());
    }
    release.sha256.make_ascii_lowercase();
    Ok(is_newer(&release.version, current).then_some(release))
}

async fn install(found: Found) -> Result<(), String> {
    let response = client()?.get(DOWNLOAD).send().await;
    let response = response
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?;
    let total = response.content_length().unwrap_or(0).max(1);
    let folder = std::env::temp_dir().join("talktype-update");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(SETUP);
    let mut file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let (mut hash, mut done) = (Sha256::new(), 0u64);
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        hash.update(&chunk);
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        post("update-progress", format!("{}", done as f32 / total as f32));
    }
    drop(file);
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if hash != found.sha256 {
        let _ = std::fs::remove_file(&path);
        return Err("The downloaded update is damaged".into());
    }
    std::process::Command::new(&path)
        .arg("--update")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

impl Updater {
    pub fn new(hub: &Hub) -> Self {
        let mut updater = Self { state: State::Idle };
        if update_checks_effectively_enabled(&hub.settings) {
            updater.check(false);
        }
        updater
    }

    /// `asked`: the user pressed the button, so failures are worth saying.
    fn check(&mut self, asked: bool) {
        self.state = State::Checking { asked };
        tauri::async_runtime::spawn(async {
            let result = look().await;
            post("update-checked", serde_json::json!(result).to_string());
        });
    }

    pub fn follow(&mut self, ctx: &Context, hub: &mut Hub) {
        if hub.event("check-for-updates").is_some()
            && matches!(self.state, State::Idle | State::UpToDate { .. })
        {
            self.check(true);
        }
        if let Some(value) = hub.event("update-checked").cloned() {
            let asked = matches!(self.state, State::Checking { asked: true });
            let result: Result<Option<Found>, String> =
                serde_json::from_value(value).unwrap_or_else(|e| Err(e.to_string()));
            self.state = match result {
                Ok(Some(found)) => State::Available(found),
                Ok(None) => State::UpToDate {
                    since: ctx.input(|i| i.time),
                },
                Err(error) => {
                    log::warn!("Could not look for updates: {error}");
                    if asked {
                        hub.fail(error);
                    }
                    State::Idle
                }
            };
        }
        if let Some(part) = hub.event("update-progress").and_then(|v| v.as_f64()) {
            self.state = State::Downloading(part as f32);
        }
        if let Some(value) = hub.event("update-ready").cloned() {
            match value.as_str() {
                Some(error) => {
                    hub.fail(error.to_owned());
                    self.state = State::Idle;
                }
                None => {
                    self.state = State::Installing;
                    // The installer waits for this process to leave.
                    hub.app.exit(0);
                }
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui, hub: &mut Hub) {
        let p = theme::of(ui);
        let quiet = |ui: &mut Ui, text: &str| {
            ui.label(RichText::new(text).font(theme::font(12.0)).color(p.muted));
        };
        if !update_checks_effectively_enabled(&hub.settings) {
            return quiet(ui, t("footer.updateCheckingDisabled"));
        }
        let now = ui.input(|i| i.time);
        match &self.state {
            State::Checking { .. } => quiet(ui, t("footer.checkingUpdates")),
            State::UpToDate { since } if now - since < 5.0 => {
                ui.ctx().request_repaint_after_secs(1.0);
                quiet(ui, t("footer.upToDate"))
            }
            State::Idle | State::UpToDate { .. } => {
                if widgets::link(ui, t("footer.checkForUpdates")).clicked() {
                    self.check(true);
                }
            }
            State::Available(found) => {
                let text = format!("{} · v{}", t("footer.updateAvailableShort"), found.version);
                if widgets::link(ui, &text).clicked() {
                    if crate::portable::is_portable() {
                        // The installer would leave a second copy.
                        open(hub, "https://eyver.top/talktype/");
                        return;
                    }
                    let found = found.clone();
                    self.state = State::Downloading(0.0);
                    tauri::async_runtime::spawn(async {
                        let payload = match install(found).await {
                            Ok(()) => "null".to_owned(),
                            Err(error) => serde_json::json!(error).to_string(),
                        };
                        post("update-ready", payload);
                    });
                }
            }
            State::Downloading(part) => {
                let percent = format!("{:.0}", part * 100.0);
                quiet(ui, &tf("footer.downloading", &[("progress", &percent)]));
                widgets::progress(ui, 80.0, Some(*part));
            }
            State::Installing => quiet(ui, t("footer.installing")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_requires_a_version_and_checksum() {
        let release = Found { version: "1.2.2".into(), sha256: "AB".repeat(32) };
        assert_eq!(offer(release.clone(), "1.2.1").unwrap().unwrap().sha256, "ab".repeat(32));
        assert!(offer(release.clone(), "1.2.2").unwrap().is_none());
        assert!(offer(Found { sha256: "zz".repeat(32), ..release.clone() }, "1.2.1").is_err());
        assert!(offer(Found { version: "bad".into(), ..release }, "1.2.1").is_err());
    }

    #[test]
    fn only_newer_versions_are_offered() {
        assert!(is_newer("v1.10.0", "1.9.9"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("v0.9.0", "1.0.0"));
        assert!(!is_newer("nightly", "1.0.0"));
    }

    #[test]
    fn results_survive_the_trip_to_the_window() {
        let none: Result<Option<Found>, String> = Ok(None);
        let text = serde_json::json!(none).to_string();
        let back: Result<Option<Found>, String> = serde_json::from_str(&text).unwrap();
        assert!(matches!(back, Ok(None)));
    }
}
