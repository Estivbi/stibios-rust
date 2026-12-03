//! Integración con stibios-kit.
//!
//! El kit (<https://github.com/Estivbi/stibios-kit>) es la única fuente de verdad de la
//! configuración, los agentes y los comandos. `stibios-init` no los copia: localiza el kit
//! (ruta explícita, `STIBIOS_KIT` o caché local clonada con `git`) y ejecuta sus scripts.

use crate::fs_builder::ErrorInit;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const KIT_REPO_URL: &str = "https://github.com/Estivbi/stibios-kit.git";
/// Versión (tag) del kit que se clona si no se indica otra. Fijarla evita que un
/// cambio posterior en `main` del kit altere lo que instala esta versión de stibios-init.
/// Con `--kit-ref main` se usa siempre la última.
pub const KIT_REF_POR_DEFECTO: &str = "v0.1.0";
pub const VARIABLE_ENTORNO_KIT: &str = "STIBIOS_KIT";

#[derive(Debug, Clone)]
pub struct OpcionesKit {
    /// Carpeta de un kit ya descargado (`--kit`); tiene prioridad sobre todo lo demás.
    pub ruta: Option<PathBuf>,
    /// Rama o tag a clonar cuando no hay kit local.
    pub referencia: String,
    /// Repositorio del que clonar (permite forks y pruebas).
    pub url: String,
}

impl Default for OpcionesKit {
    fn default() -> Self {
        Self {
            ruta: None,
            referencia: KIT_REF_POR_DEFECTO.to_string(),
            url: KIT_REPO_URL.to_string(),
        }
    }
}

/// Una referencia git solo puede llevar caracteres seguros y no empezar por `-`
/// (evita que se interprete como opción de `git`).
pub fn validar_referencia(referencia: &str) -> Result<(), ErrorInit> {
    let valida = !referencia.is_empty()
        && !referencia.starts_with('-')
        && !referencia.contains("..")
        && referencia
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'));
    if valida {
        Ok(())
    } else {
        Err(ErrorInit::Kit(format!(
            "referencia del kit no válida: '{referencia}'"
        )))
    }
}

fn es_kit(dir: &Path) -> bool {
    dir.join("scripts").join("install.sh").is_file()
}

/// Carpeta de caché donde se clona una referencia del kit.
pub fn directorio_cache(referencia: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))?;
    Some(
        base.join("stibios")
            .join(format!("kit-{}", referencia.replace('/', "_"))),
    )
}

/// Comprueba que existen las herramientas que necesitan los scripts del kit.
pub fn comprobar_requisitos() -> Result<(), ErrorInit> {
    for (programa, ayuda) in [
        ("bash", "en Windows usa WSL"),
        ("git", "necesario para descargar el kit"),
    ] {
        if Command::new(programa).arg("--version").output().is_err() {
            return Err(ErrorInit::Kit(format!(
                "no se encuentra '{programa}' ({ayuda})"
            )));
        }
    }
    Ok(())
}

/// Localiza el kit: `--kit`, luego `STIBIOS_KIT`, luego la caché (clonándolo si falta).
pub fn resolver_kit(opciones: &OpcionesKit) -> Result<PathBuf, ErrorInit> {
    let explicita = opciones
        .ruta
        .clone()
        .or_else(|| std::env::var_os(VARIABLE_ENTORNO_KIT).map(PathBuf::from));
    if let Some(ruta) = explicita {
        return if es_kit(&ruta) {
            Ok(ruta)
        } else {
            Err(ErrorInit::Kit(format!(
                "'{}' no parece un stibios-kit (falta scripts/install.sh)",
                ruta.display()
            )))
        };
    }

    validar_referencia(&opciones.referencia)?;
    let destino = directorio_cache(&opciones.referencia).ok_or_else(|| {
        ErrorInit::Kit("no se pudo determinar la carpeta de caché; usa --kit <ruta>".into())
    })?;
    if es_kit(&destino) {
        return Ok(destino);
    }

    comprobar_requisitos()?;
    if let Some(padre) = destino.parent() {
        std::fs::create_dir_all(padre)?;
    }
    println!(
        "  descargando stibios-kit ({}) en {} ...",
        opciones.referencia,
        destino.display()
    );
    let estado = Command::new("git")
        .args([
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--branch",
            &opciones.referencia,
            "--",
        ])
        .arg(&opciones.url)
        .arg(&destino)
        .status()?;
    if !estado.success() || !es_kit(&destino) {
        return Err(ErrorInit::Kit(format!(
            "no se pudo descargar el kit '{}' de {}",
            opciones.referencia, opciones.url
        )));
    }
    Ok(destino)
}

/// Ejecuta un script del kit (`install.sh`, `doctor.sh`...) con `bash`.
pub fn ejecutar_script(kit: &Path, script: &str, args: &[OsString]) -> Result<(), ErrorInit> {
    comprobar_requisitos()?;
    let estado = Command::new("bash")
        .arg(kit.join("scripts").join(script))
        .args(args)
        .status()?;
    if estado.success() {
        Ok(())
    } else {
        Err(ErrorInit::ScriptFallo {
            script: script.to_string(),
            codigo: estado.code(),
        })
    }
}

/// Argumentos de `install.sh` para un proyecto.
pub fn argumentos_install(
    destino: &Path,
    modulos: Option<&str>,
    force_agents: bool,
) -> Vec<OsString> {
    let mut args = vec![destino.as_os_str().to_owned()];
    if let Some(m) = modulos {
        args.push("--modulos".into());
        args.push(m.into());
    }
    if force_agents {
        args.push("--force-agents".into());
    }
    args
}
