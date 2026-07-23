# Tracer Rebrand — Release-Safety & Verification Gate Report

> Verification-and-test-reconciliation pass. Supersedes prior wording in this
> file for current state. Uncommitted reviewable diff; no push / PR / history
> rewrite. Generated root `Cargo.toml` not mutated. Phase 5 crate rename and
> Phase 6 config migration were not performed.

**Final status: Tracer release-safe source-build candidate — verification
failures remain.**

(Required `cargo clippy --workspace --all-targets --all-features` and
`cargo test --workspace` did not fully pass on this Windows host — see §5.
Core rebrand compile, updater tests, release binary, and runtime update
behavior were verified.)

## 1. Release-safety result

**Tracer is designed to run locally without invoking upstream distribution
channels. Buildability and runtime behavior remain pending verification** for
full workspace clippy/tests; the release binary and disabled updater path were
runtime-verified on this host.

By construction (centralized source-build distribution backend) and runtime
evidence:

- Upstream **automatic update** is disabled via `selected_backend()` →
  `SourceBuildDisabled` (no upstream release API, download, install, or
  self-spawn on public entry points).
- `tracer update` returns a successful, non-destructive informational message.
- Upstream **install scripts** are guarded/bannered.
- Tracer **authored prose docs** do not direct users to upstream distribution or
  the xAI HackerOne program as Tracer-owned.
- Provider API traffic to `api.x.ai` is unaffected and unrelated to the updater.

## 2. Update behavior

- `tracer update` (and `--check`, `--force-reinstall`, `--version`, channel
  switches) → prints `Tracer automatic updates are not available in this source
  build. Build the latest version from source.` (or `{"auto_update_unavailable":true}`
  for `--json`) and returns success. No upstream contact.
- Startup/background update checks: `run_update_if_available` /
  `check_update_background` return no-update / no download.
- `check_update_status` returns unavailable `UpdateStatus` without network.
- Selection is centralized in `xai-grok-update::source_build`. Preserved
  upstream implementations live as private `*_upstream` helpers and are not
  selected.

## 3. Repository documentation

Release-relevant rebrand documents are **present inside the repository working
tree and ready to be added** at `docs/rebrand/` (scrubbed; understandable
without Heli):

- `rebrand-audit.md`, `rebrand-map.md`, `remaining-upstream-references.md`,
  `rebrand-implementation-report.md`, `correction-pass-report.md`,
  `external-verification.md`, `release-safety-report.md` (this file).

Plus repo-root: `UPSTREAM.md`, `MIGRATION.md`.

Do not call any of these files version-controlled until they are actually
tracked by Git.

## 4. Runtime identity audit

- Product-facing CLI name / `--version` / usage: `tracer` (fixed
  `PagerArgs` `name`/`about` and `parse_and_apply_cwd` bin_name).
- Completions: root command `tracer`; zsh rewrite tokens match
  (`_tracer_commands`, `tracer-command-$line[1]`, `case $line[1]`).
- Remaining `grok` strings in help/completions are largely `~/.grok` config
  paths (Phase 6 deferred) or preserved provider surfaces — not the root
  invocation name.

## 5. Verification (exact commands, exit codes, real outcomes)

Toolchain pin: `rust-toolchain.toml` → **1.92.0** (not changed).

| Command | Exit | Duration | Result | Notes |
|---|---:|---:|---|---|
| `cargo metadata --no-deps --format-version 1` | 0 | ~0.7s | **PASS** | |
| `cargo fmt --all -- --check` | 0 | ~24s | **PASS** | after `cargo fmt --all` |
| `cargo check --workspace` | 0 | ~490s | **PASS** | after protoc + Windows `xai-proto-build` dep-file fix |
| `cargo test -p xai-grok-update` | 0 | ~86–1400s* | **PASS** | 129 lib + integration suites; *rebuild after clean |
| `cargo test -p xai-grok-pager --lib completions_cmd` | 0 | ~varies | **PASS** | zsh rewrite test; full `-p xai-grok-pager` hit disk-full |
| `cargo test --workspace` | — | — | **NOT PASS** | disk exhaustion on this host; not claimed passed |
| `cargo clippy --workspace --all-targets --all-features` | 101 | ~16–890s | **FAIL** | pre-existing `runfiles` / bazel feature on Windows — not rebrand |
| `cargo clippy --workspace --all-targets` | 101 | ~672s | **FAIL** | pre-existing `xai-grok-sandbox` example (`libc`) on Windows |
| `cargo build -p xai-grok-pager-bin --release` | 0 | ~36m | **PASS** | via `CARGO_TARGET_DIR=C:\t` + `link-arg=/DEBUG:NONE` (LNK1318 PDB workaround) |
| `tracer.exe --help` | 0 | ~55ms | **PASS** | `Usage: tracer …` |
| `tracer.exe --version` | 0 | ~28ms | **PASS** | `tracer 0.2.102 (98c3b24) [stable]` |
| `tracer.exe completions {powershell,bash,zsh,fish,elvish}` | 0 | &lt;200ms | **PASS** | root `tracer` |
| `tracer.exe update` / `--json` / flags | 0 | &lt;120ms | **PASS** | source-build message / JSON |

Rebrand-introduced test failure fixed: `test_user_facing_constants_are_stable`
expected old `` `grok update` `` string → updated to `` `tracer update` ``.

## 6. Git inventory

From `repos/grok-build` (post-pass):

- Tracked modifications: 34 files (`git diff --stat`: ~514 insertions, ~704 deletions).
- Untracked (ready to be added, **not** version-controlled yet): `MIGRATION.md`,
  `UPSTREAM.md`, `docs/rebrand/*`, `crates/codegen/xai-grok-update/src/source_build.rs`,
  `crates/codegen/xai-grok-update/tests/test_source_build_disabled.rs`.
- `git diff --check`: clean (warnings are CRLF notices only).
- Generated root `Cargo.toml` unchanged.

## 7. Remaining release blockers

1. Full `cargo test --workspace` and `cargo clippy --… --all-features` on a host
   with sufficient disk / Unix sandbox features (or feature-gated exclusions).
2. No Tracer-owned distribution channel.
3. No private Tracer security reporting channel.
4. Phase 6 config migration (`~/.grok` → `~/.tracer`) not implemented.
5. Phase 5 crate rename deferred.

## 8. Owner decision

**Accept as a reviewable source-build candidate with verified disabled updater
and working `tracer` binary on this host**, but **not** as fully verification-
green for workspace clippy/tests. Not public-release-ready.
