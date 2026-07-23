# Remaining Upstream References

> Intentionally preserved old-brand / provider references after the Tracer
> rebrand. Each entry explains why it remains. Product-facing references to the
> old brand must not appear here without justification (Phase 10 final audit
> reconciles this list).

## Provider / protocol wire contracts (preserved per rebrand boundary)

| Identifier | Location | Why preserved |
|---|---|---|
| `User-Agent: grok-shell/<version> (os; arch)` to `api.x.ai` | `xai-grok-http/src/lib.rs`, `xai-grok-pager/src/client_identity.rs` | xAI server-side traffic bucketing wire contract; renaming risks provider mis-attribution. Pending telemetry-sink ownership confirmation. |
| OTel scope `ai.xai.grok_code`; event `grok_code.session_start` | `xai-grok-telemetry/tests/external_otlp*.rs` | Telemetry attribution to xAI sinks; preserved until sink ownership confirmed. |
| `XAI_API_KEY`, `XAI_API` (base url), `XAI_OAUTH`, `XAI_IMAGINE`, `XAI_VIDEO` | provider envs | xAI provider auth + model endpoints. |
| `api.x.ai` / `wss://api.x.ai/v1/stt` URLs | `xai-grok-voice/src/stt/streaming.rs`, config | xAI-owned API endpoints. |
| Grok model IDs / `grok-…` model names | model config | xAI model terminology. |
| `x-grok-client-identifier` header (name + `grok-shell` value) | `xai-grok-voice/src/stt/streaming.rs` | xAI-defined provider wire header. |
| xAI provider auth modules / flow | `xai-grok-auth` | provider integration. |
| `authors = ["xAI"]` in Cargo.toml | `xai-grok-pager-bin`, `xai-grok-telemetry` | upstream authorship — not replaced with false Tracer authorship. |

## Release / distribution (unresolved — no owned Tracer identity yet)

| Identifier | Location | Why preserved |
|---|---|---|
| npm package `@xai-official/grok` (+ platform pkgs) | `xai-grok-pager/npm/*/package.json`, `xai-grok-update/src/auto_update.rs` | No owned Tracer npm scope is known; changing it would break tooling with no safe publish name. Marked unresolved. |
| install host `https://x.ai/cli/install.{sh,ps1}` | `README.md`, `xai-grok-update/src/auto_update.rs` | Upstream install host; Tracer-owned host unknown. Neutral placeholder used in README. |
| gh-release repo `xai-org-shared/grok-build` + artifact `grok-*` | `xai-grok-update/src/auto_update.rs:42` | Upstream release infrastructure; Tracer release pipeline unresolved. |
| HackerOne `https://hackerone.com/x` | `SECURITY.md` | Upstream security program; Tracer security channel unresolved. |

## Deferred (Phase 5 blocked — see rebrand-audit.md)

| Identifier | Location | Why deferred |
|---|---|---|
| Crate package names `xai-grok-*` (and `xai_grok_*` module paths) | workspace-wide | Root `Cargo.toml` is GENERATED (upstream bazel monorepo; no generator in this tree). `[workspace.dependencies]` path entries lack `package=` renames, so a package rename requires editing the generated root manifest — forbidden. Blocked pending generator availability. Product-facing identity (binary `tracer`, CLI strings, descriptions, docs) is rebranded independently. |
| `xai-*` non-grok common crates | `crates/common/*`, etc. | Upstream reusable infrastructure namespace; default keep per rebrand-map.md §D. |
| `grok_home()` / `~/.grok` config path | `xai-grok-config` | Phase 6 (read-old/write-new migration) — not yet applied; deferred to keep diff focused and verified. |
| Internal Rust identifiers (`GrokVersion`, `GrokBuildEnvironment`, `get_installed_grok_version`, log targets `xai_grok_*`) | various | Tied to crate-namespace migration (Phase 5); deferred with it. |

## Verification note

This list is seeded during Phases 2–8. Phase 10 (final stale-brand audit) will
re-run the case-insensitive search and reconcile every remaining occurrence
against this file.

## Phase-10 stale-brand audit (git-aware, evidence)

Commands run (tracked working tree, excludes `target/` and generated build
output; untracked files not covered by `git grep` — checked separately):

- `git grep -n -i -E "x\.ai/cli|@xai-official/grok|xai-org-shared/grok-build|hackerone"`
- `git grep -c -i -E "grok build|grok-build"`
- `git grep -c -i -E "xai-grok|xai_grok"`
- `git grep -c -i -E "\.grok|GROK_"`

### Distribution / security references (high-priority for rebrand boundary #3)

