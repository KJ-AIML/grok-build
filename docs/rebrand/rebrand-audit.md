# Tracer Rebrand — Audit (Phase 1)

> Evidence-based inventory of every major old identifier in the `grok-build` fork,
> with semantic classification, change decision, replacement, compatibility risk,
> migration requirement, and verification method. Authoritative old→new mapping
> lives in `rebrand-map.md`; this file is the rationale.

Scope: `repos/grok-build` (Rust/Cargo workspace, ~85 member crates), branch `main`,
HEAD `98c3b24 Synced from monorepo`, `SOURCE_REV = 124d85bc…`. Clean tree at task
start. Cross-platform required (Windows host; repo notes Linux-only toolchain
targets — Windows builds best-effort upstream).

## Methodology

- Read repo instructions: root `README.md`, `CONTRIBUTING.md`, `LICENSE`, `SECURITY.md`,
  `rust-toolchain.toml`, root `Cargo.toml` (generated workspace manifest).
- Non-mutating verification (profile): `cargo metadata --no-deps` — **exceeded the
  host 30s shell-command cap** (env/tooling limitation, not a repo defect).
  `cargo locate-project --workspace` likewise exceeded the cap. Toolchain present:
  `cargo 1.92.0`, `rustc 1.92.0` (matches `rust-toolchain.toml` pin 1.92.0).
  Workspace structure verified by direct manifest reads + directory enumeration.
- Case-insensitive scans for `grok`, `xai`, `.grok`, `xai_grok`, `GROK_*`, `XAI_*`,
  user-agent/client-identifier, and crate directory names.
- Full-repo `Select-String` line scans also exceeded the 30s cap; targeted scoped
  scans succeeded. Per-occurrence enumeration is delegated to the implementation
  phases (the map above governs each mutation).

## Classification key

1 = product branding · 2 = provider/model terminology · 3 = internal namespace ·
4 = compatibility surface · 5 = legal/upstream attribution · 6 = historical docs ·
7 = test fixture/snapshot.

## Surface: CLI / binary / package identity

| Identifier | Location (evidence) | Class | Change? | Replacement | Compat risk | Migration | Verify |
|---|---|---|---|---|---|---|---|
| `[[bin]] name = "xai-grok-pager"` | `crates/codegen/xai-grok-pager-bin/Cargo.toml:15` | 1 | yes | `tracer` | low (no public release) | update bin target + `default-run`; update process-spawn/self-update exec discovery | `cargo build -p tracer-bin` → `tracer --help` |
| `default-run = "xai-grok-pager"` | `xai-grok-pager-bin/Cargo.toml:7` | 3 | yes | `tracer` | low | with bin rename | build run |
| `name = "xai-grok-pager-bin"` (package) | `xai-grok-pager-bin/Cargo.toml:2` | 3 | yes | `tracer-bin` | low | workspace member (generated) + dep refs | `cargo metadata` |
| `"Grok Build (pager) - v{}"` startup header | `xai-grok-pager-bin/src/main.rs:~1008` | 1 | yes | `Tracer - v{}` | none | string edit | `tracer` non-interactive run |
| `PAGER_CLIENT_TYPE="grok-pager"` / `HEADLESS_CLIENT_TYPE="grok-shell"` | `crates/codegen/xai-grok-pager/src/client_identity.rs:1-2` | 1/4 | decision | `tracer-pager`/`tracer-shell` (see UA) | **provider UA wire contract** | gate on §C UA decision | `tracer --version` UA shape; xAI traffic test |
| `PAGER_CLIENT_VERSION` | `client_identity.rs:4` | 3 | keep symbol name (value derives from version crate) | — | none | — | build |
| `authors = ["xAI"]` | `xai-grok-pager-bin/Cargo.toml:6`, `xai-grok-telemetry/Cargo.toml` | 5 | **no** | keep (upstream authorship) | legal | — | diff review |
| `xai-grok-shell` bin `chat-history-downgrade` | `xai-grok-shell/Cargo.toml:220-222` | 3 | unrelated to brand | keep | — | — | build |

## Surface: Rust crates + internal namespaces

