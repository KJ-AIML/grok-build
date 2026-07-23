# Tracer Rebrand — Correction & External-Verification Pass (Report)

> Written per the correction/verification-prep requirements. Full response to that
> pass. Companion to `rebrand-implementation-report.md` (corrected in this pass).

## 1. Corrected status

**"Tracer identity migration — verified low-risk surfaces complete; runtime
migration and full build verification pending."**

Applied as the top status line of `rebrand-implementation-report.md`. The binary
is described as **"Cargo binary target configured as `tracer`"** (not "produces
`target/release/tracer`" / "works"); `tracer --help`/`--version` are explicitly
marked **not executed**; identity is **not** called fully consistent (config,
TUI, user-guide, distribution, and internal crate names listed as unresolved).

## 2. Report claims changed

- "produces `target/release/tracer`" → "binary target configured as `tracer`;
  not built/run".
- "11 modified + 3 new" → **20 modified + 2 new** (reconciled with real Git;
  the old `docs/` count was stale — those docs moved to workspace
  `docs/rebrand/`).
- "clean-tree baseline preserved" → "baseline before implementation was clean;
  current working tree contains a reviewable rebrand-scoped, uncommitted diff".
- Phase 5: removed the "keys must equal package names" overstatement → cargo
  `package`-field aliasing **may** allow key≠name, but implementing here **still
  requires updating the generated root manifest**; generator not found;
  compilation unverifiable; **Phase 5 deferred, not impossible**; generated root
  **not** mutated.
- Added runtime distribution identity (`version.rs`/`auto_update.rs` consts) to
  preserved-but-unresolved.

## 3. Distribution/security corrections

- **SECURITY.md** rewritten: distinguishes (1) upstream-reproducible vs (2)
  Tracer-introduced/specific vulnerabilities; Tracer-specific reports **not**
  directed to xAI HackerOne; no private contact → stated **unresolved, must be
  established before public release**; no invented email.
- **user-guide `01-getting-started.md`** + **user-guide `README.md`**: Tracer
  distribution banner prepended (no official prebuilt/npm/auto-update; `x.ai/cli`
  commands clarified as upstream, not Tracer-owned; source-only).
- **7 npm `README.md`** files: banner prepended (`@xai-official/grok` = upstream;
  Tracer has no npm package).
- **CONTRIBUTING.md**: stale `docs/rebrand/` link fixed →
  `../../docs/rebrand/`.
- Distribution **artifacts** (install scripts, `auto_update`/`version.rs`
  runtime consts) still reference upstream — code, not prose docs; recorded as
  deferred unresolved (no fake URL per boundary #8).

## 4. Exact Git diff inventory

From `repos/grok-build` (post-correction-pass):

- `git status --short`: **20 `M` + 2 `??`** (22 lines).
- `git diff --name-status`: 20 `M`.
- `git diff --stat`: **20 files changed, 218 insertions(+), 131 deletions(-)**.
- `git ls-files --others --exclude-standard`: `MIGRATION.md`, `UPSTREAM.md`.

Modified (20): CONTRIBUTING.md, README.md, SECURITY.md,
xai-grok-config/Cargo.toml, xai-grok-env/Cargo.toml,
xai-grok-pager-bin/Cargo.toml, xai-grok-pager-bin/src/main.rs,
xai-grok-pager/docs/user-guide/01-getting-started.md,
xai-grok-pager/docs/user-guide/README.md, xai-grok-pager/npm/grok*/README.md (7),
xai-grok-pager/src/completions_cmd.rs, xai-grok-telemetry/Cargo.toml,
xai-grok-update/src/auto_update.rs, xai-grok-version/Cargo.toml.

New (2, untracked): MIGRATION.md, UPSTREAM.md.

(Rebrand planning docs live in workspace `docs/rebrand/`, outside this
repo's Git.)

## 5. Stale-brand audit summary (git-aware, `git grep`)

- **Distribution/security refs**: SECURITY (rewritten), user-guide
  getting-started (bannered), npm READMEs (bannered), install scripts +
  `auto_update`/`version.rs` runtime consts (deferred — unresolved distribution
  identity), `link_opener`/`billing`/`changelog` (upstream marketing/CDN,
  deferred), `xai-grok-shell/README.md` (deferred Phase 8),
  `historic_bash_cmds.txt` (test fixture, keep).
- **`grok build|grok-build`**: README/CONTRIBUTING/SECURITY = intentional
  upstream attribution; crate matches = deferred internal namespace (Phase 5/8).
- **`xai-grok|xai_grok`**: Cargo.lock(189)/Cargo.toml(67) generated/legal (do not
  edit); THIRD-PARTY-NOTICES(9), clippy.toml(2) legal/config; crate sources =
  deferred internal namespace (Phase 5).
- **`.grok|GROK_`**: README(3) current config (documented honestly);
  `xai-grok-config`/callers = deferred config/env (Phase 6).
- Full evidence appended to `remaining-upstream-references.md`. Not
  per-occurrence exhaustive across ~85 crates — full reconciliation is required
  external verification.

## 6. External verification checklist

Created `external-verification.md` with exact commands + Windows PowerShell
variants + expected evidence (no command pre-marked passed): `cargo metadata
--no-deps --format-version 1`; `cargo check --workspace`; `cargo test -p
xai-grok-pager`; `cargo test --workspace`; `cargo fmt --all -- --check`; `cargo
clippy --workspace --all-targets --all-features`; `cargo build -p
xai-grok-pager-bin --release`; `target/release/tracer --help`;
`target/release/tracer --version` (Windows: `.\target\release\tracer.exe ...`);
plus completion-generation and a classification guide.

## 7. Remaining blockers

1. Phase 5 deferred (generated-root constraint; no in-tree generator; unverifiable).
2. Phase 6 deferred (`~/.grok/`→`~/.tracer/` not implemented).
3. **Runtime auto-update still points upstream** (`x.ai/cli`/`@xai-official/grok`/
   `xai-org-shared/grok-build`) — must be disabled/redirected before public release.
4. npm/install-script distribution unresolved (no Tracer channel).
5. Tracer security contact unresolved.
6. Phase 7/8 partial (TUI title; user-guide display-name sweep).
7. Phase 9 env-limited (no cargo run; `tracer --help`/`--version` not executed).
8. Phase 10 partial (scoped git grep done; full per-occurrence scan pending).

## 8. Ready for owner review?

**Yes — for owner review of the rebrand identity and the corrected report.** The
report no longer overstates verification, and Tracer-authored prose docs (README,
MIGRATION, SECURITY, CONTRIBUTING, user-guide getting-started/README, npm READMEs)
no longer direct users to an upstream distribution or security channel as though
it were Tracer-owned (upstream refs are bannered/qualified or rewritten).

**Not ready for public release**: runtime distribution artifacts (install
scripts, `auto_update`/`version.rs` auto-update consts) still reference upstream
channels, and the Tracer security contact is unresolved — both must be resolved
(and external `cargo` verification run) before release. No push/commit/PR/
history-rewrite; generated root manifest untouched; no fake npm scope/domain/
email/URL added.
