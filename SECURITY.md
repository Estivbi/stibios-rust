# Seguridad

*English summary below.*

## Cómo reportar una vulnerabilidad

No abras un issue público. Usa los avisos de seguridad privados de GitHub:
<https://github.com/Estivbi/stibios-rust/security/advisories/new>

Incluye qué has encontrado, cómo reproducirlo y su impacto. Responderemos lo antes posible y, una vez corregido, lo anotaremos en el [CHANGELOG](CHANGELOG.md).

## Qué consideramos en alcance

- `stibios-init`: ejecuta `bash` y `git` para descargar y lanzar los scripts de [stibios-kit](https://github.com/Estivbi/stibios-kit). Son relevantes los fallos que permitan ejecutar comandos a partir de argumentos (`--kit-ref`, `--kit-url`, nombres de proyecto) o escribir fuera de la carpeta del proyecto.
- `agent-replay`: lectura de archivos JSON de sesión no confiables (pánicos, consumo descontrolado de memoria).

## Qué debes saber al usarlo

- `stibios-init` descarga el kit con `git clone` de la URL indicada (por defecto, el repositorio oficial) y ejecuta sus scripts: usa `--kit-url` y `--kit` solo con repositorios en los que confíes.
- El kit se guarda en `~/.cache/stibios/` (o `$XDG_CACHE_HOME`).
- Ninguna de las herramientas guarda ni envía secretos.

## Versiones soportadas

Solo la última versión publicada recibe correcciones.

---

## Security policy (English)

**Reporting:** do not open a public issue. Use GitHub's private advisories: <https://github.com/Estivbi/stibios-rust/security/advisories/new>. Include what you found, how to reproduce it and its impact.

**In scope:** `stibios-init` (it runs `bash` and `git` to fetch and execute [stibios-kit](https://github.com/Estivbi/stibios-kit) scripts: command execution through arguments, or writes outside the project folder) and `agent-replay` (untrusted session JSON: panics, unbounded memory use).

**Good to know:** only use `--kit` / `--kit-url` with repositories you trust; the kit is cached in `~/.cache/stibios/` (or `$XDG_CACHE_HOME`); neither tool stores or sends secrets. Only the latest release receives fixes.
