//! Static build info for Dmitry Sches Tantra 2.

pub const BUILD_VERSION: &str  = "v4.0.23";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8fe68f34d2f0";
pub const BUILD_TIMESTAMP: u64 = 1718345552;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dmitry Sches Tantra 2", BUILD_VERSION, BUILD_CHANNEL)
}