| Identifier | Location (evidence) | Class | Change? | Replacement | Compat risk | Migration | Verify |
|---|---|---|---|---|---|---|---|
| ~40 `xai-grok-*` crates | `crates/codegen/xai-grok-*`, `crates/common/xai-grok-compaction` (dir listing) | 1/3 | yes | `tracer-*` | medium (workspace-wide dep graph) | per-crate `Cargo.toml` `name=` + `[dependencies]`; `src` imports `xai_grok_*`→`tracer_*`; build scripts; features; tests; examples | `cargo check --workspace`; grep stale `xai_grok` |
| `xai_grok_*` module paths | imports across workspace (main.rs L32-47; telemetry; shell; etc.) | 3 | yes | `tracer_*` | medium | coordinated batch rename (use `cargo fix`/sed + `cargo check` loop) | `cargo check --workspace` |
| `xai-*` non-grok common crates | `crates/common/*`, `crates/codegen/xai-{file-utils,fsnotify,gix-status,…}` | 3 | **decision** (default keep) | `tracer-*` if owner wants full namespace | large blast radius | defer unless owner | grep; owner sign-off |
| root `Cargo.toml` members/deps/lints/profiles | `Cargo.toml` (README: GENERATED) | 3 | via generator only | — | high if hand-edited (overwritten on sync) | **identify generator before editing**; edit per-crate manifests | `cargo metadata`; generator run |
| `clippy.toml` `xai_grok_tools::util::fs` reason | `clippy.toml:27` | 3 | yes (with crate rename) | `tracer_tools::util::fs` | low | update lint reason text | `cargo clippy` |

## Surface: configuration + environment + user-data paths

| Identifier | Location (evidence) | Class | Change? | Replacement | Compat risk | Migration | Verify |
|---|---|---|---|---|---|---|---|
| `grok_home()` → `~/.grok` | `xai-grok-config`; callers `xai-grok-telemetry/src/{id,debug_log,hooks_log}.rs` | 1/3 | yes | `tracer_home()` → `~/.tracer` | **user-data loss** if naive | read-old/write-new: read `~/.grok`, write `~/.tracer`, never overwrite newer; idempotent; one-time migrate + fallback read | migration test (temp HOME); idempotent re-run |
| `~/.grok/{config,logs,debug,hooks,plugins,disabled-hooks}` | tests `xai-grok-shell/tests/test_debug_logging.rs`, `test_built_binary_e2e.rs` (`grok_dir()`, `GROK_HOME`) | 1/7 | yes | `~/.tracer/…` | medium (fixtures) | update path builder + fixtures | config-path tests |
| `GROK_HOME` env | `test_built_binary_e2e.rs:1302` | 1 | yes | `TRACER_HOME` | low | deprecation: accept old, warn, write new | env-compat test |
| app-owned `GROK_*` env vars | `xai-grok-version` (`GROK_TEST_VERSION`,`GROK_VERSION`), `xai-grok-telemetry` (`GROK_HOOKS_LOG`,`GROK_DEBUG_LOG`,`GROK_LOG_FILE`,`GROK_LOG_SAMPLING`), `xai-grok-update` (`GROK_MANAGED_BY_NPM`,`GROK_MANAGED_BY_INTERNAL`), http (`GROK_CLIENT_NAME`) | 1/3 | yes | `TRACER_*` | low–medium | rename + optional old-name deprecation warning for install-detection vars | env tests |
| `XAI_API_KEY` / `XAI_API` / `XAI_OAUTH` / `XAI_IMAGINE` / `XAI_VIDEO` | provider envs | 2 | **no** | keep | — | — | provider test |
| `XAI_ROOT`,`XAI_SESSION`,`XAI_USER`,`XAI_STDERR`,`XAI_VALIDATE`,`XAI_GIX` | ambiguous prefix | 1/2 | **decision** | verify per-occurrence | could mis-rename provider | classify each before rename | grep + classify |
| macOS MDM domain `ai.x.grok` | `xai-grok-config/Cargo.toml:27` comment | 1 | decision | `ai.tracer.app` | managed-deploy | gate on owner | managed-config test |

## Surface: telemetry + HTTP identity

| Identifier | Location (evidence) | Class | Change? | Replacement | Compat risk | Migration | Verify |
|---|---|---|---|---|---|---|---|
| OTel scope `ai.xai.grok_code`; event `grok_code.session_start` | `xai-grok-telemetry/tests/external_otlp*.rs:132,114` | 1/4 | **decision** | `ai.tracer.code` | telemetry attribution (xAI sinks) | gate on sink ownership | OTLP gate test |
| log targets `xai_grok_instrumentation`,`xai_grok_hooks`,`xai_grok_agent::plugins` | `xai-grok-telemetry/src/{instrumentation,hooks_log}.rs` | 3 | yes | `tracer_*` | low (local logs) | update consts + EnvFilter strings + tests | log filter test |
| `User-Agent` product `grok-shell` | `xai-grok-http/src/lib.rs:181,194`; `client_identity.rs` UA | 1/4 | **decision** | `tracer-shell` for product; keep `grok-shell` for xAI? | **provider UA bucketing** | gate on §C | UA shape test (pinned) |
| header `x-grok-client-identifier` (name) | `xai-grok-voice/src/stt/streaming.rs:307` | 2/4 | **no** (provider header) | keep | — | — | voice STT test |
| `x-grok-client-identifier` value `grok-shell` | `streaming.rs:307` | 1/4 | decision (with UA) | — | provider | gate | STT test |

## Surface: distribution (npm) + install + docs

