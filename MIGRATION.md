# Migration Guide

Tracer is an independent fork of the upstream **Grok Build** project. This
document tracks user-facing changes when moving from the upstream-branded build
to Tracer. See [`docs/rebrand/rebrand-map.md`](docs/rebrand/rebrand-map.md) for
the full identifier map and [`UPSTREAM.md`](UPSTREAM.md) for provenance.

## Executable

| Old | New |
|---|---|
| `grok` (artifact `xai-grok-pager`) | `tracer` |

- Clean rename — **no deprecated `grok` alias** is retained (no public release
  of Tracer exists, so there is no compatibility obligation).
- Update scripts, aliases, and muscle memory to call `tracer`.

## Shell completions

- Regenerate with `tracer completions <shell>`. The emitted scripts now target
  the `tracer` command name.

## Configuration (planned — not yet applied)

| Current | Target |
|---|---|
| `~/.grok/` (upstream default) | `~/.tracer/` |

- **Strategy:** read-old/write-new — Tracer writes to `~/.tracer/`; reads
  `~/.grok/` when `~/.tracer/` is absent; never overwrites newer data; idempotent.
- **Status:** deferred (Phase 6) pending verified implementation. Until applied,
  Tracer continues to read/write `~/.grok/`. See
  [`docs/rebrand/rebrand-map.md`](docs/rebrand/rebrand-map.md) §A.

## Environment variables

- **Provider variables (unchanged):** `XAI_API_KEY`, `XAI_API`, `XAI_OAUTH`,
  `XAI_IMAGINE`, `XAI_VIDEO`, and Grok model IDs remain as provider contracts.
- **App-owned variables `GROK_*` → `TRACER_*`** (e.g. `GROK_HOME`, `GROK_CLIENT_NAME`,
  `GROK_DEBUG_LOG`, `GROK_MANAGED_BY_NPM`): deferred with the config/crate
  migration. A deprecation warning for the old names may be added when renamed.

## Package / crate names

- **Product-owned crates `xai-grok-*` → `tracer-*`: deferred.** The root
  `Cargo.toml` is generated (upstream bazel monorepo; no generator in this tree),
  and its `[workspace.dependencies]` entries require the key to equal the package
  name, so a package rename would require editing the generated root manifest —
  which is forbidden until a generator is available. Package names retain the
  `xai-grok-*` prefix for now; the executable and all user-facing identity are
  already `tracer`.
- **`xai-*` non-grok common crates:** unchanged (upstream reusable infrastructure
  namespace).

## Known compatibility notes

- No public Tracer release exists; no compatibility alias is retained.
- Provider-facing wire identifiers (User-Agent `grok-shell`, OTel scope
  `ai.xai.grok_code`, `x-grok-client-identifier` header, xAI endpoints) are
  preserved — see
  [`docs/rebrand/remaining-upstream-references.md`](docs/rebrand/remaining-upstream-references.md).
