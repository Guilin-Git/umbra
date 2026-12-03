fn main() {
    let mut attributes = tauri_build::Attributes::new();
    // No Windows o app pede privilégios de administrador ao abrir: o WireSock
    // precisa deles para criar o túnel por aplicativo.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        attributes = attributes.windows_attributes(
            tauri_build::WindowsAttributes::new()
                .app_manifest(include_str!("windows-app-manifest.xml")),
        );
    }
    tauri_build::try_build(attributes).expect("falha ao preparar o build do Tauri");
}
