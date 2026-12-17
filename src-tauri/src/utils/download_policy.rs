use std::fmt::Display;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::utils::mirror_prompt::{DownloadAttempt, DownloadUrlPlan};

/// fischl 的 AsyncDownloader 客户端自带 30 次指数退避重试；镜像卡住时可能数小时不返回。
/// 这里给连接/无进度等待设置上限，超时后由上层自动回退直连。
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const INACTIVITY_TIMEOUT: Duration = Duration::from_secs(30);

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn is_cancelled(token: &Option<Arc<AtomicBool>>) -> bool {
    token
        .as_ref()
        .map(|token| token.load(Ordering::Relaxed))
        .unwrap_or(false)
}

/// Detailed download failure surfaced to dialogs and the download queue UI.
#[derive(Clone, Debug, Serialize)]
pub struct DownloadError {
    pub stage: String,
    pub target: String,
    pub causes: Vec<String>,
}

impl DownloadError {
    pub fn new(
        stage: impl Into<String>,
        target: impl Into<String>,
        cause: impl Into<String>,
    ) -> Self {
        Self {
            stage: stage.into(),
            target: target.into(),
            causes: vec![cause.into()],
        }
    }

    pub fn with_causes(
        stage: impl Into<String>,
        target: impl Into<String>,
        causes: Vec<String>,
    ) -> Self {
        Self {
            stage: stage.into(),
            target: target.into(),
            causes,
        }
    }

    pub fn summary(&self) -> String {
        if self.causes.is_empty() {
            return format!("{}失败：{}", self.stage, self.target);
        }
        format!(
            "{}失败：{}\n{}",
            self.stage,
            self.target,
            self.causes.join("\n")
        )
    }
}

impl Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.summary())
    }
}

impl std::error::Error for DownloadError {}

fn attempt_label(attempt: &DownloadAttempt) -> &'static str {
    if attempt.via_mirror {
        "镜像"
    } else {
        "直连"
    }
}

fn record_failure(
    causes: &mut Vec<String>,
    stage: &str,
    attempt: &DownloadAttempt,
    error: &dyn Display,
) {
    let message = format!(
        "{}（{}）失败：{}",
        attempt_label(attempt),
        attempt.url,
        error
    );
    if attempt.via_mirror {
        log::warn!("{} {}", stage, message);
    } else {
        log::error!("{} {}", stage, message);
    }
    causes.push(message);
}

/// Execute a synchronous operation against each planned URL in order (mirror then direct fallback).
pub fn run_attempts_sync<T, E, F>(
    plan: &DownloadUrlPlan,
    stage: &str,
    mut attempt: F,
) -> Result<T, DownloadError>
where
    F: FnMut(&DownloadAttempt) -> Result<T, E>,
    E: Display,
{
    let mut causes = Vec::new();
    for candidate in &plan.attempts {
        match attempt(candidate) {
            Ok(value) => return Ok(value),
            Err(error) => record_failure(&mut causes, stage, candidate, &error),
        }
    }
    Err(DownloadError::with_causes(stage, &plan.original, causes))
}

/// Download a file using mirror-then-direct fallback. Partial files are removed between attempts
/// and when every attempt fails.
pub async fn download_to_file_with_policy<F>(
    plan: &DownloadUrlPlan,
    dest: &Path,
    stage: &str,
    progress: Arc<F>,
    cancel_token: Option<Arc<AtomicBool>>,
) -> Result<(), DownloadError>
where
    F: Fn(u64, u64, u64, u64) + Send + Sync + 'static,
{
    download_verified_file_with_policy(plan, dest, None, stage, progress, cancel_token).await
}

