//! Regression tests for `check_update_status` under the Tracer source-build
//! distribution backend.
//!
//! Previously these tests locked in upstream npm failure JSON shapes. The
//! default Tracer backend never contacts npm / release hosts, so the contract
//! is now the stable unavailable status (no network, no installer, no error).

mod common;

use serial_test::serial;

use common::{reset_home, set_test_version, test_home};
use xai_grok_update::UpdateConfig;
use xai_grok_update::auto_update::check_update_status;

fn setup() {
    let _ = test_home();
    reset_home();
    set_test_version("0.1.181");
    // SAFETY: serial_test; reset_home clears between tests.
    unsafe { std::env::set_var("GROK_INSTALLER", "npm") };
}

fn make_update_config() -> UpdateConfig {
    UpdateConfig {
        proxy_base_url: "http://test.invalid/v1".to_string(),
        auth_scope: "test".to_string(),
        deployment_key: None,
        alpha_test_key: None,
        channel: "stable".to_string(),
        npm_registry: None,
    }
}

#[tokio::test]
#[serial]
async fn check_status_is_unavailable_without_upstream_contact() {
    setup();
    let cfg = make_update_config();
    let status = check_update_status(&cfg).await;

    assert_eq!(status.current_version, "0.1.181");
    assert_eq!(status.latest_version, None);
    assert!(!status.update_available);
    assert!(status.installer.is_none());
    assert_eq!(status.channel, "stable");
    assert!(status.error.is_none());
}

#[tokio::test]
#[serial]
async fn check_status_serializes_unavailable_shape() {
    setup();
    let cfg = make_update_config();
    let status = check_update_status(&cfg).await;
    let json = serde_json::to_value(&status).unwrap();

    assert_eq!(json["currentVersion"], "0.1.181");
    assert!(json["latestVersion"].is_null());
    assert_eq!(json["updateAvailable"], false);
    assert!(json["installer"].is_null());
    assert_eq!(json["channel"], "stable");
    assert!(json["error"].is_null());
}

#[tokio::test]
#[serial]
async fn check_status_never_reports_update_available() {
    setup();
    let cfg = make_update_config();
    let status = check_update_status(&cfg).await;
    assert!(!status.update_available);
    assert!(status.latest_version.is_none());
}

/// Unix trap: even with a fake npm advertising a newer version, no call is made.
#[cfg(unix)]
mod npm_trap {
    use super::*;
    use common::FakeBinGuard;

    #[tokio::test]
    #[serial]
    async fn check_status_does_not_invoke_npm_even_with_newer_version_on_path() {
        setup();
        let g = FakeBinGuard::install_npm();
        g.set_exit_code(0);
        g.set_stdout("\"0.1.182\"");

        let cfg = make_update_config();
        let status = check_update_status(&cfg).await;

        assert!(!status.update_available);
        assert!(status.latest_version.is_none());
        assert!(
            g.args_log().is_empty(),
            "must not query registry: {:?}",
            g.args_log()
        );
    }
}
