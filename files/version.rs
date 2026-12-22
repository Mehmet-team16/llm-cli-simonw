//! Static build info for Llm Cli Simonw.

pub const BUILD_VERSION: &str  = "v1.6.24";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "08b0ea0e4ba9";
pub const BUILD_TIMESTAMP: u64 = 1751392883;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Llm Cli Simonw", BUILD_VERSION, BUILD_CHANNEL)
}