/// Download a file with mirror-then-direct fallback and optional SHA-256 verification per attempt.
/// A mirror attempt that stalls, times out, or returns a wrong checksum is retried through the direct URL.
pub async fn download_verified_file_with_policy<F>(
    plan: &DownloadUrlPlan,
    dest: &Path,
    expected_sha256: Option<&str>,
    stage: &str,
    progress: Arc<F>,
    cancel_token: Option<Arc<AtomicBool>>,
) -> Result<(), DownloadError>
where
    F: Fn(u64, u64, u64, u64) + Send + Sync + 'static,
{
    if let Some(parent) = dest.parent() {
        if !parent.exists() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let expected = expected_sha256
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    let mut causes = Vec::new();
    for candidate in &plan.attempts {
        if is_cancelled(&cancel_token) {
            return Err(DownloadError::new(stage, &plan.original, "下载已取消"));
        }
        if dest.exists() {
            let _ = tokio::fs::remove_file(dest).await;
        }
        let attempt_result: Result<(), String> = async {
            let client = fischl::utils::downloader::AsyncDownloader::setup_client(true).await;
            let mut downloader = tokio::time::timeout(
                CONNECT_TIMEOUT,
                fischl::utils::downloader::AsyncDownloader::new(
                    Arc::new(client),
                    candidate.url.clone(),
                ),
            )
            .await
            .map_err(|_| format!("连接超时（{} 秒）", CONNECT_TIMEOUT.as_secs()))?
            .map_err(|e| e.to_string())?;
            downloader.continue_downloading = false;
            downloader = downloader.with_cancel_token(cancel_token.clone());

            let last_progress = Arc::new(AtomicU64::new(now_millis()));
            let last_progress_cb = last_progress.clone();
            let progress_cb = progress.clone();
            let download_fut = downloader.download(dest.to_path_buf(), move |cur, total, net, disk| {
                last_progress_cb.store(now_millis(), Ordering::Relaxed);
                progress_cb(cur, total, net, disk);
            });
            tokio::pin!(download_fut);
            let mut ticker = tokio::time::interval(Duration::from_secs(1));
            loop {
                tokio::select! {
                    result = &mut download_fut => {
                        result.map_err(|e| e.to_string())?;
                        break;
                    }
                    _ = ticker.tick() => {
                        if is_cancelled(&cancel_token) {
                            return Err("下载已取消".to_string());
                        }
                        let elapsed = now_millis().saturating_sub(last_progress.load(Ordering::Relaxed));
                        if elapsed >= INACTIVITY_TIMEOUT.as_millis() as u64 {
                            return Err(format!("下载超时（{} 秒无进度）", INACTIVITY_TIMEOUT.as_secs()));
                        }
                    }
                }
            }
            if let Some(expected) = expected.as_deref() {
                let actual = sha256_file(dest).map_err(|e| format!("校验文件读取失败: {e}"))?;
                if actual != expected {
                    let _ = tokio::fs::remove_file(dest).await;
                    return Err(format!("校验和不匹配（期望 {expected}，实际 {actual}）"));
                }
            }
            Ok(())
        }
        .await;
        match attempt_result {
            Ok(()) => {
                if candidate.via_mirror {
                    log::info!("{} 通过镜像成功：{}", stage, candidate.url);
                }
                if dest.exists() {
                    return Ok(());
                }
                return Err(DownloadError::new(
                    stage,
                    &plan.original,
                    "下载完成但目标文件不存在",
                ));
            }
            Err(error) => {
                let _ = tokio::fs::remove_file(dest).await;
                if is_cancelled(&cancel_token) {
                    return Err(DownloadError::new(stage, &plan.original, "下载已取消"));
                }
                record_failure(&mut causes, stage, candidate, &error);
            }
        }
    }
    let _ = tokio::fs::remove_file(dest).await;
    Err(DownloadError::with_causes(stage, &plan.original, causes))
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buf).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(attempts: Vec<(&str, bool)>) -> DownloadUrlPlan {
        DownloadUrlPlan {
            original: "https://github.com/a/b".to_string(),
            attempts: attempts
                .into_iter()
                .map(|(url, via_mirror)| DownloadAttempt {
                    url: url.to_string(),
                    via_mirror,
                })
                .collect(),
        }
    }

    #[test]
    fn sync_fallback_tries_next_attempt_after_mirror_failure() {
        let p = plan(vec![
            ("https://mirror/a", true),
            ("https://github.com/a", false),
        ]);
        let result = run_attempts_sync(&p, "下载", |candidate| {
            if candidate.via_mirror {
                Err("mirror down")
            } else {
                Ok(42)
            }
        });
        assert_eq!(result.unwrap(), 42);
    }

    #[test]
    fn sync_failure_collects_all_causes() {
        let p = plan(vec![
            ("https://mirror/a", true),
            ("https://github.com/a", false),
        ]);
        let err = run_attempts_sync::<(), _, _>(&p, "下载", |candidate| {
            if candidate.via_mirror {
                Err("mirror down")
            } else {
                Err("direct down")
            }
        })
        .unwrap_err();
        assert_eq!(err.causes.len(), 2);
        assert!(err.summary().contains("mirror down"));
        assert!(err.summary().contains("direct down"));
    }
}
