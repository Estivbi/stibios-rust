// stibios-init · CLI Principal con Clap
// Hito 7 (Lecciones 24-26): Clap CLI moderno, subcomandos y manejo global de errores
//
// stibios-init es el instalador de stibios-kit: crea la estructura del proyecto y delega la
// base (config, agentes, comandos, MCP) en los scripts del kit.

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;
use stibios_init::{
    construir_estructura,
    fs_builder::ErrorInit,
    kit::{self, OpcionesKit},
    obtener_plantilla, validar_nombre_proyecto, ConfiguracionProyecto, ContextoEjecucion,
    Metodologia, Pipeline, VERSION_STIBIOS_INIT,
};

#[derive(Parser, Debug)]
#[command(name = "stibios-init")]
#[command(author = "Carolina Rodriguez Barcena <94956228+Estivbi@users.noreply.github.com>")]
#[command(version = VERSION_STIBIOS_INIT)]
#[command(about = "Instalador de stibios-kit: proyectos con SDD/TDD y agentes de IA", long_about = None)]
struct Cli {
    #[command(subcommand)]
    comando: Comandos,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum MetodologiaArg {
    Sdd,
    Tdd,
    Minimal,
}

impl From<MetodologiaArg> for Metodologia {
    fn from(arg: MetodologiaArg) -> Self {
        match arg {
            MetodologiaArg::Sdd => Metodologia::Sdd,
            MetodologiaArg::Tdd => Metodologia::Tdd,
            MetodologiaArg::Minimal => Metodologia::Minimal,
        }
    }
}

/// De dónde sale stibios-kit
#[derive(Args, Debug, Clone)]
struct OrigenKit {
    /// Carpeta de un stibios-kit ya descargado (también: variable STIBIOS_KIT)
    #[arg(long)]
    kit: Option<PathBuf>,

    /// Rama o tag del kit a descargar si no hay kit local
    #[arg(long, default_value = kit::KIT_REF_POR_DEFECTO)]
    kit_ref: String,

    /// Repositorio del kit (útil para forks)
    #[arg(long, default_value = kit::KIT_REPO_URL)]
    kit_url: String,
}

impl From<OrigenKit> for OpcionesKit {
    fn from(o: OrigenKit) -> Self {
        OpcionesKit {
            ruta: o.kit,
            referencia: o.kit_ref,
            url: o.kit_url,
        }
    }
}

#[derive(Subcommand, Debug)]
enum Comandos {
    /// Crear un proyecto nuevo con su estructura e instalar stibios-kit en él
    New {
        /// Nombre del proyecto (identificador válido en minúsculas y guiones)
        nombre: String,

        /// Metodología de desarrollo (sdd, tdd, minimal)
        #[arg(short, long, value_enum, default_value_t = MetodologiaArg::Sdd)]
        metodologia: MetodologiaArg,

        /// Ruta destino personalizada (por defecto crea una carpeta con el nombre en el dir actual)
        #[arg(short, long)]
        dir: Option<PathBuf>,

        /// Módulos del kit, separados por comas: ui, seguridad, devops ("" = solo el núcleo)
        #[arg(long)]
        modulos: Option<String>,

        /// Crear solo las carpetas, sin instalar el kit
        #[arg(long, default_value_t = false)]
        sin_kit: bool,

        /// Simular la creación sin escribir nada en disco
        #[arg(long, default_value_t = false)]
        dry_run: bool,

        /// Forzar sobrescritura si el directorio ya existe
        #[arg(short, long, default_value_t = false)]
        force: bool,

        #[command(flatten)]
        origen: OrigenKit,
    },

    /// Instalar o actualizar stibios-kit en un proyecto que ya existe
    #[command(visible_alias = "sync")]
    Install {
        /// Carpeta del proyecto (por defecto la actual)
        #[arg(default_value = ".")]
        dir: PathBuf,

        /// Módulos del kit, separados por comas (solo si el proyecto aún no tiene stibios.config.yml)
        #[arg(long)]
        modulos: Option<String>,

        /// Sobrescribir los agentes del proyecto con los del kit
        #[arg(long, default_value_t = false)]
        force_agents: bool,

        #[command(flatten)]
        origen: OrigenKit,
    },

    /// Comprobar que un proyecto tiene stibios-kit bien instalado (ejecuta doctor.sh)
    #[command(visible_alias = "check")]
    Doctor {
        /// Carpeta del proyecto (por defecto la actual)
        #[arg(default_value = ".")]
        dir: PathBuf,

        #[command(flatten)]
        origen: OrigenKit,
    },

