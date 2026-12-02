# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y [SemVer](https://semver.org/lang/es/).

## [Sin publicar]

### Añadido
- `stibios-init` instala [stibios-kit](https://github.com/Estivbi/stibios-kit): subcomandos `new`, `install` (`sync`), `doctor` (`check`) y `list`, y opciones `--modulos`, `--sin-kit`, `--kit`, `--kit-ref` y `--kit-url`.
- CI con `fmt`, `clippy`, tests, versión mínima de Rust e integración con el kit real.
- `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, plantillas de issues y PR, Dependabot y `Cargo.lock`.
- Documentación en inglés (`README.en.md`).

### Cambiado
- Versión mínima de Rust: 1.88 (`rust-version`).
- `stibios-init` ya no duplica la configuración, los agentes ni los comandos del kit.
- La versión que muestran `--version` y `list` sale de `Cargo.toml`.

## [0.2.0]

Primera versión pública de `agent-replay` y `stibios-init`.

