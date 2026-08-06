//! Product-facing boundary regression tests.

use std::{fs, path::PathBuf};

use wildfire_wellness_core::{NO_CLAIM_STATEMENT, PRODUCT_RELEASE_LABEL};

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("project root")
}

fn public_copy() -> String {
    let root = project_root();
    [
        "README.md",
        "crates/wellness-web/src/lib.rs",
        "crates/wellness-web/Cargo.toml",
        "crates/wellness-server/Cargo.toml",
    ]
    .iter()
    .map(|path| fs::read_to_string(root.join(path)).expect("public surface"))
    .collect::<Vec<_>>()
    .join("\n")
    .to_lowercase()
}

#[test]
fn public_copy_excludes_condition_specific_language() {
    let copy = public_copy();
    for prohibited in [
        "ptsd",
        "therapy",
        "therapist",
        "symptom",
        "telehealth",
        "emdr",
        "fhir",
        "ehr",
        "billing",
        "evv",
        "medication",
        "prediction",
        "risk score",
    ] {
        assert!(
            !copy.contains(prohibited),
            "public copy contains prohibited term: {prohibited}"
        );
    }
}

#[test]
fn public_api_has_only_read_only_source_contract_terms() {
    let source = fs::read_to_string(project_root().join("crates/wellness-server/src/main.rs"))
        .expect("server source")
        .to_lowercase();
    let production_source = source
        .split("#[cfg(test)]")
        .next()
        .expect("production source");
    for prohibited in [
        "/api/control",
        "/api/command",
        "/api/settings",
        "/api/predict",
        "/api/alert",
    ] {
        assert!(
            !production_source.contains(prohibited),
            "server exposes a prohibited route: {prohibited}"
        );
    }
    assert!(production_source.contains("/readings"));
    assert!(production_source.contains("/source-manifest"));
}

#[test]
fn public_label_and_no_claim_statement_are_wired_into_release_surfaces() {
    let root = project_root();
    let readme = fs::read_to_string(root.join("README.md")).expect("README");
    let interface =
        fs::read_to_string(root.join("crates/wellness-web/src/lib.rs")).expect("interface source");

    assert_eq!(
        PRODUCT_RELEASE_LABEL,
        "Wildfire Wellness - General Wellness Software Package"
    );
    assert!(readme.contains(PRODUCT_RELEASE_LABEL));
    assert!(readme.contains(NO_CLAIM_STATEMENT));
    assert!(interface.contains("PRODUCT_RELEASE_LABEL"));
    assert!(interface.contains("NO_CLAIM_STATEMENT"));
}

#[test]
fn public_release_material_uses_only_the_current_product_name() {
    let root = project_root();
    let legacy_compact_name = ["wildfire", "therapy"].concat();
    let legacy_spaced_name = ["wildfire", " ", "therapy"].concat();
    for path in [
        "README.md",
        "Cargo.toml",
        "docs/INSTALL.md",
        "docs/RELEASE.md",
        "crates/wellness-web/src/lib.rs",
        "public/assets/styles.css",
    ] {
        let contents = fs::read_to_string(root.join(path))
            .expect("public release material")
            .to_lowercase();
        assert!(
            !contents.contains(&legacy_compact_name),
            "legacy name in {path}"
        );
        assert!(
            !contents.contains(&legacy_spaced_name),
            "legacy name in {path}"
        );
    }
}
