//! Pruebas del motor en una clave aislada (HKCU\Software\SnappyTest).
//! Los backups van a una carpeta temporal, no a tu %APPDATA% real.

use super::*;
use crate::registry::{self, Data, Hive::HKCU};

const ROOT: &str = r"Software\SnappyTest";
const EXISTING: &str = r"Software\SnappyTest\Existing";
const NEW_KEY: &str = r"Software\SnappyTest\Existing\Nueva\Profunda";

static TEST_TWEAK: Tweak = tw(
    "test_engine",
    Category::Explorer,
    "test",
    "test",
    TweakKind::Registry(&[
        // Valor que ya existe con otro dato → debe volver a "original".
        sz(HKCU, EXISTING, "Texto", "snappy"),
        // Valor que no existía → debe desaparecer.
        dw(HKCU, EXISTING, "Numero", 0xFFFF_FFFF),
        // Clave entera nueva → debe borrarse la rama creada.
        sz(HKCU, NEW_KEY, "", ""),
        // Valor binario
        RegSet { hive: HKCU, path: EXISTING, name: "Bin", value: Data::Binary(&[1, 2, 3]), default: None },
        // Valor que el tweak BORRA → al revertir debe volver.
        absent(HKCU, EXISTING, "Borrame"),
    ]),
);

#[test]
fn apply_and_revert_restore_exact_state() {
    let tmp = std::env::temp_dir().join("snappy-test-appdata");
    let _ = std::fs::remove_dir_all(&tmp);
    std::env::set_var("APPDATA", &tmp);
    registry::delete_tree(HKCU, ROOT).unwrap();

    // Estado inicial
    registry::write(HKCU, EXISTING, "Texto", &Data::Sz("original")).unwrap();
    registry::write(HKCU, EXISTING, "Borrame", &Data::Dword(7)).unwrap();
    assert!(!TEST_TWEAK.is_applied());

    // Aplicar
    TEST_TWEAK.apply().unwrap();
    assert!(TEST_TWEAK.is_applied());
    assert!(crate::backup::exists("test_engine"));
    assert_eq!(registry::read_dword(HKCU, EXISTING, "Numero"), Some(0xFFFF_FFFF));
    assert_eq!(registry::read_dword(HKCU, EXISTING, "Borrame"), None);

    // Reaplicar no debe machacar el backup original
    TEST_TWEAK.apply().unwrap();

    // Revertir
    TEST_TWEAK.revert().unwrap();
    assert!(!TEST_TWEAK.is_applied());
    assert_eq!(registry::read_string(HKCU, EXISTING, "Texto").as_deref(), Some("original"));
    assert_eq!(registry::read_dword(HKCU, EXISTING, "Numero"), None);
    assert_eq!(registry::read_dword(HKCU, EXISTING, "Borrame"), Some(7));
    assert!(registry::read_raw(HKCU, EXISTING, "Bin").unwrap().is_none());
    assert!(!registry::key_exists(HKCU, r"Software\SnappyTest\Existing\Nueva"));
    assert!(registry::key_exists(HKCU, EXISTING));
    assert!(!crate::backup::exists("test_engine"));

    registry::delete_tree(HKCU, ROOT).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn catalog_ids_unique_and_detection_never_panics() {
    let mut ids = std::collections::HashSet::new();
    let mut n = 0;
    for t in all() {
        assert!(ids.insert(t.id), "id repetido: {}", t.id);
        // Solo lectura: comprobar el estado y la disponibilidad no debe fallar.
        let _ = t.is_applied();
        let _ = t.info();
        n += 1;
    }
    println!("{n} tweaks en el catálogo");
}
