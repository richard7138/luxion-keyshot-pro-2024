//! Static build info for Luxion Keyshot Pro 2024.

pub const BUILD_VERSION: &str  = "v1.9.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b0d17a1d8d27";
pub const BUILD_TIMESTAMP: u64 = 1744573832;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Luxion Keyshot Pro 2024", BUILD_VERSION, BUILD_CHANNEL)
}
