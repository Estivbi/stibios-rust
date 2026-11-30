// stibios-init · Plantilla SDD (Spec-Driven Development) alineada con stibios-kit (el kit aporta config, agentes y comandos)
// Hito 5: Implementación de Trait

use super::trait_plantilla::GeneradorPlantilla;
use crate::modelo::ElementoEstructura;

pub struct PlantillaSdd;

impl GeneradorPlantilla for PlantillaSdd {
    fn nombre(&self) -> &'static str {
        "SDD (Spec-Driven Development) · Stibios Kit"
    }

    fn descripcion(&self) -> &'static str {
        "Carpetas docs/specs, docs/backlog y tests; la base del kit (config, agentes, comandos) la instala stibios-kit"
    }

    fn generar_elementos(&self, nombre_proyecto: &str) -> Vec<ElementoEstructura> {
        let spec_sample = format!(
            "# Especificación SDD 001: inicialización de {nombre_proyecto}\n\n\
            ## Historia de Usuario\n\
            Como desarrollador con agente de IA,\n\
            Quiero una estructura formal de proyecto,\n\
            Para asegurar que el agente entienda el contexto sin alucinaciones.\n\n\
            ## Criterios de Aceptación (Given / When / Then)\n\
            - **Dado** un entorno limpio,\n\
            - **Cuando** se ejecuta la inicialización con stibios-kit,\n\
            - **Entonces** se crean `stibios.config.yml`, `AGENTS.md` y `docs/` listos para usar.\n"
        );

        vec![
            ElementoEstructura::carpeta("docs/backlog", "Backlog local de tickets en Markdown"),
            ElementoEstructura::carpeta("docs/specs", "Especificaciones formales SDD"),
            ElementoEstructura::archivo(
                "docs/specs/001-inicializacion.md",
                "Especificación SDD de ejemplo",
                Some(spec_sample),
            ),
            ElementoEstructura::carpeta("tests", "Suites de pruebas TDD"),
            ElementoEstructura::archivo(
                ".gitignore",
                "Configuración de exclusiones de git",
                Some("/target\nCargo.lock\n.DS_Store\n".into()),
            ),
        ]
    }
}
