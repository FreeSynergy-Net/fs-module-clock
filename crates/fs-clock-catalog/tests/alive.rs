//! The module is alive: the crate's catalog is the generated one, and it names the module and the `WorldClock` kind.
use serde_json::Value;

#[test]
fn the_catalog_is_the_generated_one_and_names_the_kind() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_clock_catalog::CATALOG,
        generated,
        "copy catalog/commands.json to crates/fs-clock-catalog/data/"
    );
    let c: Value = serde_json::from_str(fs_clock_catalog::CATALOG).expect("JSON");
    assert_eq!(c["module"], "clock");
    assert_eq!(c["kinds"][0]["kind"], "world-clocks");
}

#[test]
fn the_settings_name_both_keys() {
    assert!(fs_clock_catalog::SETTINGS.contains("key = \"clock.world\""));
    assert!(fs_clock_catalog::SETTINGS.contains("key = \"clock.look\""));
}
