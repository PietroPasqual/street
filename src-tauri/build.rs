fn main() {
    // Com um manifesto, cada comando do app precisa de permissão explícita em capabilities/.
    let manifest = tauri_build::AppManifest::new().commands(&[
        "legacy_storage",
        "save_backup",
        "keyboard_start",
        "keyboard_set_codes",
        "keyboard_stop",
        "set_compact",
        "drag_compact",
        "set_click_through",
        "pads_start",
        "pads_stop",
        "open_releases",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)).expect("falha no tauri-build");
}
