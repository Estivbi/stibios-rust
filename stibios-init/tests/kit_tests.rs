// stibios-init · Tests de integración con stibios-kit
// Usan un kit falso (scripts que solo dejan una marca) para no depender de la red.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use stibios_init::kit::{
    argumentos_install, ejecutar_script, resolver_kit, validar_referencia, OpcionesKit,
};
use stibios_init::ErrorInit;

fn kit_falso(nombre: &str, install: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("stibios-kit-falso-{}-{nombre}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::write(dir.join("scripts/install.sh"), install).unwrap();
    dir
}

fn bash_disponible() -> bool {
    Command::new("bash").arg("--version").output().is_ok()
}

#[test]
fn referencias_peligrosas_se_rechazan() {
    for mala in ["", "--upload-pack=x", "-b", "a..b", "a b", "a;b", "$(x)"] {
        assert!(validar_referencia(mala).is_err(), "{mala:?}");
    }
    for buena in ["main", "v0.1.0", "release/1.x", "feature_a-b"] {
        assert!(validar_referencia(buena).is_ok(), "{buena:?}");
    }
}

#[test]
fn la_referencia_por_defecto_es_un_tag_valido() {
    use stibios_init::kit::KIT_REF_POR_DEFECTO;
    assert!(validar_referencia(KIT_REF_POR_DEFECTO).is_ok());
    assert!(
        KIT_REF_POR_DEFECTO.starts_with('v'),
        "debe ser un tag vX.Y.Z, no una rama"
    );
}

#[test]
fn kit_explicito_sin_install_sh_da_error() {
    let vacio = std::env::temp_dir().join(format!("stibios-no-kit-{}", std::process::id()));
    fs::create_dir_all(&vacio).unwrap();
    let opciones = OpcionesKit {
        ruta: Some(vacio),
        ..OpcionesKit::default()
    };
    assert!(matches!(resolver_kit(&opciones), Err(ErrorInit::Kit(_))));
}

#[test]
fn kit_explicito_valido_se_usa_tal_cual() {
    let kit = kit_falso("resolver", "exit 0\n");
    let opciones = OpcionesKit {
        ruta: Some(kit.clone()),
        ..OpcionesKit::default()
    };
    assert_eq!(resolver_kit(&opciones).unwrap(), kit);
}

#[test]
fn argumentos_de_install() {
    let args = argumentos_install(Path::new("proy"), Some("ui,devops"), true);
    let args: Vec<_> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, ["proy", "--modulos", "ui,devops", "--force-agents"]);
    assert_eq!(argumentos_install(Path::new("p"), None, false).len(), 1);
}

#[test]
fn ejecuta_el_install_del_kit_con_los_argumentos() {
    if !bash_disponible() {
        return;
    }
    let kit = kit_falso("ok", "printf '%s\\n' \"$@\" > \"$1/args.txt\"\n");
    let proyecto = std::env::temp_dir().join(format!("stibios-proy-{}", std::process::id()));
    fs::create_dir_all(&proyecto).unwrap();

    let args = argumentos_install(&proyecto, Some("seguridad"), false);
    ejecutar_script(&kit, "install.sh", &args).unwrap();

    let marca = fs::read_to_string(proyecto.join("args.txt")).unwrap();
    assert!(marca.contains("--modulos") && marca.contains("seguridad"));
}

#[test]
fn un_script_que_falla_se_propaga_con_su_codigo() {
    if !bash_disponible() {
        return;
    }
    let kit = kit_falso("falla", "exit 3\n");
    match ejecutar_script(&kit, "install.sh", &[]) {
        Err(ErrorInit::ScriptFallo { script, codigo }) => {
            assert_eq!(script, "install.sh");
            assert_eq!(codigo, Some(3));
        }
        otro => panic!("se esperaba ScriptFallo, salió {otro:?}"),
    }
}
