//! plugin.json's `id` is the plugin the program serves. The rest of
//! plugin.json (its version, `cargoPackage`, and `celesta` range) is checked
//! by @celesta.studio/plugin-build when it builds the plugin.

#[test]
fn plugin_json_names_the_plugin_the_program_serves() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.json");
    let source: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("plugin.json is readable"))
            .expect("plugin.json is JSON");
    assert_eq!(
        source["id"],
        celesta_plugin_vrm::PLUGIN,
        "plugin.json's id must be the PLUGIN the program serves"
    );
}
