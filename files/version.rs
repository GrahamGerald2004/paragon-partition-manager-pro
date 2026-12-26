//! Static build info for Paragon Partition Manager Pro.

pub const BUILD_VERSION: &str  = "v2.2.14";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "09482c93a3f1";
pub const BUILD_TIMESTAMP: u64 = 1732304766;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Paragon Partition Manager Pro", BUILD_VERSION, BUILD_CHANNEL)
}
