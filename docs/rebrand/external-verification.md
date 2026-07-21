# External Verification Checklist

> Run these outside the 30-second-limited host. Do **not** pre-mark any command
> as passed — record the real output and classify pass/fail. All commands run
> from the `repos/grok-build` directory unless noted. Toolchain is pinned by
> `rust-toolchain.toml` (stable 1.92.0).

## 1. Workspace manifest validity

```sh
cargo metadata --no-deps --format-version 1
```
- **Expected:** valid JSON; `workspace_members` lists all member crates; exit 0.
- **If it fails:** the generated root `Cargo.toml` or a per-crate manifest is
  malformed — do not proceed to build.

PowerShell:
```powershell
cargo metadata --no-deps --format-version 1 | Out-File metadata.json
```

## 2. Workspace compile

```sh
cargo check --workspace
```
- **Expected:** `Finished` with no errors (warnings OK). Exit 0.
- **Classify any failure** as: introduced-by-rebrand / pre-existing / toolchain /
  external-dependency.

PowerShell:
```powershell
cargo check --workspace
```

## 3. Completions rename test (rebrand-introduced)

```sh
cargo test -p xai-grok-pager
```
- **Expected:** the `completions_cmd` zsh tests pass with the renamed `tracer`
  tokens (`_tracer_commands`, `tracer-command-$line[1]`, `tracer-worktree-command-…`).
- **If the zsh fix test fails:** the `fix_zsh_root_prompt_positional` patterns no
  longer match the renamed generator output — reconcile the literal strings.

PowerShell:
```powershell
cargo test -p xai-grok-pager
```

## 4. Full workspace tests

```sh
cargo test --workspace
```
- **Expected:** exit 0 (or pre-existing failures documented).
- **Classify** each failure (introduced-by-rebrand vs pre-existing).

PowerShell:
```powershell
cargo test --workspace
```

## 5. Formatting

```sh
cargo fmt --all -- --check
```
- **Expected:** exit 0 (no diff). If it reports changes, run `cargo fmt --all` and
  re-check — but review the diff to ensure it is rebrand-scoped only.

PowerShell:
```powershell
cargo fmt --all -- --check
```

## 6. Lints

```sh
cargo clippy --workspace --all-targets --all-features
```
- **Expected:** no new warnings vs baseline. The `clippy.toml` lint reason still
  references `xai_grok_tools::util::fs` (Phase 5 not applied) — that is expected
  and not a rebrand regression.

PowerShell:
```powershell
cargo clippy --workspace --all-targets --all-features
```

## 7. Release build

```sh
cargo build -p xai-grok-pager-bin --release
```
- **Expected:** `target/release/tracer` artifact is produced (binary target name
  is `tracer`). Exit 0.
- **Note:** macOS/Linux supported; Windows best-effort per upstream README.

PowerShell:
```powershell
cargo build -p xai-grok-pager-bin --release
```

## 8. CLI identity (requires successful build)

```sh
./target/release/tracer --help
./target/release/tracer --version
```
- **Expected:** `--help` shows the Tracer command/identity; `--version` prints
  `Tracer - v<version>…` (startup header is `Tracer - v{}`).
- **Do not claim these pass until actually executed successfully.**

PowerShell (Windows; binary has `.exe`):
```powershell
.\target\release\tracer.exe --help
.\target\release\tracer.exe --version
```

## 9. Shell-completion generation (rebrand-introduced)

```sh
./target/release/tracer completions bash
./target/release/tracer completions zsh
```
- **Expected:** completion scripts target the `tracer` command name.

PowerShell:
```powershell
.\target\release\tracer.exe completions powershell
```

## 10. Config-path migration (Phase 6 — not yet implemented; skip until done)

Once Phase 6 is implemented, verify:
- New writes go to `~/.tracer/`; old `~/.grok/` is read when new is absent.
- Migration is idempotent; never overwrites newer data.

## Classification guide

For every command, record:
- command + exit code,
- key output lines,
- classification: **pass** / **introduced-by-rebrand** / **pre-existing** /
  **toolchain limitation** / **external-dependency limitation**.
