//! Static build info for Cartoon Animator 5 Pipeline.

pub const BUILD_VERSION: &str  = "v1.6.23";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "887e8f911c5a";
pub const BUILD_TIMESTAMP: u64 = 1784609810;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cartoon Animator 5 Pipeline", BUILD_VERSION, BUILD_CHANNEL)
}
