# Tracer Rebrand — Naming Map (authoritative)

> Single source of truth for old→new identifiers. Every implementation phase MUST
> consult this map before mutating an identifier. When an occurrence is not listed
> here, classify it (see `rebrand-audit.md`) before deciding.

## Canonical Tracer identity

| Area | Value |
|---|---|
| Product | Tracer |
| CLI executable | `tracer` |
| CLI display name | Tracer |
| TUI / application title | Tracer |
| Rust package prefix | `tracer-` |
| Internal Rust crate prefix | `tracer_` |
| Config directory | `.tracer` |
| Config file prefix | `tracer` |
| User-agent identifier | `tracer` |
| Log target prefix | `tracer` |
| Documentation name | Tracer |
| Tagline | Trace intent into working software. |

Repository description (suggested): _Local-first agent execution environment for
building software with inspectable AI workflows._

## A. Renames to apply (product-owned brand surfaces)

| Old | New | Primary locations | Phase |
|---|---|---|---|
| `Grok Build` (display) | `Tracer` | README.md; `xai-grok-pager-bin/src/main.rs` (`"Grok Build (pager) - v{}"`); telemetry/config/env crate descriptions | 3 |
| binary `xai-grok-pager` | `tracer` | `xai-grok-pager-bin/Cargo.toml` `[[bin]] name` + `default-run`; npm `bin.grok`; README install/run | 4 |
| package `xai-grok-pager-bin` | `tracer-bin` | `xai-grok-pager-bin/Cargo.toml` `name`; workspace member list (generated) | 4/5 |
| npm `@xai-official/grok` | `@tracer-official/tracer` _(scope unresolved — §C)_ | `npm/grok/package.json` name/bin/optionalDependencies | 4 |
| npm `@xai-official/grok-{os}-{arch}` | `@tracer-official/tracer-{os}-{arch}` | `npm/grok-*/package.json` (6 platform pkgs) | 4 |
| npm description `Bring Grok into your terminal` | `Trace intent into working software.` | `npm/grok/package.json` | 4 |
| config dir `~/.grok` | `~/.tracer` | `xai-grok-config` `grok_home()`; tests referencing `.grok` | 6 |
| `grok_home()` | `tracer_home()` | `xai-grok-config`; callers in telemetry/debug_log/id | 5/6 |
| app-owned env `GROK_*` | `TRACER_*` | `GROK_HOME`, `GROK_CLIENT_NAME`, `GROK_DEBUG_LOG`, `GROK_LOG_FILE`, `GROK_HOOKS_LOG`, `GROK_LOG_SAMPLING`, `GROK_TEST_VERSION`, `GROK_VERSION`, `GROK_MANAGED_BY_NPM`, `GROK_MANAGED_BY_INTERNAL`, `GROK_ASKPASS`, … (Phase 6 per-occurrence) | 6 |
| config file prefix `grok` | `tracer` | managed_config.toml path component, config loader | 6 |
| product-owned crate `xai-grok-*` | `tracer-*` | ~40 crates under `crates/codegen/xai-grok-*` + `crates/common/xai-grok-compaction` | 5 |
| product-owned module `xai_grok_*` | `tracer_*` | imports workspace-wide (`xai_grok_pager`, `xai_grok_shell`, `xai_grok_config`, `xai_grok_version`, `xai_grok_tools`, `xai_grok_http`, `xai_grok_telemetry`, …) | 5 |
| internal log target `xai_grok_instrumentation` / `xai_grok_hooks` / `xai_grok_agent::plugins` | `tracer_instrumentation` / `tracer_hooks` / `tracer_agent::plugins` | `xai-grok-telemetry/src/{instrumentation,hooks_log}.rs` + tests asserting filter strings | 5/9 |
| tool name `grok_build` (+ `_concise`, `_hashline`) | `tracer_build` (+ suffixes) | `xai-grok-tools/src/implementations/grok_build*`; tool registry; snapshots | 5/9 |
| startup header `"Grok Build (pager) - v{}"` | `"Tracer - v{}"` | `xai-grok-pager-bin/src/main.rs` ~L1008 | 3/7 |
| README install `curl …x.ai/cli/install.sh` / `irm …install.ps1` | neutral placeholder (unresolved) | README.md | 8 |

## B. Preserved — do NOT change (provider / model / legal / provenance)

| Identifier | Why it stays |
|---|---|
| `XAI_API_KEY`, `XAI_API` (base url), `XAI_OAUTH`, `XAI_IMAGINE`, `XAI_VIDEO` | xAI provider auth + model endpoints |
| `api.x.ai` / `wss://api.x.ai/v1/stt` URLs | xAI-owned API endpoints |
| Grok model IDs / `grok-…` model names | xAI model terminology |
| `x-grok-client-identifier` header (name) | xAI-defined provider wire header |
| `authors = ["xAI"]` in Cargo.toml | upstream authorship — must not be replaced with false Tracer authorship |
| `SOURCE_REV` (monorepo SHA) | provenance |
| `LICENSE`, `THIRD-PARTY-NOTICES`, `THIRD_PARTY_NOTICES.md`, copyright headers | legal attribution |
| `xai-grok-tools` codex/opencode ports (THIRD_PARTY notice) | upstream attribution of ported code |
| xAI provider adapters / `xai-grok-auth` (provider auth flow) | provider integration |

## C. Decision-required (owner input before mutation)

| Item | Options | Risk if wrong |
|---|---|---|
| User-Agent value `grok-shell/<v> (os; arch)` to `api.x.ai` | (a) keep `grok-shell` for xAI traffic (server-side bucketing wire contract); (b) send `tracer-shell` and risk xAI mis-attribution | provider/protocol incompatibility |
| `HEADLESS_CLIENT_TYPE="grok-shell"` / `PAGER_CLIENT_TYPE="grok-pager"` | tied to UA decision above | provider UA |
| telemetry OTel scope `ai.xai.grok_code` + Mixpanel/Sentry sinks | keep xAI sinks (keep scope) vs Tracer-owned sinks (rename `ai.tracer.code`) | telemetry attribution; depends on sink ownership |
| npm publish scope `@xai-official` | Tracer-owned scope name — registry ownership unverified | release/distribution |
| install host `x.ai/cli/install.{sh,ps1}` | Tracer-owned host — unknown | release/distribution |
| `xai-*` non-grok common crates | rename to `tracer-*` (full namespace ownership) vs keep `xai-` as upstream infra namespace | large blast radius; not mandated by brief examples (only `xai-grok-*` cited) |
| `XAI_ROOT`, `XAI_SESSION`, `XAI_USER`, `XAI_STDERR`, `XAI_VALIDATE`, `XAI_GIX` env vars | provider vs app-owned — verify per-occurrence | could mis-rename provider vars |
| macOS MDM domain `ai.x.grok` | `ai.tracer.app` (app identity) vs keep | managed-config deployment |
| executable alias `grok` (deprecated?) | clean rename vs deprecated alias w/ migration warning | compatibility obligation unknown (no public release evidence) |

## D. Default decisions (per brief, in absence of owner input)

- Brief: "If the fork has not been publicly released and repository evidence shows no compatibility obligation, prefer a clean canonical rename." No public-release/compat obligation found → **clean rename, no `grok` alias** (unless owner says otherwise).
- For provider UA/scope: **preserve xAI-facing identifiers** until telemetry-sink ownership is confirmed; product-internal UA/log targets become `tracer`.
- For `xai-*` non-grok crates: **defer (keep)** unless owner wants full namespace ownership — they are upstream infra, not the product brand.
