# Tracer Rebrand — Implementation Report (correction pass)

> **Status: Tracer identity migration — verified low-risk surfaces complete;
> runtime migration and full build verification pending.**
>
> This is a **low-risk rebrand implementation candidate, not final completion.**
> Uncommitted reviewable local diff; no push / PR / history rewrite. The
> generated root `Cargo.toml` was not mutated.

## Rebrand result (qualified)

Surfaces rebranded to Tracer that could be changed **without** touching the
generated root manifest or running unverified workspace-wide mutations:

- **Cargo binary target is configured as `tracer`** — `[[bin]] name` and
  `default-run` in `xai-grok-pager-bin/Cargo.toml` are set to `tracer`. The
  executable has **not** been built or run; `tracer --help` and `tracer --version`
  have **not** been executed (env-limited host — see Verification).
- **CLI/version output strings** say Tracer: startup header (`Tracer - v{}`),
  update/version messages (`Tracer - v{} [{}]`, "A new version of Tracer is
  available", `Run `tracer update`…`). String edits only; not runtime-verified.
- **Shell completions** target `tracer` (name, `generate()` calls, zsh-fix
  tokens, test assertions) — self-consistent by inspection, **unverified by
  `cargo test`**.
- **README** rewritten as a Tracer product doc (source-only install;
  unresolved distribution marked).
- **Crate descriptions** → Tracer (4 per-crate manifests).
- **Legal/provenance**: `UPSTREAM.md`, `MIGRATION.md`, `SECURITY.md`,
  `CONTRIBUTING.md` fork notes; `LICENSE`/`THIRD-PARTY-NOTICES`/`SOURCE_REV`
  untouched.
- **Distribution-direction correction**: user-guide getting-started + 7 npm
  READMEs bannered (upstream `x.ai/cli`/`@xai-official/grok` clarified as
  upstream, not Tracer-owned); `SECURITY.md` rewritten so Tracer-specific reports
  are not directed to xAI HackerOne.

Identity is **not** fully consistent across all product-facing surfaces: config
paths (`~/.grok/`), TUI surfaces, user-guide pages (display names), distribution
metadata (npm package identity, install scripts, auto-update channel), and
internal crate/module names remain unresolved (see Remaining blockers).

Provider-facing wire identifiers (xAI UA, OTel scope, `XAI_API_KEY`, model IDs,
`x-grok-client-identifier`, xAI endpoints) are preserved unchanged. Runtime
distribution identity (`auto_update.rs`/`version.rs` consts pointing at
`x.ai/cli`, `@xai-official/grok`, `xai-org-shared/grok-build`) is also preserved
and recorded as unresolved.

## Naming changes (old → new)

| Old | New | Surface |
|---|---|---|
| `grok` (binary) | `tracer` | `[[bin]] name` + `default-run` configured as `tracer` (binary not built/run); npm `bin`; README/install |
| `Grok Build` (display) | `Tracer` | main.rs header, auto_update (6 strings), README, SECURITY, descriptions |
| `grok completions` / `name("grok")` | `tracer completions` / `name("tracer")` | completions_cmd.rs (+ zsh fix + tests) |
| `grok update` (command in msg) | `tracer update` | auto_update.rs |
| "for Grok / Grok Build sessions" (descriptions) | "for Tracer" | 4 crate Cargo.toml |
| `Grok Build` (product README) | `Tracer` product doc | README.md (full rewrite) |

## Preserved terminology (xAI/Grok retained) and why

- `User-Agent: grok-shell/<v>` to `api.x.ai` + `HEADLESS_CLIENT_TYPE="grok-shell"` — xAI server-side traffic bucketing wire contract; pending telemetry-sink ownership.
- OTel scope `ai.xai.grok_code` / event `grok_code.session_start` — xAI telemetry attribution.
- `XAI_API_KEY`, `XAI_API`, `XAI_OAUTH`, `XAI_IMAGINE`, `XAI_VIDEO` — provider auth/endpoints.
- `api.x.ai` / `wss://api.x.ai/v1/stt`, Grok model IDs, `x-grok-client-identifier` header — provider contracts.
- `authors = ["xAI"]`, `SOURCE_REV`, `LICENSE`, `THIRD-PARTY-NOTICES` — upstream authorship/provenance/legal.
- **Runtime distribution identity (preserved, unresolved):** `xai-grok-update/src/version.rs` consts `NPM_PACKAGE=@xai-official/grok`, `GH_RELEASE_REPO=xai-org-shared/grok-build`, `CLI_BASE_URL_PRIMARY=https://x.ai/cli`; `auto_update.rs` reinstall hints/manual_install_cmd. These still drive auto-update to upstream channels — no Tracer channel exists; deferred.
- npm package `@xai-official/grok` (+ platform pkgs), install host `x.ai/cli`, install scripts, HackerOne — release/distribution identity preserved (no owned Tracer scope/channel); marked unresolved, bannered in docs.
- Crate package names `xai-grok-*` and `xai_grok_*` module paths — **Phase 5 deferred** (see below).

## Phase 5 rationale (corrected)

The earlier report's claim that workspace dependency keys **must** equal package
names was overstated. Accurate conclusion:

- Cargo dependency aliasing **may** allow a local dependency key to differ from
  the actual package through the `package` field.
- However, implementing that aliasing strategy here would **still require
  updating the generated root workspace manifest** (the `[workspace.dependencies]`
  path entries).
- The **in-repository generator has not been found** (the root `Cargo.toml` is
  generated by the upstream bazel monorepo).
- **Workspace compilation cannot currently be verified** (cargo commands exceed
  the host 30s shell cap).
- Therefore Phase 5 (crate package/module rename) is **deferred, not declared
  technically impossible.** The generated root manifest was **not** mutated in
  this pass.

## Compatibility

- **CLI**: `tracer` is the configured canonical binary target (not built/run); no
  deprecated `grok` alias (no public release → no compatibility obligation).
- **Config**: app still reads/writes `~/.grok/` (Phase 6 deferred).
- **Auto-update**: runtime still points to upstream `x.ai/cli` /
  `@xai-official/grok` / `xai-org-shared/grok-build` — **no Tracer update channel
  yet**; deferred (requires channel or explicit disable decision).
- **Environment**: provider vars (`XAI_*`) unchanged; app-owned `GROK_*`→`TRACER_*`
  deferred (Phase 6).
- **Protocol/provider**: xAI wire identifiers preserved — no protocol break.
- **User-data**: no migration applied yet; planned migration is non-destructive.

## Files changed (reconciled with Git)

**Baseline before implementation was clean (`main @ 98c3b24`). The current working
tree contains a reviewable, rebrand-scoped, uncommitted diff.**

Real Git output (post-correction-pass), from `repos/grok-build`:

- `git status --short`: **20 modified (M) + 2 untracked (??)**.
- `git diff --name-status`: 20 `M` entries.
- `git diff --stat`: **20 files changed, 218 insertions(+), 131 deletions(-)**.
- `git ls-files --others --exclude-standard`: `MIGRATION.md`, `UPSTREAM.md`.

Modified (20): `CONTRIBUTING.md`, `README.md`, `SECURITY.md`,
`xai-grok-config/Cargo.toml`, `xai-grok-env/Cargo.toml`,
`xai-grok-pager-bin/Cargo.toml`, `xai-grok-pager-bin/src/main.rs`,
`xai-grok-pager/docs/user-guide/01-getting-started.md`,
`xai-grok-pager/docs/user-guide/README.md`, `xai-grok-pager/npm/grok*/README.md`
(7), `xai-grok-pager/src/completions_cmd.rs`, `xai-grok-telemetry/Cargo.toml`,
`xai-grok-update/src/auto_update.rs`, `xai-grok-version/Cargo.toml`.

New (2, untracked): `MIGRATION.md`, `UPSTREAM.md`.

(The previous report's "11 modified + 3 new" was incorrect — it counted a
`docs/` directory since moved to workspace `docs/rebrand/`; those planning
docs are outside the product repo and not in this Git diff.)

## Verification (exact commands + real outcomes)

| Command | Outcome |
|---|---|
| `cargo --version` / `rustc --version` | `1.92.0` / `1.92.0` — present, matches pin. Not a build verification. |
| `cargo metadata --no-deps --format-version 1` | **timed out (>30s)** — env-limited, not passed. |
| `cargo locate-project --workspace` | **timed out (>30s)** — env-limited. |
| `cargo check -p xai-grok-version` | **timed out (>30s)** — env-limited (workspace load). |
| `git grep` stale-brand audit (4 patterns) | executed; see stale-brand summary. |
| `git status --short` / `diff --stat` / `ls-files --others` | executed; 20 modified + 2 untracked; 218+/131-. |

All cargo timeouts are **environment verification limitations, not successes.**
No `tracer --help` / `tracer --version` was executed (binary not built).
String/TOML edits are by-inspection safe; completions change is self-consistent
but **unverified by `cargo test`**. Required external commands: `external-verification.md`.

## Stale-brand audit summary (git-aware)

`git grep` (tracked working tree; excludes `target/`/generated build output):

- **Distribution/security refs** — `SECURITY.md` (HackerOne, rewritten),
  `user-guide/01-getting-started.md` (`x.ai/cli`, bannered),
  `npm/*/README.md` (7, bannered), `scripts/install.{sh,ps1}` + `install-enterprise`
  (deferred code), `auto_update.rs`/`version.rs` runtime consts (deferred),
  `link_opener.rs`/`billing.rs`/`changelog.rs` (upstream marketing/CDN, deferred),
  `xai-grok-shell/README.md` (deferred Phase 8), `historic_bash_cmds.txt` (test fixture, keep).
- **`grok build|grok-build`** — `README`/`CONTRIBUTING`/`SECURITY` matches are
  intentional upstream attribution ("fork of Grok Build"); crate matches are
  deferred internal namespace / upstream-authored docs (Phase 5/8).
- **`xai-grok|xai_grok`** — `Cargo.lock`(189)/`Cargo.toml`(67) generated/legal
  (do not edit); `THIRD-PARTY-NOTICES`(9), `clippy.toml`(2) legal/config; crate
  sources = deferred internal namespace (Phase 5).
- **`.grok|GROK_`** — `README`(3) current config path (documented honestly);
  `xai-grok-config`/callers = deferred config/env migration (Phase 6).

Full evidence in `remaining-upstream-references.md`. Scan is evidence-based but
not per-occurrence exhaustive across ~85 crates; full reconciliation is required
external verification.

## Remaining blockers

1. **Phase 5 deferred** (not impossible) — crate rename needs generated-root
   update; no in-tree generator; compilation unverifiable.
2. **Phase 6 deferred** — `~/.grok/`→`~/.tracer/` read-old/write-new not implemented.
3. **Runtime distribution identity unresolved** — `auto_update.rs`/`version.rs`
   still auto-update from upstream `x.ai/cli`/`@xai-official/grok`/
   `xai-org-shared/grok-build`; no Tracer update channel. **Must be disabled or
   redirected before public release.**
4. **npm/install-script distribution unresolved** — install scripts + npm packages
   still reference upstream; no Tracer channel (no fake URL per boundary #8).
5. **Tracer security contact unresolved** — must be established before public release.
6. **Phase 7/8 partial** — TUI title not located; user-guide display-name sweep
   not done (only install-direction bannered).
7. **Phase 9 env-limited** — no cargo build/test/clippy/fmt run; `tracer --help`/`--version` not executed.
8. **Phase 10 partial** — scoped git grep done; full per-occurrence scan pending.

## Risk assessment

- **High**: runtime auto-update still points upstream — an independent Tracer build
  would self-update from xAI's distribution. Must be resolved before public release.
- **Medium**: Phase 5 crate rename deferred (generated-root constraint); completions
  zsh-fix rename unverified; config path migration deferred.
- **Low**: string/description/README/SECURITY/banner edits — pure text, format args
  preserved; legal attribution fully preserved.

## Recommended next step

Run `external-verification.md` on a non-30s-limited host first (`cargo check
--workspace`, `cargo test -p xai-grok-pager`, `cargo build -p xai-grok-pager-bin
--release`, then `tracer --help`/`tracer --version`). Then decide distribution
strategy (disable/redirect auto-update, Tracer channel) and implement Phase 6.

## Readiness for owner review

- The report **no longer overstates verification** (binary is "configured as",
  not "works"; status wording applied; cargo timeouts classified env-limited).
- Tracer **authored prose docs** (README, MIGRATION, SECURITY, CONTRIBUTING,
  user-guide getting-started/README, npm READMEs) **no longer direct users to an
  upstream distribution or security channel as though it were Tracer-owned** —
  upstream references are bannered/qualified or rewritten.
- **Distribution ARTIFACTS** (install scripts, `auto_update`/`version` runtime
  consts) still reference upstream channels and are **deferred**, recorded in
  `remaining-upstream-references.md`. These block public release but are code,
  not authored prose docs.

**Verdict:** ready for owner review of the rebrand identity and the corrected
report; **NOT ready for public release** — runtime auto-update/distribution and
Tracer security contact must be resolved first.
