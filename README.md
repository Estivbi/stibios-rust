# stibios-rust 🦀

**Español** · [English](README.en.md)

[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![CI](https://github.com/Estivbi/stibios-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/Estivbi/stibios-rust/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#licencia)

Dos herramientas de línea de comandos en **Rust** construidas de principio a fin siguiendo el programa completo de **[aprenderust.dev](https://aprenderust.dev/hola-mundo)** (Hitos 1 al 7, Lecciones 1 a 26):

1. **`agent-replay`**: Reproductor interactivo de sesiones de agentes de IA en el terminal (TUI interactiva con Ratatui + modo CLI directo, filtros funcionales por herramienta, inspector de eventos y métricas de rendimiento).
2. **`stibios-init`**: el **instalador de [stibios-kit](https://github.com/Estivbi/stibios-kit)**. Crea la estructura de un proyecto SDD/TDD y delega en los scripts del kit la configuración, los agentes, las skills y el MCP para Claude Code, Codex, Antigravity u otra herramienta que lea `AGENTS.md`, de modo que el kit es la única fuente de verdad.

---

## 🗺️ Mapa de hitos y conceptos del curso

| Hito | Lecciones | Conceptos Clave en Rust | Implementación en `agent-replay` | Implementación en `stibios-init` | Estado |
|:---:|---|---|---|---|:---:|
| **1** | **1-5** | `main`, macros (`println!`), variables, tipos primitivos, constantes, funciones y control de flujo (`if`, `for`). | Línea de tiempo base con eventos y clasificación por umbrales de tiempo. | Maqueta de rutas y constantes de versión. | ✅ Hecho |
| **2** | **6-8** | *Ownership*, préstamo (*borrowing*), referencias (`&`, `&mut`) y *slices* (`&[T]`, `&str`) sin clones. | Funciones de cálculo y métricas recibiendo `&[Evento]` y préstamos de texto. | Validador de nombres de proyecto sobre `&str` con cero asignaciones heap. | ✅ Hecho |
| **3** | **9-12** | `struct`, métodos con `impl`, `enum` con datos asociados y `Option<T>` idiomático. | `struct Evento`, `enum Herramienta` con iconos, `enum EstadoEjecucion` y `Option<String>` para detalles. | `struct ElementoEstructura`, `enum TipoElemento`, `enum Metodologia`. | ✅ Hecho |
| **4** | **13-16** | Colecciones (`Vec<T>`, `HashMap<K, V>`), `String`, manejo de errores con `Result<T, E>` y operador `?`. | Agrupación y métricas en `HashMap`, lector de sesiones JSON con `ErrorLector` personalizado. | Generación de archivos y carpetas con `std::fs` y propagación de errores con `ErrorInit`. | ✅ Hecho |
| **5** | **17-20** | Genéricos, *traits*, métodos por defecto, polimorfismo y modularización (`mod`). | Desacoplamiento en módulos (`modelo`, `lector`, `filtro`, `vista`). | `trait GeneradorPlantilla` implementado por `PlantillaSdd`, `PlantillaTdd` y `PlantillaMinimal`. | ✅ Hecho |
| **6** | **21-23** | *Closures*, iteradores avanzados (`filter`, `map`, `fold`) y *smart pointers* (`Box<dyn Trait>`). | Filtros funcionales de orden superior (`filtrar_eventos<F>`), cálculo acumulado con iteradores. | `Pipeline` de ejecución desacoplado con closures dinámicos `Box<dyn Fn>`. | ✅ Hecho |
| **7** | **24-26** | Ecosistema productivo, CLI con `clap`, TUI con `ratatui` + `crossterm`, y tests unitarios y de integración. | Interfaz TUI completa interactiva + modo CLI plano con `--no-tui` y flags de filtrado. | CLI con subcomandos `new`, `install`, `doctor`, `list` que delegan en stibios-kit, y suite con `cargo test`. | ✅ Hecho |

---

## ⚡ Instalación y ejecución rápida

### Opción 1: Binarios precompilados

Descarga el archivo de tu sistema (Linux, macOS Apple Silicon o Windows) desde la [página de Releases](https://github.com/Estivbi/stibios-rust/releases), comprueba su `.sha256` y copia `stibios-init` y `agent-replay` a un directorio de tu `PATH`.

### Opción 2: Instalar directamente con Cargo (en cualquier máquina con Rust)

```bash
# Instalar los binarios directamente desde GitHub:
cargo install --locked --git https://github.com/Estivbi/stibios-rust --tag v0.5.0 agent-replay
cargo install --locked --git https://github.com/Estivbi/stibios-rust --tag v0.5.0 stibios-init

# Ejecutar en tu terminal:
agent-replay
stibios-init --help
```

### Opción 3: Clonar y compilar localmente

```bash
# Clonar el repositorio
git clone https://github.com/Estivbi/stibios-rust.git
cd stibios-rust

# Ejecutar todos los tests
cargo test
```

### 1. Probar `agent-replay`

```bash
# Modo TUI interactivo (usa teclado: j/k o flechas para navegar eventos, q para salir)
cargo run -p agent-replay

# Modo CLI directo con barras ASCII y resumen de métricas
cargo run -p agent-replay -- --no-tui

# Filtrar solo llamadas a Bash que superen el umbral o fallaron
cargo run -p agent-replay -- --no-tui --filtro-herramienta bash
cargo run -p agent-replay -- --no-tui --solo-errores
```

#### Salida en modo CLI
```text
======================================================================
  AGENT-REPLAY · Reproductor de Sesión de Agente
======================================================================
  Agente:      Antigravity Agent (Claude Opus 4.6)
  Objetivo:    Refactorización y resolución de bug en algoritmo de enrutamiento
  Duración:    16s en sesión · 9 llamadas totales
----------------------------------------------------------------------
  Tiempo  Herramienta  Duración     Gráfico               Detalle
----------------------------------------------------------------------
  t+ 0s  📖 Read     120 ms  ✔ ■                     src/router/mod.rs
  t+ 1s  🔍 Grep     340 ms  ✔ ■■■                   fn dispatch_request
  t+ 3s  ✏️  Edit     180 ms  ✔ ■                     Añadir match para rutas dinámicas con pa…
  t+ 5s  ⚡ Bash    2450 ms  ✖ ■■■■■■■■■■■■■■■■■■■■  cargo test --test router_tests
  t+ 9s  📖 Read      95 ms  ✔ ■                     tests/router_tests.rs
  t+10s  ✏️  Edit     110 ms  ✔ ■                     Corregir prefijo normalizado en parse_se…
  t+12s  ⚡ Bash    1890 ms  ✔ ■■■■■■■■■■■■■■■       cargo test --test router_tests
  t+15s  📝 Write    150 ms  ✔ ■                     docs/ROUTING.md con especificación de en…
  t+16s  ⚡ Bash     620 ms  ✔ ■■■■■                 git status && cargo clippy
----------------------------------------------------------------------
  RESUMEN & MÉTRICAS POR HERRAMIENTA
----------------------------------------------------------------------
  ⚡ Bash    |  3 llamadas |   4960 ms acum. | prom: 1653 ms | errores: 1
  📖 Read    |  2 llamadas |    215 ms acum. | prom:  107 ms | errores: 0
  ✏️  Edit    |  2 llamadas |    290 ms acum. | prom:  145 ms | errores: 0
  🔍 Grep    |  1 llamadas |    340 ms acum. | prom:  340 ms | errores: 0
  📝 Write   |  1 llamadas |    150 ms acum. | prom:  150 ms | errores: 0
----------------------------------------------------------------------
  Total: 5955 ms (5.96s) de cómputo en herramientas | Errores: 1
```

---

### 2. Usar `stibios-init` con stibios-kit

`stibios-init` no copia plantillas del kit: localiza el kit y ejecuta su `install.sh` / `doctor.sh`.
Requiere `bash` y `git` (en Windows, usa WSL). El kit se busca, por orden, en `--kit <ruta>`, en la
variable `STIBIOS_KIT` o en una caché local (`~/.cache/stibios/kit-<ref>`), clonándolo si falta.
Por defecto usa la versión del kit con la que se probó (`v0.4.0`); la caché de una rama como `main` se
actualiza en cada uso, y con `--kit` avisa si el kit es de otra versión.

Si usas Claude Code, abre `claude` una vez en la carpeta del proyecto y acepta la confianza: sin ella,
Claude Code no carga el hook que deja en solo lectura a los verificadores. `stibios-init doctor` avisa si no consta.

```bash
# Proyecto nuevo: crea carpetas (docs/specs, docs/backlog, tests) e instala el kit
stibios-init new mi-proyecto --modulos ui,seguridad,devops

# Proyecto que ya existe: instala o actualiza el kit (alias: sync)
stibios-init install ~/proyectos/mi-proyecto

# Comprobar la instalación (alias: check); sale con error si algo falla
stibios-init doctor ~/proyectos/mi-proyecto

# Otras opciones
stibios-init new demo --dry-run                  # simula sin escribir
stibios-init new demo --sin-kit                  # solo las carpetas, sin kit
stibios-init new demo --kit ~/src/stibios-kit    # usa un kit ya descargado
stibios-init new demo --kit-ref v0.2.0           # otra versión del kit (por defecto v0.4.0; "main" = la última)
stibios-init list                                # metodologías disponibles
```

---

## 🧪 Pruebas automatizadas

El CI ejecuta `cargo fmt`, `clippy`, los tests, una compilación con la versión mínima de Rust y una prueba de integración que instala el kit real y le pasa `doctor.sh`.

```bash
$ cargo test --all
```

---

## 👩‍💻 Autora

Desarrollado con ❤️ por **Carolina** ([@Estivbi](https://github.com/Estivbi)) como proyecto integrador y pedagógico de aprendizaje de Rust.

## Licencia

Doble licencia, a tu elección: [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE).

## Relación con stibios-kit

[stibios-kit](https://github.com/Estivbi/stibios-kit) define la base (flujo SDD/TDD, agentes, skills, MCP) para Claude Code, Codex, Antigravity u otra herramienta que lea `AGENTS.md`. Este repo aporta su instalador multiplataforma; los cambios en la base se hacen en el kit.