| Location | Reference | Classification | Action |
|---|---|---|---|
| `SECURITY.md` | `hackerone.com/x` | unresolved distribution/security identity | Rewritten (this pass): Tracer-specific reports NOT directed to xAI HackerOne; private contact unresolved. |
| `xai-grok-pager/docs/user-guide/01-getting-started.md` | `x.ai/cli/install.sh`, `install.ps1`, `GROK_VERSION` | unresolved distribution identity (upstream install) | Banner prepended (this pass): clarified upstream, not Tracer-owned; source-only. Full rewrite deferred (Phase 8). |
| `xai-grok-pager/npm/*/README.md` (7) | `npm install -g @xai-official/grok` | unresolved distribution identity (upstream npm) | Banner prepended (this pass): upstream package, not Tracer-owned. |
| `xai-grok-pager/scripts/install.sh`, `install.ps1`, `install-enterprise.{sh,ps1}` | `https://x.ai/cli` (download) | unresolved distribution identity (code) | **Guarded/bannered (release-safety pass)** — `install.sh`/`install-enterprise.sh` exit with a Tracer source-install message unless `TRACER_ALLOW_UPSTREAM_INSTALLER=1`; `install.ps1`/`install-enterprise.ps1` carry an UPSTREAM-ONLY banner. Tracer docs do not instruct running them. |
| `xai-grok-update/src/auto_update.rs` | `manual_install_cmd` to `x.ai/cli/install.{sh,ps1}`; `reinstall_hint` to `@xai-official/grok`, `xai-org-shared/grok-build` | unresolved distribution identity (runtime auto-update) | **Disabled (release-safety pass)** — entry points guarded: `run_update_if_available`, `check_update_status`, and `run_update_command` (`tracer update`) return early with an informational message; no upstream API contact, download, or install. Original implementation preserved (unreachable) in git history. |
| `xai-grok-update/src/version.rs` | `NPM_PACKAGE=@xai-official/grok`, `GH_RELEASE_REPO=xai-org-shared/grok-build`, `CLI_BASE_URL_PRIMARY=https://x.ai/cli` | unresolved distribution identity (runtime consts) | **Unreachable (release-safety pass)** — consts preserved in git history; the update execution path that consumed them is guarded/disabled (see auto_update.rs row). |
| `xai-grok-pager-render/src/link_opener.rs`, `app/dispatch/billing.rs` | `x.ai/cli` marketing links | provider/upstream marketing (code) | Deferred (code). |
| `xai-grok-shell-base/src/util/changelog.rs` | `https://x.ai/cli/changelogs` | upstream changelog CDN | Deferred (code). |
| `xai-grok-shell/README.md` | `x.ai/cli/install.sh` | unresolved distribution (crate README) | Deferred (Phase 8 crate-doc sweep). |
| `xai-grok-pager/tests/fixtures/historic_bash_cmds.txt` | `x.ai/cli/install.sh` | test fixture (historical) | Keep (test fixture). |

### Broad brand-namespace counts (classification)

- `grok build|grok-build`: `README.md`(2), `CONTRIBUTING.md`(1), `SECURITY.md`(1)
  = **legal/upstream attribution** ("independent fork of Grok Build") —
  intentional. Remainder across `xai-grok-*` crates = **deferred internal
  namespace / upstream-authored docs** (Phase 5/8).
- `xai-grok|xai_grok`: `Cargo.lock`(189), `Cargo.toml`(67) = **generated/legal,
  do not edit**; `THIRD-PARTY-NOTICES`(9), `clippy.toml`(2) = legal/config;
  `README.md`(11) = architecture/attribution (crate paths); all `xai-grok-*`
  crate sources = **deferred internal namespace** (Phase 5).
- `.grok|GROK_`: `README.md`(3) = current config path (documented honestly);
  `xai-grok-config/src/paths.rs`(32), `loader.rs`(25) and many callers =
  **deferred config/env migration** (Phase 6); large counts in
  `xai-grok-workspace`/`xai-grok-agent` = internal config/state usage (Phase 6).

### Summary

- **Product branding requiring change (done)**: README, SECURITY, CONTRIBUTING,
  CLI/version strings, completions, crate descriptions, user-guide/npm banners.
- **Provider/model contract (preserved)**: xAI UA, OTel scope, `XAI_API_KEY`,
  model IDs, `x-grok-client-identifier`, `api.x.ai`.
- **Legal/upstream attribution (preserved/intentional)**: `LICENSE`,
  `THIRD-PARTY-NOTICES`, `SOURCE_REV`, `authors=["xAI"]`, "fork of Grok Build".
- **Compatibility surface (preserved)**: provider wire identifiers.
- **Unresolved distribution identity (deferred)**: npm packages, install scripts,
  auto-update runtime consts/channel, install host, HackerOne (Tracer contact).
- **Deferred internal namespace**: `xai-grok-*` crates / `xai_grok_*` modules (Phase 5).
- **Historical migration documentation**: MIGRATION.md, UPSTREAM.md.

This scan is evidence-based but not per-occurrence exhaustive across all ~85
crates; full per-occurrence reconciliation remains required external verification
(see `external-verification.md`).
