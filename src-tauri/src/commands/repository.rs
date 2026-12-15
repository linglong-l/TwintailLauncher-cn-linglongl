use tauri::{AppHandle, Runtime, Manager};
use crate::utils::db_manager::{delete_repository_by_id, get_repositories, get_repository_info_by_id};
use crate::utils::models::LauncherRepository;
use crate::utils::mirror_prompt::{confirm_mirror, MirrorChoice};
use crate::utils::repo_manager::{clone_repository_with_id, repository_id_from_url};

#[tauri::command]
pub fn list_repositories<R: Runtime>(app: AppHandle<R>) -> Option<Vec<LauncherRepository>> {
    get_repositories(&app)
}

#[tauri::command]
pub fn get_repository<R: Runtime>(app: AppHandle<R>, repository_id: String) -> Option<LauncherRepository> {
    get_repository_info_by_id(&app, repository_id)
}

// The mirror confirmation blocks while waiting for the dialog response, so keep it off the main thread.
#[tauri::command(async)]
pub fn add_repository<R: Runtime>(app: AppHandle<R>, url: String) -> Option<bool> {
    if url.is_empty() {
        None
    } else {
        log::info!("Adding repository: {}", url);
        let github_id = repository_id_from_url(&url);
        let clone_url = match confirm_mirror(&app, url.as_str()) {
            MirrorChoice::Mirror => crate::utils::github::mirrored(&url),
            MirrorChoice::Direct => url.clone(),
            MirrorChoice::Cancel => {
                log::info!("Repository clone cancelled at mirror prompt");
                return None;
            }
        };
        let path = app.path().app_data_dir().unwrap().join("manifests");
        let rtn = clone_repository_with_id(&app, &path, clone_url, github_id);

        if rtn.is_ok() {
            log::info!("Successfully added repository: {}", url);
            Some(rtn.unwrap())
        } else {
            log::warn!("Failed to add repository: {}", url);
            None
        }
    }
}

#[tauri::command]
pub fn remove_repository<R: Runtime>(app: AppHandle<R>, id: String) -> Option<bool> {
    if id.is_empty() {
        None
    } else {
        log::info!("Removing repository {}", id);
        // TODO: Properly delete repository bullshit and disallow if installation with ANY manifest of a repo exists
        let rtn = delete_repository_by_id(&app, id.clone());
        if rtn.is_ok() {
            log::info!("Successfully removed repository {}", id);
            Some(rtn.unwrap())
        } else {
            log::warn!("Failed to remove repository {}", id);
            None
        }
    }
}