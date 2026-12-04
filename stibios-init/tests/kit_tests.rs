// stibios-init · Tests de integración con stibios-kit
// Usan un kit falso (scripts que solo dejan una marca) para no depender de la red.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use stibios_init::kit::{
    actualizar_cache, argumentos_install, aviso_version, ejecutar_script, es_version_fija,
    resolver_kit, validar_referencia, version_del_kit, OpcionesKit, KIT_REF_POR_DEFECTO,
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

#[test]
fn distingue_versiones_fijas_de_ramas() {
    assert!(es_version_fija("v0.1.0"));
    assert!(es_version_fija("v12.3.45"));
    assert!(!es_version_fija("main"));
    assert!(!es_version_fija("0.1.0"));
    assert!(!es_version_fija("v0.1"));
    assert!(!es_version_fija("v0.1.x"));
    assert!(!es_version_fija("v0..1"));
    assert!(es_version_fija(KIT_REF_POR_DEFECTO));
}

#[test]
fn avisa_si_la_version_del_kit_no_es_la_probada() {
    let kit = kit_falso("version", "exit 0\n");
    assert_eq!(version_del_kit(&kit), None);
    assert_eq!(aviso_version(&kit), None, "sin VERSION no se avisa");

    let esperada = KIT_REF_POR_DEFECTO.trim_start_matches('v');
    fs::write(kit.join("VERSION"), format!("{esperada}\n")).unwrap();
    assert_eq!(version_del_kit(&kit).as_deref(), Some(esperada));
    assert_eq!(aviso_version(&kit), None);

    fs::write(kit.join("VERSION"), "99.0.0\n").unwrap();
    let aviso = aviso_version(&kit).expect("debería avisar");
    assert!(aviso.contains("99.0.0") && aviso.contains(esperada));
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?} falló");
}

#[test]
fn la_cache_de_una_rama_se_actualiza() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let base = std::env::temp_dir().join(format!("stibios-cache-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let origen = base.join("origen");
    let cache = base.join("cache");
    fs::create_dir_all(&origen).unwrap();
    git(&origen, &["init", "--quiet", "--initial-branch=main"]);
    fs::write(origen.join("VERSION"), "0.1.0\n").unwrap();
    git(&origen, &["add", "."]);
    git(&origen, &["commit", "--quiet", "-m", "uno"]);

    let url = format!("file://{}", origen.display());
    git(
        &base,
        &[
            "clone", "--quiet", "--depth", "1", "--branch", "main", &url, "cache",
        ],
    );

    fs::write(origen.join("VERSION"), "0.2.0\n").unwrap();
    git(&origen, &["commit", "--quiet", "-am", "dos"]);

    actualizar_cache(&cache, "main");
    assert_eq!(version_del_kit(&cache).as_deref(), Some("0.2.0"));
    let _ = fs::remove_dir_all(&base);
}
