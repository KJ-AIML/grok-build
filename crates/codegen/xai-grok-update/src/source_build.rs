//! Tracer source-build update distribution backend.
//!
//! The default Tracer build never selects the upstream distribution updater.
//! Public update entry points resolve through [`selected_backend`] so release
//! behavior is centralized and testable — not dependent on scattered early
//! returns alone.

use crate::auto_update::UpdateStatus;

/// Exact informational message for `tracer update` in source builds.
pub const SOURCE_BUILD_UPDATE_MSG: &str = "Tracer automatic updates are not available in this source build. Build the latest version from source.";

/// Stable JSON response for `tracer update --json` (and `--check --json`).
pub const SOURCE_BUILD_UPDATE_JSON: &str = r#"{"auto_update_unavailable":true}"#;

/// Which distribution backend this build selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateDistributionBackend {
    /// No upstream release API, download, install, or updater subprocess.
    SourceBuildDisabled,
}

/// Default Tracer selection: always the source-build disabled backend.
///
/// Upstream distribution code may remain in-tree for history and internal
/// helper tests, but it is never selected here.
#[inline]
pub fn selected_backend() -> UpdateDistributionBackend {
    UpdateDistributionBackend::SourceBuildDisabled
}

/// `true` only when an upstream distribution backend is selected.
///
/// Always `false` in the default Tracer build.
#[inline]
pub fn upstream_distribution_enabled() -> bool {
    !matches!(
        selected_backend(),
        UpdateDistributionBackend::SourceBuildDisabled
    )
}

/// Unavailable [`UpdateStatus`] used by startup checks and `--check`.
pub fn unavailable_update_status(current_version: String, channel: String) -> UpdateStatus {
    UpdateStatus {
        current_version,
        latest_version: None,
        update_available: false,
        installer: None,
        channel,
        auto_update: None,
        error: None,
    }
}

/// Print the CLI `tracer update` response (text or JSON).
pub fn print_cli_update_response(json: bool) {
    if json {
        println!("{SOURCE_BUILD_UPDATE_JSON}");
    } else {
        println!("{SOURCE_BUILD_UPDATE_MSG}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_backend_is_source_build_disabled() {
        assert_eq!(
            selected_backend(),
            UpdateDistributionBackend::SourceBuildDisabled
        );
        assert!(!upstream_distribution_enabled());
    }

    #[test]
    fn unavailable_status_reports_no_update() {
        let status = unavailable_update_status("0.1.0".into(), "stable".into());
        assert_eq!(status.current_version, "0.1.0");
        assert_eq!(status.channel, "stable");
        assert!(!status.update_available);
        assert!(status.latest_version.is_none());
        assert!(status.installer.is_none());
        assert!(status.error.is_none());
    }

    #[test]
    fn message_constants_are_exact() {
        assert_eq!(
            SOURCE_BUILD_UPDATE_MSG,
            "Tracer automatic updates are not available in this source build. Build the latest version from source."
        );
        assert_eq!(
            SOURCE_BUILD_UPDATE_JSON,
            r#"{"auto_update_unavailable":true}"#
        );
    }
}