| Identifier | Location (evidence) | Class | Change? | Replacement | Compat risk | Migration | Verify |
|---|---|---|---|---|---|---|---|
| npm pkg `@xai-official/grok` (+6 platform) | `xai-grok-pager/npm/{grok,grok-*}/package.json` | 1 | yes | `@tracer-official/tracer` (scope unresolved) | release/distribution | update name/bin/optionalDependencies; scope owner unverified | `npm pack` dry-run |
| npm `bin.grok` | `npm/grok/package.json:6-8` | 1 | yes | `tracer` | low | with bin rename | npm bin resolve |
| npm desc `Bring Grok into your terminal` | `npm/grok/package.json:4` | 1 | yes | tagline/positioning | none | edit | — |
| install `curl …x.ai/cli/install.sh`, `irm …install.ps1`, `grok --version` | `README.md:45-49,77-78` | 1/6 | yes | `tracer --version`; install host = neutral placeholder (unresolved) | none | rewrite; mark placeholder | docs commands executable |
| `x.ai/cli`, `docs.x.ai/build`, `x.ai/build/changelog` URLs | `README.md` | 2/6 | decision | keep (upstream provider docs) vs Tracer docs host | none | keep upstream refs; add Tracer refs where own | — |
| README title/logo `Grok Build (grok)`, SpaceXAI logo | `README.md:1-37` | 1 | yes | `Tracer`; remove xAI logo as Tracer branding | legal (logo) | rewrite header; do NOT use xAI logo as Tracer | render check |
| user-guide headings `Grok Build` | `crates/codegen/xai-grok-pager/docs/user-guide/*` | 1 | yes | `Tracer` | none | heading rename | doc grep |
| tool name `grok_build` (+concise/hashline) | `xai-grok-tools/src/implementations/grok_build*` | 1 | yes | `tracer_build` (+suffixes) | medium (registry/snapshots) | rename dir + registry + snapshots | tool tests |
| snapshots/fixtures asserting `grok`/`.grok` | e.g. `notification_serde.rs:161,165` (`.grok/plan.md`) | 7 | yes (if path renamed) | `.tracer/plan.md` | low | update fixtures with migration | snapshot tests |

## Surface: legal / provenance (Phase 2)

| Identifier | Location | Class | Change? | Replacement | Migration | Verify |
|---|---|---|---|---|---|---|
| `LICENSE` (Apache-2.0) | root | 5 | **no** | keep | — | diff: unchanged |
| `THIRD-PARTY-NOTICES`, `THIRD_PARTY_NOTICES.md` | root, `xai-grok-tools` | 5 | **no** | keep | — | unchanged |
| `SOURCE_REV` monorepo SHA | root | 5 | **no** | keep | — | unchanged |
| `CONTRIBUTING.md` (no external PRs) | root | 5/6 | keep; add Tracer note | append Tracer-fork note | — | review |
| `UPSTREAM.md` (new) | root (Phase 2) | 5 | create | — | new doc | present |

## Risk summary

- **High**: provider UA (`grok-shell`) + OTel scope (`ai.xai.grok_code`) — xAI
  server-side bucketing/telemetry; renaming risks provider attribution loss.
  Default: preserve until sink ownership confirmed.
- **High**: workspace-wide crate/module rename (`xai-grok-*`→`tracer-*`,
  `xai_grok_*`→`tracer_*`) — large dep-graph blast radius; must be coordinated +
  verified with `cargo check --workspace`. Root `Cargo.toml` is GENERATED —
  generator must be found before touching members.
- **Medium**: config path migration (`~/.grok`→`~/.tracer`) — user-data loss if
  naive; requires read-old/write-new + idempotent migration + tests.
- **Medium**: npm scope rename — blocked on registry ownership; release/distribution.
- **Low**: README/headers/strings/npm description — pure text; low risk.

## Open questions for owner (blocking some mutations)

1. Telemetry sinks: does Tracer keep xAI Mixpanel/Sentry/OTLP, or run its own?
   (decides scope `ai.xai.grok_code` + UA `grok-shell`).
2. npm publish scope name + install host (release/distribution).
3. Rename `xai-*` non-grok common crates to `tracer-*`, or keep as upstream infra?
4. macOS MDM domain `ai.x.grok` → `ai.tracer.app`?
5. Keep a deprecated `grok` executable alias, or clean rename only?

## Verification method (Phase 1, this audit)

- Toolchain: `cargo/rustc 1.92.0` present (matches pin). OK
- Documented `cargo metadata --no-deps`: attempted; exceeded host 30s shell cap
  (env-limited). Deferred to Phase 9 with a longer-running path.
- Structure: verified via root `Cargo.toml` member list + per-crate `Cargo.toml`
  reads + directory enumeration. OK
- No source mutations performed in Phase 1 (per brief: map before mutations). OK
