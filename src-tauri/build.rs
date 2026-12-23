fn main() {
    // Com um manifesto, cada comando do app precisa de permissão explícita em capabilities/.
    let manifest = tauri_build::AppManifest::new().commands(&[
        "legacy_storage",
        "save_backup",
        "save_combos",
        "keyboard_start",
        "keyboard_set_codes",
        "keyboard_stop",
        "set_compact",
        "drag_compact",
        "window_shape",
        "window_action",
        "set_click_through",
        "pads_start",
        "pads_stop",
        "pads_set_deadzone",
        "open_releases",
        "open_video",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)).expect("falha no tauri-build");
}
