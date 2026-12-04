//! Prüfung der Kataloge (ADR-010, Punkt 4): Alle `*.ftl` unter `i18n/*/` parsen fehlerfrei,
//! und jede Sprache hat dieselben Nachrichten mit denselben Variablen wie `de`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement, Resource,
};
use fluent_syntax::parser;

const REFERENCE_LANGUAGE: &str = "de";
/// Oberflächentexte liest nur der Client; er prüft sie selbst.
const CLIENT_FILE: &str = "ui.ftl";

type Variables = BTreeMap<String, BTreeSet<String>>;

fn variables_in_pattern(pattern: &Pattern<&str>, found: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            variables_in_expression(expression, found);
        }
    }
}

fn variables_in_arguments(arguments: &CallArguments<&str>, found: &mut BTreeSet<String>) {
    for positional in &arguments.positional {
        variables_in_inline(positional, found);
    }
    for named in &arguments.named {
        variables_in_inline(&named.value, found);
    }
}

fn variables_in_inline(expression: &InlineExpression<&str>, found: &mut BTreeSet<String>) {
    match expression {
        InlineExpression::VariableReference { id } => {
            found.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference { arguments, .. } => {
            variables_in_arguments(arguments, found);
        }
        InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => variables_in_arguments(arguments, found),
        InlineExpression::Placeable { expression } => variables_in_expression(expression, found),
        _ => {}
    }
}

fn variables_in_expression(expression: &Expression<&str>, found: &mut BTreeSet<String>) {
    match expression {
        Expression::Inline(inline) => variables_in_inline(inline, found),
        Expression::Select { selector, variants } => {
            variables_in_inline(selector, found);
            for variant in variants {
                variables_in_pattern(&variant.value, found);
            }
        }
    }
}

/// Nachrichten (nur Nachrichten, keine Begriffe) mit allen Variablen aus Wert und Attributen.
fn messages_of(resource: &Resource<&str>) -> Variables {
    let mut messages = Variables::new();
    for entry in &resource.body {
        if let Entry::Message(message) = entry {
            let found = messages.entry(message.id.name.to_owned()).or_default();
            if let Some(value) = &message.value {
                variables_in_pattern(value, found);
            }
            for attribute in &message.attributes {
                variables_in_pattern(&attribute.value, found);
            }
        }
    }
    messages
}

/// Liest eine Datei. Ein Syntaxfehler kommt als Meldung zurück, nicht als Abbruch.
fn read_messages(path: &Path, label: &str) -> Result<Variables, String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("{label}: {e}"))?;
    match parser::parse(source.as_str()) {
        Ok(resource) => Ok(messages_of(&resource)),
        Err((_, errors)) => Err(format!("{label}: syntax error: {errors:?}")),
    }
}

fn subdirectories(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .expect("catalog directory is readable")
        .map(|entry| entry.expect("entry is readable"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Meldet jeden Verstoß unter `root/<sprache>/*.ftl` als Text; leer heißt in Ordnung.
fn check(root: &Path) -> Vec<String> {
    let languages = subdirectories(root);
    let mut files: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for language in &languages {
        for entry in std::fs::read_dir(root.join(language)).expect("language directory is readable")
        {
            let path = entry.expect("entry is readable").path();
            if path.extension().is_some_and(|e| e == "ftl") {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                files.entry(name).or_default().insert(language.clone());
            }
        }
    }

    let mut problems = Vec::new();
    for (name, present_in) in &files {
        if name == CLIENT_FILE {
            continue;
        }
        let in_reference = present_in.contains(REFERENCE_LANGUAGE);
        if present_in.len() < 2 && in_reference {
            continue;
        }
        if !in_reference {
            problems.push(format!("{name}: missing in `{REFERENCE_LANGUAGE}`"));
            continue;
        }
        let reference = match read_messages(
            &root.join(REFERENCE_LANGUAGE).join(name),
            &format!("{REFERENCE_LANGUAGE}/{name}"),
        ) {
            Ok(messages) => messages,
            Err(problem) => {
                problems.push(problem);
                continue;
            }
        };
        for language in languages.iter().filter(|l| *l != REFERENCE_LANGUAGE) {
            let label = format!("{language}/{name}");
            let path = root.join(language).join(name);
            let messages = if path.exists() {
                match read_messages(&path, &label) {
                    Ok(messages) => messages,
                    Err(problem) => {
                        problems.push(problem);
                        continue;
                    }
                }
            } else {
                Variables::new()
            };
            for (id, variables) in &reference {
                match messages.get(id) {
                    None => problems.push(format!("{label}: message `{id}` is missing")),
                    Some(found) if found != variables => problems.push(format!(
                        "{label}: message `{id}` has variables {found:?}, `{REFERENCE_LANGUAGE}` has {variables:?}"
                    )),
                    Some(_) => {}
                }
            }
            for id in messages.keys().filter(|id| !reference.contains_key(*id)) {
                problems.push(format!(
                    "{label}: message `{id}` does not exist in `{REFERENCE_LANGUAGE}`"
                ));
            }
        }
    }
    problems
}

fn fixture(name: &str) -> Vec<String> {
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
}

#[test]
fn real_catalogs_are_consistent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n");
    assert_eq!(check(&root), Vec::<String>::new());
}

#[test]
fn consistent_fixture_passes_and_ignores_client_and_single_language_files() {
    assert_eq!(fixture("ok"), Vec::<String>::new());
}

#[test]
fn reports_a_missing_message() {
    assert_eq!(
        fixture("missing_message"),
        ["en/notifications.ftl: message `plural` is missing"]
    );
}

#[test]
fn reports_a_missing_variable() {
    assert_eq!(
        fixture("missing_variable"),
        ["en/notifications.ftl: message `hello` has variables {}, `de` has {\"name\"}"]
    );
}

#[test]
fn reports_a_syntax_error() {
    let problems = fixture("syntax_error");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("en/notifications.ftl: syntax error"));
}

#[test]
fn reports_a_file_that_is_missing_in_german() {
    assert_eq!(fixture("extra_file"), ["guest.ftl: missing in `de`"]);
}
