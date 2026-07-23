//! Tracer source-build distribution backend tests.
//!
//! Proves the default backend never contacts upstream release hosts, never
//! spawns an updater subprocess, and never runs npm install — without real
//! network traffic.

mod common;

use serial_test::serial;

use common::{make_update_config, reset_home, set_test_version, test_home};
use xai_grok_update::auto_update::{
    UpdateRunMode, auto_update_target, check_update_background, check_update_status,
    ensure_latest_on_disk, run_update, run_update_if_available,
};
use xai_grok_update::{
    SOURCE_BUILD_UPDATE_JSON, SOURCE_BUILD_UPDATE_MSG, UpdateDistributionBackend, selected_backend,
    unavailable_update_status, upstream_distribution_enabled,
};

fn setup_home() {
    let _ = test_home();
    reset_home();
    set_test_version("0.1.181");
    // SAFETY: serial_test; reset_home clears between tests.
    unsafe { std::env::set_var("GROK_INSTALLER", "npm") };
}

#[test]
fn default_backend_never_selects_upstream() {
    assert_eq!(
        selected_backend(),
        UpdateDistributionBackend::SourceBuildDisabled
    );
    assert!(!upstream_distribution_enabled());
}

#[test]
fn source_build_message_constants_are_exact() {
    assert_eq!(
        SOURCE_BUILD_UPDATE_MSG,
        "Tracer automatic updates are not available in this source build. Build the latest version from source."
    );
    assert_eq!(
        SOURCE_BUILD_UPDATE_JSON,
        r#"{"auto_update_unavailable":true}"#
    );
    let parsed: serde_json::Value = serde_json::from_str(SOURCE_BUILD_UPDATE_JSON).unwrap();
    assert_eq!(parsed["auto_update_unavailable"], true);
}

#[test]
fn unavailable_status_helper_is_stable() {
    let status = unavailable_update_status("0.1.181".into(), "alpha".into());
    assert_eq!(status.current_version, "0.1.181");
    assert_eq!(status.channel, "alpha");
    assert!(!status.update_available);
    assert!(status.latest_version.is_none());
    assert!(status.installer.is_none());
    assert!(status.auto_update.is_none());
    assert!(status.error.is_none());
}

#[tokio::test]
#[serial]
async fn check_update_status_returns_no_update() {
    setup_home();
    let cfg = make_update_config("stable");

    let status = check_update_status(&cfg).await;

    assert_eq!(status.current_version, "0.1.181");
    assert!(!status.update_available);
    assert!(status.latest_version.is_none());
    assert!(status.installer.is_none());
    assert!(status.error.is_none());
}

#[tokio::test]
#[serial]
async fn startup_update_check_returns_no_update_and_spawns_nothing() {
    setup_home();
    let cfg = make_update_config("stable");

    let ran = run_update_if_available(UpdateRunMode::NonBlocking, false, &cfg)
        .await
        .unwrap();
    assert!(!ran);

    let bg = check_update_background(&cfg).await;
    assert!(bg.update.is_none());
    assert!(bg.download.is_none(), "must not spawn updater subprocess");
}

#[tokio::test]
#[serial]
async fn run_update_is_non_destructive_for_force_and_channel_flags() {
    setup_home();
    let mut cfg = make_update_config("stable");

    let result = run_update(true, Some("0.1.999"), Some("alpha"), &mut cfg)
        .await
        .unwrap();

    assert!(result.is_none());
    assert_eq!(
        cfg.channel, "alpha",
        "channel preference remains local/config-only"
    );
}

#[test]
fn channel_preference_message_is_exact() {
    use xai_grok_update::auto_update::channel_preference_set_message;
    assert_eq!(
        channel_preference_set_message("alpha"),
        "Update channel preference set to alpha."
    );
    assert_eq!(
        channel_preference_set_message("stable"),
        "Update channel preference set to stable."
    );
}

#[tokio::test]
#[serial]
async fn apply_channel_switch_persists_local_preference() {
    use xai_grok_update::auto_update::apply_channel_switch;

    setup_home();
    let mut cfg = make_update_config("stable");
    apply_channel_switch(Some("alpha"), &mut cfg).await;
    assert_eq!(cfg.channel, "alpha");

    // Preference is written to config.toml under GROK_HOME (local only).
    let config_path = test_home().join("config.toml");
    let body = std::fs::read_to_string(&config_path).unwrap_or_default();
    assert!(
        body.contains("alpha") || body.contains("channel"),
        "expected persisted channel preference in {}: {body}",
        config_path.display()
    );
}

#[tokio::test]
#[serial]
async fn ensure_latest_and_auto_update_target_do_not_install() {
    setup_home();
    let cfg = make_update_config("stable");

    let outcome = ensure_latest_on_disk(&cfg).await.unwrap();
    assert!(outcome.installed.is_none());
    assert!(!outcome.relaunch_needed);
    assert!(auto_update_target(&cfg).await.is_none());
}

#[tokio::test]
#[serial]
async fn provider_proxy_url_is_unaffected_by_disabled_updater() {
    // Conceptual separation: UpdateConfig still carries provider proxy settings;
    // the disabled distribution backend must not clear or rewrite them.
    setup_home();
    let cfg = make_update_config("stable");
    assert_eq!(cfg.proxy_base_url, "http://test.invalid/v1");
    let _ = check_update_status(&cfg).await;
    assert_eq!(cfg.proxy_base_url, "http://test.invalid/v1");
    assert_eq!(cfg.auth_scope, "test");
}

/// Stronger proof on Unix: a fake `npm` on PATH must not be invoked.
#[cfg(unix)]
mod npm_trap {
    use super::*;
    use common::FakeBinGuard;

    fn setup_npm_trap() -> FakeBinGuard {
        setup_home();
        let g = FakeBinGuard::install_npm();
        g.set_stdout("\"9.9.9\"");
        g.set_exit_code(0);
        g
    }

    #[tokio::test]
    #[serial]
    async fn public_entry_points_do_not_invoke_npm() {
        let g = setup_npm_trap();
        let mut cfg = make_update_config("stable");

        let _ = check_update_status(&cfg).await;
        let _ = run_update_if_available(UpdateRunMode::Blocking, false, &cfg)
            .await
            .unwrap();
        let _ = check_update_background(&cfg).await;
        let _ = ensure_latest_on_disk(&cfg).await.unwrap();
        let _ = auto_update_target(&cfg).await;
        let _ = run_update(true, None, Some("alpha"), &mut cfg)
            .await
            .unwrap();

        assert!(
            g.args_log().is_empty(),
            "no public update path may invoke npm: {:?}",
            g.args_log()
        );
    }
}
