use melyth_action_values::asset_catalog::library_preferences::UserAssetLibrary;
use melyth_interface::popup::melyth_compositor_shelf::compositor_shelf_spec;
use melyth_operators::select_core::engine::engine_core::Engine;

#[test]
fn the_compositor_shelf_lists_the_reference_catalogs() {
    let mut engine = Engine::startup();
    let spec = compositor_shelf_spec(&*engine.published_snapshot());

    assert_eq!(spec.catalogs, vec!["Camera & Lens Effects", "Creative", "Utilities"]);
    assert!(spec.entries.iter().any(|entry| entry.name == "Vignette" && entry.enabled));
    assert_eq!(spec.shelf.as_deref(), Some("compositor"));
    assert_eq!(
        spec.libraries.iter().map(|library| library.label.as_str()).collect::<Vec<_>>(),
        vec!["All Libraries", "Current File", "Essentials", "Online Essentials"],
        "rna_asset.cc:24-44 lists four fixed library types and then one row per Preferences library"
    );
    assert!(spec.libraries.iter().all(|library| library.arrives.is_none()));
}

#[test]
fn a_preferences_library_is_a_row_of_its_own_rather_than_one_row_called_custom() {
    let mut engine = Engine::startup();
    let skins_folder = UserAssetLibrary {
        name: "Skins".to_owned(),
        dirpath: std::env::temp_dir().display().to_string(),
        ..Default::default()
    };

    engine.services.asset_system.preferences.libraries.push(skins_folder);

    let spec = compositor_shelf_spec(&*engine.published_snapshot());
    let skins = spec.libraries.iter().find(|library| library.label == "Skins");

    assert!(spec.libraries.iter().all(|library| library.label != "Custom"));
    assert_eq!(
        skins.and_then(|library| library.arrives.clone()),
        Some("#156".to_owned()),
        "the shelf cannot list another library's assets yet, so its row is disabled with its arrival"
    );
}

#[test]
fn tiles_drag_their_bundled_node_group() {
    let spec = compositor_shelf_spec(&*Engine::startup().published_snapshot());
    let vignette = spec.entries.iter().find(|entry| entry.name == "Vignette");

    assert_eq!(
        vignette.and_then(|entry| entry.drag_payload.as_deref()),
        Some("nodes/compositing_nodes_essentials.blend/nodetree/vignette")
    );
}

#[test]
fn tiles_without_a_preview_show_the_node_group_icon_not_a_loading_spinner() {
    let spec = compositor_shelf_spec(&*Engine::startup().published_snapshot());

    assert!(spec.entries.iter().all(|entry| entry.picture.is_none() && entry.icon == "NODETREE"));
}
