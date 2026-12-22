# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y [SemVer](https://semver.org/lang/es/).

## [Sin publicar]

## [0.5.0] - 2026-12-22

Probada con [stibios-kit v0.4.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.4.0).

### Cambiado
- `stibios-init` descarga por defecto [stibios-kit v0.4.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.4.0) (antes, `v0.3.0`): los verificadores `pr-reviewer` y `seguridad` quedan en solo lectura con un hook en Claude Code. Para que Claude Code cargue el hook, abre `claude` una vez en la carpeta del proyecto y acepta la confianza; `stibios-init doctor` avisa si no consta. Para seguir con la anterior: `--kit-ref v0.3.0`.
- README: `cargo install` fijado a `--tag v0.5.0`, y nota sobre aceptar la confianza en Claude Code.

## [0.4.0] - 2026-12-17

Probada con [stibios-kit v0.3.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.3.0).

### Cambiado
- `stibios-init` descarga por defecto [stibios-kit v0.3.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.3.0) (antes, `v0.2.0`), compatible con Claude Code, Codex y Antigravity (skills en `.agents/skills/`). Para seguir con la anterior: `--kit-ref v0.2.0`.
- Los README describen el kit como base para varias herramientas de IA, no solo Claude Code.
- La descripción de `stibios-init` en `Cargo.toml` habla de `AGENTS.md`, skills y verificadores para Claude Code, Codex y Antigravity, en vez de "comandos" de Claude Code.
- El autor de los binarios y de `Cargo.toml` usa la dirección noreply de GitHub.
- README: títulos en el estilo del español, opciones de instalación numeradas desde 1 y `cargo install` fijado a `--tag v0.4.0`.

## [0.3.0] - 2026-12-15

Probada con [stibios-kit v0.2.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.2.0).

### Cambiado
- `stibios-init` descarga por defecto [stibios-kit v0.2.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.2.0) (antes, `v0.1.0`). Para seguir con la anterior: `--kit-ref v0.1.0`.
- La CI fija la versión mínima de Rust con `toolchain: 1.88.0`, para que Dependabot no la cambie.
- `agent-replay` usa `ratatui` 0.30 y `crossterm` 0.29.
- La descripción de la metodología SDD (`Metodologia::descripcion`) habla de un agente por ticket con verificadores, como el kit v0.2.0, en vez de "agentes especializados".
- El workflow de release adjunta los binarios a la release si ya existe (por ejemplo, creada desde la web de GitHub junto con el tag) en vez de fallar.

## [0.2.0] - 2026-12-04

Primera versión pública de `agent-replay` y `stibios-init`. Probada con [stibios-kit v0.1.0](https://github.com/Estivbi/stibios-kit/releases/tag/v0.1.0).

### Añadido
- `stibios-init` instala [stibios-kit](https://github.com/Estivbi/stibios-kit): subcomandos `new`, `install` (`sync`), `doctor` (`check`) y `list`, y opciones `--modulos`, `--sin-kit`, `--kit`, `--kit-ref` y `--kit-url`.
- CI con `fmt`, `clippy`, tests, versión mínima de Rust e integración con el kit real.
- `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, plantillas de issues y PR, Dependabot y `Cargo.lock`.
- Documentación en inglés (`README.en.md`).

### Cambiado
- `stibios-init` descarga por defecto la versión fija `v0.1.0` del kit (antes, `main`). Con `--kit-ref main` se usa la última.
- La caché de una rama del kit (por ejemplo `--kit-ref main`) se actualiza en cada uso; la de una versión fija (`vX.Y.Z`) se reutiliza tal cual.
- Con `--kit` o `STIBIOS_KIT`, `stibios-init` avisa si la versión del kit no es la que tiene probada.
- En la CI, la prueba contra `main` del kit solo avisa y no bloquea las PRs.
- Versión mínima de Rust: 1.88 (`rust-version`).
- `stibios-init` ya no duplica la configuración, los agentes ni los comandos del kit.
- La versión que muestran `--version` y `list` sale de `Cargo.toml`.

[Sin publicar]: https://github.com/Estivbi/stibios-rust/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/Estivbi/stibios-rust/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Estivbi/stibios-rust/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Estivbi/stibios-rust/releases/tag/v0.3.0
[0.2.0]: https://github.com/Estivbi/stibios-rust/releases/tag/v0.2.0
