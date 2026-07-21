# Tracer

**Trace intent into working software.**

Tracer is a local-first agent execution environment for planning, running,
inspecting, and controlling AI-assisted software development workflows. It runs
as a full-screen terminal UI, headlessly for scripting/CI, and embedded in
editors via the Agent Client Protocol (ACP).

Tracer is an independent fork of the upstream **Grok Build** project. See
[`UPSTREAM.md`](UPSTREAM.md) for full provenance. **xAI** is supported as a
model provider; Tracer is not affiliated with, sponsored by, or endorsed by xAI.

> **Distribution status (unresolved):** a Tracer-owned install host and package
> registry are not yet established. Where a Tracer distribution URL is unknown it
> is marked _unresolved_ rather than invented. Building from source is the
> supported path for this fork.

## What Tracer does

- Interactive terminal UI for agentic coding sessions
- Headless / scripted execution for CI
- Editor embedding via ACP
- Tool execution: file editing, search, shell, web search
- Session history and memory
- Skills, plugins, hooks, and MCP server support
- Configuration management

These capabilities are present in this repository; see the source under `crates/`.

## Installation

_Build from source_ is the supported path (Tracer install host _unresolved_).

Requirements:

- **Rust** — toolchain pinned by [`rust-toolchain.toml`](rust-toolchain.toml)
  (stable 1.92.0); `rustup` installs it automatically on first build.
- **[DotSlash](https://dotslash-cli.com)** — required so hermetic tools under
  [`bin/`](bin/) (notably [`bin/protoc`](bin/protoc)) can download and run.
- **protoc** — proto codegen resolves [`bin/protoc`](bin/protoc) via DotSlash,
  or falls back to a `protoc` on `PATH` / `$PROTOC`.
- macOS and Linux are supported build hosts; Windows builds are best-effort.

```sh
cargo run   -p xai-grok-pager-bin              # build + launch the TUI
cargo build -p xai-grok-pager-bin --release    # release binary: target/release/tracer
cargo check -p xai-grok-pager-bin              # fast validation
```

The release artifact is `target/release/tracer` — the canonical executable.

## Quick start

```sh
cargo run -p xai-grok-pager-bin   # launch the TUI
# after a release build:
./target/release/tracer --version
./target/release/tracer --help
```

On first launch, Tracer opens a browser to authenticate with the configured
model provider.

## CLI usage

```sh
tracer                  # interactive TUI
tracer agent            # headless agent
tracer agent --stdio    # ACP stdio agent (for editor embedding)
tracer --version
tracer --help
tracer completions <shell>   # emit shell completions (bash/zsh/fish/...)
```

## Configuration

Tracer currently reads configuration from `~/.grok/` (config, logs, debug,
hooks, plugins) — the upstream default. A read-old/write-new migration to
`~/.tracer/` is planned; see [`MIGRATION.md`](MIGRATION.md).

Provider credentials use **provider-specific** environment variables (for
example `XAI_API_KEY` for the xAI provider) and are intentionally not renamed.

## Supported providers

- **xAI** — Grok models via `api.x.ai`. Provider-facing wire identifiers
  (`XAI_API_KEY`, Grok model IDs, the `grok-shell` User-Agent, the
  `x-grok-client-identifier` header, the `ai.xai.grok_code` telemetry scope)
  are preserved as provider/protocol contracts — see
  [`docs/rebrand/remaining-upstream-references.md`](docs/rebrand/remaining-upstream-references.md).

OpenAI-compatible providers are also configurable.

## Skills, plugins, MCP, subagents

Tracer supports skills, plugins, hooks, MCP servers, and subagents. The user
guide ships under
[`crates/codegen/xai-grok-pager/docs/user-guide/`](crates/codegen/xai-grok-pager/docs/user-guide/).

## Development

```sh
cargo check  -p <crate>        # always target specific crates; full-workspace builds are slow
cargo test   -p <crate>
cargo clippy -p <crate>
cargo fmt    --all
```

The root `Cargo.toml` is **generated** — edit per-crate `Cargo.toml` files.
Crate package names currently retain the upstream `xai-grok-*` prefix pending a
generator-driven workspace migration; see [`docs/rebrand/`](docs/rebrand/).

## Architecture

| Path | Contents |
|---|---|
| `crates/codegen/xai-grok-pager-bin` | Composition-root binary (`tracer`) |
| `crates/codegen/xai-grok-pager` | The TUI: scrollback, prompt, modals, rendering |
| `crates/codegen/xai-grok-shell` | Agent runtime + leader/stdio/headless entry points |
| `crates/codegen/xai-grok-tools` | Tool implementations (terminal, file edit, search, ...) |
| `crates/codegen/xai-grok-workspace` | Host filesystem, VCS, execution, checkpoints |
| `crates/common/`, `crates/build/`, `prod/mc/` | Shared leaf crates |
| `third_party/` | Vendored upstream source |

## Migration from the upstream-branded build

See [`MIGRATION.md`](MIGRATION.md). In summary:

- Executable: `grok` → `tracer` (no deprecated alias).
- Config: `~/.grok/` → `~/.tracer/` (read-old/write-new; planned).
- Provider env vars (`XAI_API_KEY`, …) unchanged.

## Upstream attribution

Tracer is an independent fork of Grok Build. First-party code is licensed under
the Apache License, Version 2.0. See [`UPSTREAM.md`](UPSTREAM.md),
[`LICENSE`](LICENSE), [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES), and
[`docs/rebrand/`](docs/rebrand/). "xAI" and "Grok" are the property of their
respective owners.

## License

First-party code: Apache License, Version 2.0. Third-party and vendored code
retains its original licenses — see [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES).
