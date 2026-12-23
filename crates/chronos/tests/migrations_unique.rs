//! Parallel entstandene Migrationen können dieselbe Versionsnummer wählen; sqlx bricht dann
//! erst beim Anwenden ab (`_sqlx_migrations_pkey`). Der Test fängt das ohne Datenbank ab.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[test]
fn migration_versions_are_unique() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut by_version: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for entry in fs::read_dir(&dir).expect("migrations directory readable") {
        let name = entry
            .expect("directory entry readable")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if !name.ends_with(".sql") {
            continue;
        }
        let version = name.split('_').next().unwrap_or_default().to_owned();
        by_version.entry(version).or_default().push(name);
    }

    let duplicates: Vec<String> = by_version
        .iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(version, files)| format!("Version {version}: {}", files.join(", ")))
        .collect();

    assert!(
        duplicates.is_empty(),
        "doppelte Migrationsversionen:\n{}",
        duplicates.join("\n")
    );
}
