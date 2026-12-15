use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Runtime};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MirrorChoice { Mirror, Direct, Cancel }

static PENDING: OnceLock<Mutex<HashMap<String, Sender<MirrorChoice>>>> = OnceLock::new();
fn pending() -> &'static Mutex<HashMap<String, Sender<MirrorChoice>>> { PENDING.get_or_init(|| Mutex::new(HashMap::new())) }

pub fn resolve_prompt(callback_id: &str, button_index: usize) {
    if let Some(tx) = pending().lock().unwrap().remove(callback_id) {
        // Cancel is the first button because dismissing the dialog reports index 0.
        let choice = match button_index { 0 => MirrorChoice::Cancel, 1 => MirrorChoice::Direct, 2 => MirrorChoice::Mirror, _ => MirrorChoice::Cancel };
        let _ = tx.send(choice);
    }
}

/// 每次将走镜像的下载都必须调用；无「不再询问」；关闭对话框视为取消，超时默认走原始（直连）路径。
pub fn confirm_mirror<R: Runtime>(app: &AppHandle<R>, target: &str) -> MirrorChoice {
    if !crate::utils::github::mirror_configured() { return MirrorChoice::Direct; }
    let id = format!("mirror_prompt_{}", uuid::Uuid::now_v7());
    let (tx, rx) = channel();
    pending().lock().unwrap().insert(id.clone(), tx);
    let prefix = crate::utils::github::mirror_prefix();
    let vars = std::collections::HashMap::from([("target", target), ("mirror", prefix.as_str())]);
    crate::utils::show_dialog_with_callback(app, "confirm", "TwintailLauncher", "dialogs.mirror_confirm",
        Some(vec!["dialogs.buttons.cancel", "dialogs.buttons.direct_download", "dialogs.buttons.mirror_download"]),
        Some(id.as_str()), Some(vars));
    let choice = rx.recv_timeout(Duration::from_secs(300)).unwrap_or(MirrorChoice::Direct);
    pending().lock().unwrap().remove(&id);
    log::info!("Mirror prompt for {} resolved as {:?}", target, choice);
    choice
}
