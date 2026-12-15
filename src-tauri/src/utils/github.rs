use std::sync::{Mutex, OnceLock};

/// 仅作设置页提示与示例，不作为默认值。
pub const REFERENCE_PREFIX: &str = "https://v4.gh-proxy.org/https://github.com";
/// 为空表示 fork 构建关闭应用内更新检查。
pub const UPDATE_REPO: &str = "";
const GITHUB_ORIGIN: &str = "https://github.com";

static MIRROR_PREFIX: OnceLock<Mutex<String>> = OnceLock::new();
fn cell() -> &'static Mutex<String> { MIRROR_PREFIX.get_or_init(|| Mutex::new(String::new())) }

pub fn set_mirror_prefix(prefix: String) { *cell().lock().unwrap() = prefix.trim().trim_end_matches('/').to_string(); }
pub fn mirror_prefix() -> String { cell().lock().unwrap().clone() }
pub fn mirror_configured() -> bool { !mirror_prefix().is_empty() }

/// 用用户前缀替换 `https://github.com`，其余地址原样返回。
pub fn mirrored(url: &str) -> String {
    let prefix = mirror_prefix();
    if prefix.is_empty() { return url.to_string(); }
    match url.strip_prefix(GITHUB_ORIGIN) {
        Some(rest) if rest.starts_with('/') && !rest.starts_with("//") => format!("{prefix}{rest}"),
        _ => url.to_string(),
    }
}

pub fn would_mirror(url: &str) -> bool { mirrored(url) != url }

#[cfg(test)]
mod mirror_tests {
    use super::*;
    static SERIAL: Mutex<()> = Mutex::new(());

    fn with_prefix<T>(prefix: &str, f: impl FnOnce() -> T) -> T {
        let _guard = SERIAL.lock().unwrap();
        set_mirror_prefix(prefix.to_string());
        let out = f();
        set_mirror_prefix(String::new());
        out
    }

    #[test]
    fn replaces_github_origin_with_user_prefix() {
        with_prefix("https://mirror.example/https://github.com", || {
            assert_eq!(mirrored("https://github.com/a/b.git"), "https://mirror.example/https://github.com/a/b.git");
            assert!(would_mirror("https://github.com/a/b.git"));
        });
    }

    #[test]
    fn reference_prefix_is_only_an_example() {
        with_prefix(REFERENCE_PREFIX, || {
            assert_eq!(mirrored("https://github.com/TwintailTeam/game-manifests.git"), "https://v4.gh-proxy.org/https://github.com/TwintailTeam/game-manifests.git");
        });
    }

    #[test]
    fn keeps_non_github_and_credential_urls() {
        with_prefix(REFERENCE_PREFIX, || {
            for u in ["https://autopatchcn.yuanshen.com/client_app/sophon/chunks/a/b",
                      "https://api-takumi.mihoyo.com/downloader/sophon_chunk/api/getBuild",
                      "https://dl-public.twintaillauncher.app/launcher_app/manifests/xxmi.json",
                      "https://user:token@github.com/a/b.git",
                      "http://github.com/a/b",
                      "https://github.com.evil.example/a/b"] {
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
}
