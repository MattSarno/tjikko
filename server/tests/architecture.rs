use std::{fs, path::Path};

#[test]
fn only_lib_can_register_feature_routes() {
    let server = Path::new(env!("CARGO_MANIFEST_DIR"));
    let clippy_rules = fs::read_to_string(server.join("clippy.toml")).unwrap();

    for entry in fs::read_dir(server.join("src/features")).unwrap() {
        let feature = entry.unwrap();
        if !feature.path().join("routes.rs").exists() {
            continue;
        }

        let name = feature.file_name().into_string().unwrap();
        let rule = format!("\"server::features::{name}::register_routes\"");
        assert!(
            clippy_rules.contains(&rule),
            "add {rule} to disallowed-methods in server/clippy.toml"
        );
    }
}
