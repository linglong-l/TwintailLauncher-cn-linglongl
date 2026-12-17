use std::sync::{Mutex, OnceLock};

/// 仅测试用示例；设置页不预填，本项目不提供镜像。
#[cfg(test)]
pub const REFERENCE_PREFIX: &str = "https://v4.gh-proxy.org/https://github.com";
/// 为空表示 fork 构建关闭应用内更新检查。
pub const UPDATE_REPO: &str = "";
const GITHUB_ORIGIN: &str = "https://github.com";

static MIRROR_PREFIX: OnceLock<Mutex<String>> = OnceLock::new();
fn cell() -> &'static Mutex<String> {
    MIRROR_PREFIX.get_or_init(|| Mutex::new(String::new()))
}

pub fn set_mirror_prefix(prefix: String) {
    *cell().lock().unwrap() = prefix.trim().trim_end_matches('/').to_string();
}
pub fn mirror_prefix() -> String {
    cell().lock().unwrap().clone()
}
pub fn mirror_configured() -> bool {
    !mirror_prefix().is_empty()
}

/// 用用户前缀替换 `https://github.com`，其余地址原样返回。
pub fn mirrored(url: &str) -> String {
    let prefix = mirror_prefix();
    if prefix.is_empty() {
        return url.to_string();
    }
    match url.strip_prefix(GITHUB_ORIGIN) {
        Some(rest) if rest.starts_with('/') && !rest.starts_with("//") => format!("{prefix}{rest}"),
        _ => url.to_string(),
    }
}

pub fn would_mirror(url: &str) -> bool {
    mirrored(url) != url
}

/// 是否为可被镜像改写的 GitHub 链接（仅 `https://github.com/...`，不含凭据/子域伪装）。
pub fn is_github_url(url: &str) -> bool {
    matches!(url.strip_prefix(GITHUB_ORIGIN), Some(rest) if rest.starts_with('/') && !rest.starts_with("//"))
}

/// 将历史遗留的镜像 origin 还原为规范 GitHub URL；非 GitHub/非镜像地址原样返回。
pub fn canonicalize_remote_url(url: &str) -> String {
    if is_github_url(url) {
        return url.to_string();
    }
    let prefix = mirror_prefix();
    if !prefix.is_empty() {
        if let Some(rest) = url.strip_prefix(&prefix) {
            if rest.starts_with('/') && !rest.starts_with("//") {
                let candidate = format!("{GITHUB_ORIGIN}{rest}");
                if is_github_url(&candidate) {
                    return candidate;
                }
            }
        }
    }
    url.to_string()
}

#[cfg(test)]
pub static TEST_PREFIX_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod mirror_tests {
    use super::*;

    fn with_prefix<T>(prefix: &str, f: impl FnOnce() -> T) -> T {
        let _guard = TEST_PREFIX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_mirror_prefix(prefix.to_string());
        let out = f();
        set_mirror_prefix(String::new());
        out
    }

    #[test]
    fn replaces_github_origin_with_user_prefix() {
        with_prefix("https://mirror.example/https://github.com", || {
            assert_eq!(
                mirrored("https://github.com/a/b.git"),
                "https://mirror.example/https://github.com/a/b.git"
            );
            assert!(would_mirror("https://github.com/a/b.git"));
        });
    }

    #[test]
    fn reference_prefix_is_only_an_example() {
        with_prefix(REFERENCE_PREFIX, || {
            assert_eq!(
                mirrored("https://github.com/TwintailTeam/game-manifests.git"),
                "https://v4.gh-proxy.org/https://github.com/TwintailTeam/game-manifests.git"
            );
        });
    }

    #[test]
    fn keeps_non_github_and_credential_urls() {
        with_prefix(REFERENCE_PREFIX, || {
            for u in [
                "https://autopatchcn.yuanshen.com/client_app/sophon/chunks/a/b",
                "https://api-takumi.mihoyo.com/downloader/sophon_chunk/api/getBuild",
                "https://dl-public.twintaillauncher.app/launcher_app/manifests/xxmi.json",
                "https://user:token@github.com/a/b.git",
                "http://github.com/a/b",
                "https://github.com.evil.example/a/b",
            ] {
                assert_eq!(mirrored(u), u);
                assert!(!would_mirror(u));
            }
        });
    }

    #[test]
    fn empty_prefix_is_identity() {
        with_prefix("", || {
            assert!(!mirror_configured());
            assert_eq!(mirrored("https://github.com/a/b"), "https://github.com/a/b");
        });
    }

    #[test]
    fn trailing_slash_is_normalized() {
        with_prefix("https://mirror.example/https://github.com/", || {
            assert_eq!(mirror_prefix(), "https://mirror.example/https://github.com");
        });
    }

    #[test]
    fn recognizes_github_urls_and_canonicalizes_mirror_origins() {
        assert!(is_github_url("https://github.com/a/b.git"));
        assert!(!is_github_url("https://github.com.evil.example/a/b"));
        assert!(!is_github_url("https://user:token@github.com/a/b.git"));
        with_prefix("https://mirror.example/https://github.com", || {
            assert_eq!(
                canonicalize_remote_url("https://mirror.example/https://github.com/a/b.git"),
                "https://github.com/a/b.git"
            );
            assert_eq!(
                canonicalize_remote_url("https://github.com/a/b.git"),
                "https://github.com/a/b.git"
            );
            assert_eq!(canonicalize_remote_url("/local/path"), "/local/path");
        });
    }
}
