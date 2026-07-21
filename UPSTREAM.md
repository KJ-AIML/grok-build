# Upstream Provenance

Tracer is an **independent fork** of the upstream **Grok Build** project (the `grok`
CLI/TUI agent runtime). It is rebranded and configured as a local-first agent
execution environment, but the first-party Rust source originated upstream.

## Upstream

- **Upstream project:** Grok Build (`grok` CLI/TUI)
- **Upstream repository:** https://github.com/xai-org-shared/grok-build
- **Upstream documentation:** https://docs.x.ai/build/overview
- **Upstream license:** Apache License, Version 2.0 (see `LICENSE`)
- **Upstream security program:** https://hackerone.com/x

## Baseline

- **Monorepo source revision (`SOURCE_REV`):** `124d85bc5dc6e7805560215fcc6d5413944920e1`
- **This tree's HEAD commit:** `98c3b24` ("Synced from monorepo")

The `SOURCE_REV` file at the repository root records the full upstream monorepo
commit SHA for the version of the code present in this tree.

## What originated upstream

All first-party Rust code (the `crates/`, `prod/`, and `third_party/` trees, the
build profiles, lints, and toolchain pin) was authored upstream and synced into
this public tree. Tracer's additions are limited to: product identity (CLI/TUI
strings, binary name, documentation), configuration/application identifiers, and
migration compatibility — no new product features and no rewrite of upstream
authorship.

See `docs/rebrand/rebrand-audit.md` and `docs/rebrand/rebrand-map.md` for the
full identifier-by-identifier rebrand record, and
`docs/rebrand/remaining-upstream-references.md` for provider/protocol/legal
identifiers intentionally preserved.

## No affiliation or endorsement

**Tracer is not affiliated with, sponsored by, or endorsed by xAI.** "xAI",
"Grok", and the xAI/Grok logos and model names are the property of their
respective owners. Provider-facing wire identifiers (API endpoints, model IDs,
the `grok-shell` User-Agent and `ai.xai.grok_code` telemetry scope sent to
`api.x.ai`, the `XAI_API_KEY` environment variable, and the
`x-grok-client-identifier` header) are preserved unchanged as provider/protocol
contracts — see `docs/rebrand/remaining-upstream-references.md`.

## Legal

First-party code remains licensed under the Apache License, Version 2.0.
Third-party and vendored code remains under its original licenses — see
`THIRD-PARTY-NOTICES` and `THIRD_PARTY_NOTICES.md`. No copyright headers were
removed and no git history was rewritten.
