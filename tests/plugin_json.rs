//! plugin.json's `id` is the plugin the program serves, and its `celesta`
//! range takes in the Celesta versions the README names. The rest of
//! plugin.json (its version and `cargoPackage`, and that the range covers
//! the Celesta it is built with) is checked by @celesta.studio/plugin-build
//! when it builds the plugin.

use celesta_plugin_host::celesta_range_includes;
use semver::{Version, VersionReq};

fn plugin_json() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("plugin.json is readable"))
        .expect("plugin.json is JSON")
}

#[test]
fn plugin_json_names_the_plugin_the_program_serves() {
    assert_eq!(
        plugin_json()["id"],
        celesta_plugin_vrm::PLUGIN,
        "plugin.json's id must be the PLUGIN the program serves"
    );
}

/// Read as Celesta reads it: a pre-release by version order, except that
/// `<0.14.0` leaves out 0.14.0's own.
#[test]
fn the_celesta_range_takes_in_0_13_and_its_pre_releases() {
    let source = plugin_json();
    let range = source["celesta"].as_str().expect("celesta is a string");
    let range = VersionReq::parse(range).expect("celesta is a Cargo version range");
    let includes = |version| celesta_range_includes(&range, &Version::parse(version).unwrap());
    for version in [
        "0.12.1",
        "0.12.9",
        "0.13.0-alpha.1",
        "0.13.0-beta.1",
        "0.13.0",
        "0.13.1-alpha.1",
        "0.13.9",
    ] {
        assert!(includes(version), "{range} leaves out {version}");
    }
    for version in [
        "0.12.0",
        "0.12.1-alpha.1",
        "0.14.0-alpha.1",
        "0.14.0",
        "1.0.0",
    ] {
        assert!(!includes(version), "{range} takes in {version}");
    }
}
