//! The fonts a page asks for before its scripts run.

const MANIFEST: &str = r#"{
    "node_modules/@fontsource-variable/inter-tight/files/inter-tight-latin-wght-normal.woff2": {"file": "assets/inter-a1.woff2"},
    "node_modules/@fontsource-variable/inter-tight/files/inter-tight-latin-ext-wght-normal.woff2": {"file": "assets/inter-ext-b2.woff2"},
    "node_modules/@fontsource-variable/inter-tight/files/inter-tight-greek-wght-normal.woff2": {"file": "assets/greek-c3.woff2"},
    "node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2": {"file": "assets/serif-d4.woff2"},
    "node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-ext-wght-normal.woff2": {"file": "assets/serif-ext-e5.woff2"},
    "resources/js/app.tsx": {"file": "assets/app-e5.js"}
}"#;

#[test]
fn the_fonts_of_the_first_title_are_found_in_the_build() {
    assert_eq!(
        app::fonts::first(MANIFEST),
        [
            "/build/assets/inter-a1.woff2",
            "/build/assets/inter-ext-b2.woff2",
            "/build/assets/serif-d4.woff2",
            "/build/assets/serif-ext-e5.woff2"
        ]
    );
    assert!(app::fonts::first("not a manifest").is_empty());
}
