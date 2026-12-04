use chronos_i18n::{Args, Catalog, Error};

const DE: &str = "\
greeting = Hallo { $name }!
only-de = Nur auf Deutsch
missing-variable = Hallo { $name }!
items = { $count ->
    [one] { $count } Termin
   *[other] { $count } Termine
}
";

const EN: &str = "\
greeting = Hello { $name }!
missing-variable = Hello { $name }!
items = { $count ->
    [one] { $count } appointment
   *[other] { $count } appointments
}
";

fn fixture() -> Catalog {
    Catalog::from_sources(&[("de", DE), ("en", EN)]).unwrap()
}

#[test]
fn resolve_picks_the_best_available_language() {
    let catalog = Catalog::new();
    for (requested, expected) in [
        (Some("en-GB"), "en"),
        (Some("en"), "en"),
        (Some("de-AT"), "de"),
        (Some("fr"), "de"),
        (Some(""), "de"),
        (Some("not a tag"), "de"),
        (None, "de"),
    ] {
        assert_eq!(
            catalog.resolve(requested).to_string(),
            expected,
            "{requested:?}"
        );
    }
}

#[test]
fn languages_lists_the_embedded_catalogs() {
    let languages: Vec<String> = Catalog::new()
        .languages()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(languages, ["de", "en"]);
}

#[test]
fn formats_variables_without_isolation_marks() {
    let catalog = fixture();
    let args = Args::new().text("name", "Mia");
    assert_eq!(
        catalog
            .message(&catalog.resolve(Some("de")), "greeting", &args)
            .unwrap(),
        "Hallo Mia!"
    );
    assert_eq!(
        catalog
            .message(&catalog.resolve(Some("en")), "greeting", &args)
            .unwrap(),
        "Hello Mia!"
    );
}

#[test]
fn selects_plural_forms_per_language() {
    let catalog = fixture();
    let (de, en) = (catalog.resolve(Some("de")), catalog.resolve(Some("en")));
    let one = Args::new().number("count", 1);
    let many = Args::new().number("count", 3);
    assert_eq!(catalog.message(&de, "items", &one).unwrap(), "1 Termin");
    assert_eq!(catalog.message(&de, "items", &many).unwrap(), "3 Termine");
    assert_eq!(
        catalog.message(&en, "items", &one).unwrap(),
        "1 appointment"
    );
    assert_eq!(
        catalog.message(&en, "items", &many).unwrap(),
        "3 appointments"
    );
}

#[test]
fn falls_back_to_german_for_a_message_missing_in_the_language() {
    let catalog = fixture();
    let en = catalog.resolve(Some("en"));
    assert_eq!(
        catalog.message(&en, "only-de", &Args::new()).unwrap(),
        "Nur auf Deutsch"
    );
}

#[test]
fn unknown_id_is_an_error_with_the_id() {
    let catalog = fixture();
    let en = catalog.resolve(Some("en"));
    let error = catalog.message(&en, "nope", &Args::new()).unwrap_err();
    assert_eq!(error, Error::MessageNotFound { id: "nope".into() });
    assert!(error.to_string().contains("nope"));
}

#[test]
fn missing_variable_is_an_error_not_a_broken_text() {
    let catalog = fixture();
    let de = catalog.resolve(Some("de"));
    let error = catalog
        .message(&de, "missing-variable", &Args::new())
        .unwrap_err();
    assert!(matches!(error, Error::Format { ref id, .. } if id == "missing-variable"));
}

#[test]
fn catalog_without_german_is_rejected() {
    let result = Catalog::from_sources(&[("en", EN)]);
    assert!(matches!(result, Err(Error::InvalidCatalog { .. })));
}

#[test]
fn catalog_with_syntax_error_is_rejected() {
    let result = Catalog::from_sources(&[("de", "kaputt = { $name")]);
    assert!(matches!(result, Err(Error::InvalidCatalog { .. })));
}
