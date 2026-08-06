//! Lightweight accessibility guardrails for the server-rendered interface.

const APP_SOURCE: &str = include_str!("../src/lib.rs");

#[test]
fn interface_keeps_essential_accessibility_landmarks_and_labels() {
    for required_markup in [
        "<html lang=\"en\">",
        "<a class=\"skip-link\" href=\"#content\">",
        "<main id=\"content\"",
        "aria-labelledby=\"package-statement\"",
        "<label for=\"check-in-label\">",
        "<label for=\"journal-entry\">",
        "<label for=\"goal-value\">",
    ] {
        assert!(
            APP_SOURCE.contains(required_markup),
            "missing required accessible markup: {required_markup}"
        );
    }
}
