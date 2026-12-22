# stibios-rust 🦀

[Español](README.md) · **English**

[![CI](https://github.com/Estivbi/stibios-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/Estivbi/stibios-rust/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Two command-line tools written in **Rust**:

1. **`stibios-init`**: the installer for [stibios-kit](https://github.com/Estivbi/stibios-kit), a shared base for working with AI coding tools such as Claude Code, Codex and Antigravity (SDD/TDD workflow, agents, skills, MCP). It creates a project's folders and delegates the rest to the kit's own scripts, so the kit stays the single source of truth.
2. **`agent-replay`**: an interactive terminal replayer for AI agent sessions (TUI built with Ratatui, plus a plain CLI mode) with tool filters, an event inspector and per-tool timing metrics.

> The code, identifiers and most of the in-tool messages are in Spanish. The Rust crates were written as a learning project following [aprenderust.dev](https://aprenderust.dev/hola-mundo); the milestone table in the [Spanish README](README.md) maps each Rust concept to where it is used.

## Installation

Prebuilt binaries for Linux, macOS (Apple Silicon) and Windows, with SHA-256 checksums, are attached to each [release](https://github.com/Estivbi/stibios-rust/releases). To build from source, you need Rust 1.88 or newer. `stibios-init` also needs `bash` and `git` at run time (on Windows, use WSL).

```bash
cargo install --locked --git https://github.com/Estivbi/stibios-rust --tag v0.5.0 stibios-init
cargo install --locked --git https://github.com/Estivbi/stibios-rust --tag v0.5.0 agent-replay
```

Or build from source:

```bash
git clone https://github.com/Estivbi/stibios-rust.git
cd stibios-rust
cargo test --all
```

## `stibios-init`

`stibios-init` does not copy templates from the kit. It locates the kit and runs its `install.sh` and `doctor.sh`. The kit is looked up, in order, in `--kit <path>`, in the `STIBIOS_KIT` environment variable, or in a local cache (`~/.cache/stibios/kit-<ref>`), cloning it if missing. By default it uses the kit version it was tested with (`v0.4.0`); the cache of a branch such as `main` is refreshed on every use, and with `--kit` it warns if the kit is a different version.

If you use Claude Code, open `claude` once in the project folder and accept the workspace trust dialog: without it, Claude Code does not load the hook that keeps the verifiers read-only. `stibios-init doctor` warns if trust is missing.

```bash
# New project: creates folders (docs/specs, docs/backlog, tests) and installs the kit
stibios-init new my-project --modulos ui,seguridad,devops

# Existing project: install or update the kit (alias: sync)
stibios-init install ~/projects/my-project

# Check the installation (alias: check); exits non-zero if something fails
stibios-init doctor ~/projects/my-project

# Other options
stibios-init new demo --dry-run                  # simulate, write nothing
stibios-init new demo --sin-kit                  # folders only, no kit
stibios-init new demo --kit ~/src/stibios-kit    # use an already downloaded kit
stibios-init new demo --kit-ref v0.2.0           # another kit version (default v0.4.0; "main" = latest)
stibios-init list                                # available methodologies
```

Kit modules (`--modulos`): `ui`, `seguridad` (security) and `devops`. To pick modules, add your own agents or skills, and learn what gets overwritten on update, read the kit's [customization guide](https://github.com/Estivbi/stibios-kit/blob/main/docs/CUSTOMIZE.md).

## `agent-replay`

```bash
agent-replay                                  # interactive TUI (j/k or arrows to move, q to quit)
agent-replay --no-tui                         # plain CLI output with ASCII bars and a metrics summary
agent-replay --no-tui --filtro-herramienta bash
agent-replay --no-tui --solo-errores
agent-replay --archivo session.json           # replay a recorded session (JSON)
```

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

CI runs the same checks, a build with the minimum supported Rust version, and an integration job that installs the real kit with `stibios-init` and runs its `doctor.sh`. See [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and the [CHANGELOG](CHANGELOG.md).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
