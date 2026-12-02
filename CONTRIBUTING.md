# Contribuir a stibios-rust

¡Gracias por colaborar! Este repositorio contiene `agent-replay` y `stibios-init` (el instalador de [stibios-kit](https://github.com/Estivbi/stibios-kit)).

## Antes de abrir una PR

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all
```

- Los cambios en la configuración, agentes o comandos que se instalan van en **stibios-kit**, no aquí: `stibios-init` solo localiza el kit y ejecuta sus scripts.
- Los tests que tocan el kit usan un kit falso para no depender de la red; la prueba real está en el job `integracion-kit` del CI.
- Commits con mensajes convencionales (`feat:`, `fix:`, `docs:`, `chore:`).
- Al contribuir aceptas que tu aportación se licencie como MIT OR Apache-2.0.

---

## Contributing (English)

Thanks for helping! Before opening a PR run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` and `cargo test --all`. Changes to the configuration, agents or commands that get installed belong in [stibios-kit](https://github.com/Estivbi/stibios-kit): `stibios-init` only locates the kit and runs its scripts. Tests that touch the kit use a fake kit so they do not need the network; the real check is the `integracion-kit` CI job. Use conventional commits (`feat:`, `fix:`, `docs:`, `chore:`). By contributing you agree that your work is licensed under MIT OR Apache-2.0. Issues and PRs may be written in Spanish or English.