    /// Listar las plantillas y metodologías disponibles
    List,
}

fn main() -> ExitCode {
    match ejecutar(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("\x1b[1;31merror:\x1b[0m {err}");
            ExitCode::FAILURE
        }
    }
}

fn ejecutar(cli: Cli) -> Result<(), ErrorInit> {
    match cli.comando {
        Comandos::New {
            nombre,
            metodologia,
            dir,
            modulos,
            sin_kit,
            dry_run,
            force,
            origen,
        } => nuevo_proyecto(
            nombre,
            metodologia.into(),
            dir,
            modulos,
            sin_kit,
            dry_run,
            force,
            origen.into(),
        ),

        Comandos::Install {
            dir,
            modulos,
            force_agents,
            origen,
        } => {
            let kit = kit::resolver_kit(&origen.into())?;
            let args = kit::argumentos_install(&dir, modulos.as_deref(), force_agents);
            kit::ejecutar_script(&kit, "install.sh", &args)
        }

        Comandos::Doctor { dir, origen } => {
            let kit = kit::resolver_kit(&origen.into())?;
            kit::ejecutar_script(&kit, "doctor.sh", &[dir.into_os_string()])
        }

        Comandos::List => {
            listar_plantillas();
            Ok(())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn nuevo_proyecto(
    nombre: String,
    metodologia: Metodologia,
    dir: Option<PathBuf>,
    modulos: Option<String>,
    sin_kit: bool,
    dry_run: bool,
    force: bool,
    opciones_kit: OpcionesKit,
) -> Result<(), ErrorInit> {
    let destino = dir.unwrap_or_else(|| PathBuf::from(&nombre));

    let config = ConfiguracionProyecto {
        nombre: nombre.clone(),
        directorio_destino: destino,
        metodologia,
        dry_run,
        sobrescribir: force,
    };

    let mut ctx = ContextoEjecucion::nuevo(config);

    // Construimos el pipeline con closures (Hito 6)
    let mut pipeline = Pipeline::nuevo("Inicialización de Proyecto Stibios");

    pipeline
        .agregar_paso("Validación del nombre de proyecto", |ctx| {
            validar_nombre_proyecto(&ctx.config.nombre)
                .map(|_| ())
                .map_err(ErrorInit::Validacion)
        })
        .agregar_paso("Carga de plantilla y elementos", |ctx| {
            let plantilla = obtener_plantilla(ctx.config.metodologia);
            ctx.elementos = plantilla.generar_elementos(&ctx.config.nombre);
            Ok(())
        })
        .agregar_paso("Construcción en sistema de archivos", |ctx| {
            construir_estructura(&ctx.config, &ctx.elementos)?;
            Ok(())
        })
        .agregar_paso("Instalación de stibios-kit", move |ctx| {
            if sin_kit {
                println!("(omitido: --sin-kit)");
                return Ok(());
            }
            if ctx.config.dry_run {
                println!("(dry-run: se ejecutaría install.sh del kit)");
                return Ok(());
            }
            let kit = kit::resolver_kit(&opciones_kit)?;
            let args =
                kit::argumentos_install(&ctx.config.directorio_destino, modulos.as_deref(), false);
            kit::ejecutar_script(&kit, "install.sh", &args)
        });

    pipeline.ejecutar(&mut ctx)?;

    println!(
        "\x1b[1;32mProyecto '{}' listo con metodología {} en '{}'!\x1b[0m",
        ctx.config.nombre,
        ctx.config.metodologia.como_str(),
        ctx.config.directorio_destino.display()
    );
    if !sin_kit && !dry_run {
        println!(
            "Siguiente paso: rellena AGENTS.md y comprueba con `stibios-init doctor {}`\n",
            ctx.config.directorio_destino.display()
        );
    }
    Ok(())
}

fn listar_plantillas() {
    println!(
        "\n\x1b[1;36m======================================================================\x1b[0m"
    );
    println!(
        "\x1b[1;37m  PLANTILLAS Y METODOLOGÍAS DISPONIBLES (stibios-init v{})\x1b[0m",
        VERSION_STIBIOS_INIT
    );
    println!(
        "\x1b[1;36m======================================================================\x1b[0m\n"
    );

    let plantillas = [Metodologia::Sdd, Metodologia::Tdd, Metodologia::Minimal];
    for met in plantillas {
        let p = obtener_plantilla(met);
        println!("  \x1b[1;33m• {:<10}\x1b[0m {}", met.como_str(), p.nombre());
        println!("    \x1b[2m{}\x1b[0m", p.descripcion());
        println!("    Elementos generados: {}\n", p.total_elementos("demo"));
    }
}
