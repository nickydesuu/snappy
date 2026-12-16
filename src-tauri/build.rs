fn main() {
    // El manifiesto con `requireAdministrator` solo se incrusta en release.
    // Motivo: en `tauri dev`, cargo lanza el .exe directamente y Windows
    // devolvería el error 740 ("requiere elevación") si la terminal no es admin.
    let mut windows = tauri_build::WindowsAttributes::new();
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        let manifest = include_str!("snappy.manifest");
        // El compilador de recursos lo pasa a ANSI: una tilde rompe el XML
        // y Windows se niega a abrir el .exe sin mostrar ningún error.
        assert!(manifest.is_ascii(), "snappy.manifest debe ser ASCII puro");
        windows = windows.app_manifest(manifest);
    }

    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("no se pudo ejecutar el build script de Tauri");
}
