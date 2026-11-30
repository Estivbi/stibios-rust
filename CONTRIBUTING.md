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
