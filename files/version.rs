//! Static build info for Waves Abbey Road Reverb Plates.

pub const BUILD_VERSION: &str  = "v3.2.26";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f6481aad011e";
pub const BUILD_TIMESTAMP: u64 = 1708446188;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Abbey Road Reverb Plates", BUILD_VERSION, BUILD_CHANNEL)
}
