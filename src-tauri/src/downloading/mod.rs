use serde::{Deserialize, Serialize};

pub mod connection_monitor;
pub mod download;
pub mod misc;
pub mod preload;
pub mod queue;
pub mod repair;
pub mod update;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DownloadGamePayload {
    pub install: String,
    pub biz: String,
    pub lang: String,
    pub region: String,
    pub is_latest: Option<String>,
}

#[cfg(target_os = "linux")]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RunnerDownloadPayload {
    pub runner_version: String,
    pub runner_url: String,
    pub runner_path: String,
    pub runner_hash: String,
}

#[cfg(target_os = "linux")]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SteamrtDownloadPayload {
    pub steamrt_path: String,
    pub version: String,
    pub is_update: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct XXMIDownloadPayload {
    pub xxmi_path: String,
    pub install_id: Option<String>,
    pub is_update: bool,
}

#[derive(Debug, Clone)]
pub struct ExtrasDownloadPayload {
    pub path: String,
    pub package_id: String,
    pub package_type: String,
    pub update_mode: bool,
}

#[derive(Debug, Clone)]
pub enum QueueJobPayload {
    Game(DownloadGamePayload),
    #[cfg(target_os = "linux")]
    Runner(RunnerDownloadPayload),
    #[cfg(target_os = "linux")]
    Steamrt(SteamrtDownloadPayload),
    #[cfg(target_os = "linux")]
    Steamrt4(SteamrtDownloadPayload),
    XXMI(XXMIDownloadPayload),
    Extras(ExtrasDownloadPayload),
}

impl QueueJobPayload {
    pub fn get_id(&self) -> String {
        match self {
            QueueJobPayload::Game(p) => p.install.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Runner(p) => p.runner_version.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt(_) => "steamrt".to_string(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt4(_) => "steamrt4".to_string(),
            QueueJobPayload::XXMI(_) => "xxmi".to_string(),
            QueueJobPayload::Extras(p) => p.package_type.clone(),
        }
    }

    pub fn get_name(&self) -> String {
        match self {
            QueueJobPayload::Game(p) => p.install.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Runner(p) => p.runner_version.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt(_) => "SteamLinuxRuntime 3".to_string(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt4(_) => "SteamLinuxRuntime 4".to_string(),
            QueueJobPayload::XXMI(_) => "XXMI Modding Tool".to_string(),
            QueueJobPayload::Extras(p) => match p.package_type.as_str() {
                "keqing_unlock" => "FPS Unlocker".to_string(),
                "xxmi" => "XXMI".to_string(),
                "gimi" => "XXMI - GIMI".to_string(),
                "srmi" => "XXMI - SRMI".to_string(),
                "zzmi" => "XXMI - ZZMI".to_string(),
                "himi" => "XXMI - HIMI".to_string(),
                "wwmi" => "XXMI - WWMI".to_string(),
                "ssmi" => "XXMI - SSMI".to_string(),
                "efmi" => "XXMI - EFMI".to_string(),
                _ => p.package_type.clone(),
            },
        }
    }
}

pub fn collect_version_urls(v: &crate::utils::models::GameVersion) -> Vec<String> {
    let mut urls = Vec::new();
    urls.extend(v.game.full.iter().map(|e| e.file_url.clone()));
    urls.extend(v.game.diff.iter().map(|e| e.file_url.clone()));
    urls.extend(v.audio.full.iter().map(|e| e.file_url.clone()));
    urls.extend(v.audio.diff.iter().map(|e| e.file_url.clone()));
    for url in [
        &v.metadata.res_list_url,
        &v.metadata.diff_list_url.game,
        &v.metadata.diff_list_url.en_us,
        &v.metadata.diff_list_url.zh_cn,
        &v.metadata.diff_list_url.ja_jp,
        &v.metadata.diff_list_url.ko_kr,
    ] {
        if !url.is_empty() {
            urls.push(url.clone());
        }
    }
    urls
}

pub fn collect_preload_urls(p: &crate::utils::models::GamePreload) -> Vec<String> {
    let mut urls = Vec::new();
    if let Some(ref md) = p.metadata {
        for url in [
            &md.res_list_url,
            &md.diff_list_url.game,
            &md.diff_list_url.en_us,
            &md.diff_list_url.zh_cn,
            &md.diff_list_url.ja_jp,
            &md.diff_list_url.ko_kr,
        ] {
            if !url.is_empty() {
                urls.push(url.clone());
            }
        }
    }
    if let Some(ref game) = p.game {
        urls.extend(game.full.iter().map(|e| e.file_url.clone()));
        urls.extend(game.diff.iter().map(|e| e.file_url.clone()));
    }
    if let Some(ref audio) = p.audio {
        urls.extend(audio.full.iter().map(|e| e.file_url.clone()));
        urls.extend(audio.diff.iter().map(|e| e.file_url.clone()));
    }
    urls
}
