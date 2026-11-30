//! stibios-init: Generador CLI de scaffolding para proyectos con metodología SDD/TDD y agentes.
//!
//! Instala la base de [stibios-kit](https://github.com/Estivbi/stibios-kit) en proyectos nuevos
//! o existentes delegando en sus scripts (módulo [`kit`]).
//!
//! Implementación de los Hitos 1 al 7 del curso aprenderust.dev (Lecciones 1 a 26).

pub mod fs_builder;
pub mod kit;
pub mod modelo;
pub mod pipeline;
pub mod plantilla;
pub mod validador;

pub use fs_builder::{construir_estructura, ErrorInit};
pub use modelo::{
    ConfiguracionProyecto, ElementoEstructura, Metodologia, TipoElemento, VERSION_STIBIOS_INIT,
};
pub use pipeline::{ContextoEjecucion, Pipeline};
pub use plantilla::{obtener_plantilla, GeneradorPlantilla};
pub use validador::validar_nombre_proyecto;
