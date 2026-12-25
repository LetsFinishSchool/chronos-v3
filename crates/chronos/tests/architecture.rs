//! Architekturtest: Die Abhängigkeiten zwischen den Workspace-Crates müssen der
//! Positivliste aus dem Crate-Zuschnitt entsprechen (ADR-009).
//!
//! Der Compiler verhindert Importe ohne Eintrag in der `Cargo.toml`, aber nicht
//! eine verbotene Kante in der `Cargo.toml` selbst.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cargo_metadata::{DependencyKind, MetadataCommand};

/// Quelle: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`, Tabelle „Erlaubte Kanten“.
const ALLOWED: &[(&str, &[&str])] = &[
    (
        "chronos",
        &[
            "chronos-adapters",
            "chronos-channels",
            "chronos-core",
            "chronos-domain",
            "chronos-i18n",
            "chronos-web",
            "chronos-worker",
        ],
    ),
    ("chronos-core", &[]),
    ("chronos-domain", &["chronos-core"]),
    ("chronos-channels", &["chronos-core"]),
    ("chronos-adapters", &["chronos-core"]),
    ("chronos-i18n", &[]),
    (
        "chronos-web",
        &["chronos-core", "chronos-adapters", "chronos-i18n"],
    ),
    (
        "chronos-worker",
        &[
            "chronos-core",
            "chronos-channels",
            "chronos-adapters",
            "chronos-i18n",
        ],
    ),
];

const REFERENCE: &str = "See ADR-009 (docs/arc42/09-entscheidungen/ADR-009-teststrategie-und-architekturregeln.md) \
     and chapter 5, crate layout (docs/arc42/05-bausteine/02-crate-zuschnitt.md). \
     Changing the layout needs the Product Owner.";

type Graph = BTreeMap<String, BTreeSet<String>>;

fn allowed_graph() -> Graph {
    ALLOWED
        .iter()
        .map(|(krate, deps)| {
            (
                (*krate).to_owned(),
                deps.iter().map(|dep| (*dep).to_owned()).collect(),
            )
        })
        .collect()
}

fn workspace_graph() -> Graph {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let metadata = MetadataCommand::new()
        .manifest_path(manifest)
        .no_deps()
        .exec()
        .expect("`cargo metadata` can run");

    let members: BTreeSet<String> = metadata
        .workspace_packages()
        .iter()
        .map(|package| package.name.to_string())
        .collect();

    metadata
        .workspace_packages()
        .iter()
        .map(|package| {
            let deps = package
                .dependencies
                .iter()
                .filter(|dep| dep.path.is_some() && members.contains(&dep.name))
                .map(|dep| dep.name.clone())
                .collect();
            (package.name.to_string(), deps)
        })
        .collect()
}

fn unknown_crates(actual: &Graph, allowed: &Graph) -> Vec<String> {
    let mut problems = Vec::new();
    for krate in actual.keys().filter(|krate| !allowed.contains_key(*krate)) {
        problems.push(format!(
            "Crate `{krate}` is not in the allowlist of the crate layout."
        ));
    }
    for krate in allowed.keys().filter(|krate| !actual.contains_key(*krate)) {
        problems.push(format!(
            "Crate `{krate}` is in the allowlist but missing from the workspace."
        ));
    }
    problems
}

fn forbidden_edges(actual: &Graph, allowed: &Graph) -> Vec<String> {
    let empty = BTreeSet::new();
    actual
        .iter()
        .flat_map(|(krate, deps)| {
            let permitted = allowed.get(krate).unwrap_or(&empty);
            deps.iter()
                .filter(|dep| !permitted.contains(*dep))
                .map(move |dep| format!("Forbidden edge: `{krate}` → `{dep}`."))
        })
        .collect()
}

/// Pfad eines Zyklus; erstes und letztes Element sind gleich.
fn find_cycle(graph: &Graph) -> Option<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        InProgress,
        Done,
    }

    fn visit(
        node: &str,
        graph: &Graph,
        state: &mut BTreeMap<String, State>,
        path: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        match state.get(node) {
            Some(State::Done) => return None,
            Some(State::InProgress) => {
                let start = path.iter().position(|n| n == node).unwrap_or(0);
                let mut cycle = path[start..].to_vec();
                cycle.push(node.to_owned());
                return Some(cycle);
            }
            None => {}
        }
        state.insert(node.to_owned(), State::InProgress);
        path.push(node.to_owned());
        for dep in graph.get(node).into_iter().flatten() {
            if let Some(cycle) = visit(dep, graph, state, path) {
                return Some(cycle);
            }
        }
        path.pop();
        state.insert(node.to_owned(), State::Done);
        None
    }

    let mut state = BTreeMap::new();
    graph
        .keys()
        .find_map(|node| visit(node, graph, &mut state, &mut Vec::new()))
}

fn report(title: &str, problems: &[String]) -> String {
    format!("{title}\n  - {}\n\n{REFERENCE}", problems.join("\n  - "))
}

#[test]
fn workspace_crates_match_allowlist() {
    let problems = unknown_crates(&workspace_graph(), &allowed_graph());
    assert!(
        problems.is_empty(),
        "{}",
        report("Workspace and allowlist do not match:", &problems)
    );
}

#[test]
fn workspace_has_only_allowed_edges() {
    let problems = forbidden_edges(&workspace_graph(), &allowed_graph());
    assert!(
        problems.is_empty(),
        "{}",
        report(
            "Dependencies between workspace crates violate the crate layout:",
            &problems
        )
    );
}

#[test]
fn workspace_has_no_cycles() {
    if let Some(cycle) = find_cycle(&workspace_graph()) {
        panic!(
            "{}",
            report("Cycle between workspace crates:", &[cycle.join(" → ")])
        );
    }
}

#[test]
fn allowlist_has_no_cycles() {
    assert_eq!(find_cycle(&allowed_graph()), None);
}

// Die folgenden Tests prüfen die Prüfung selbst an gebauten Graphen, damit der
// Architekturtest nicht still alles durchlässt.

fn graph(edges: &[(&str, &[&str])]) -> Graph {
    edges
        .iter()
        .map(|(krate, deps)| {
            (
                (*krate).to_owned(),
                deps.iter().map(|dep| (*dep).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn detects_domain_depending_on_channels() {
    let mut actual = allowed_graph();
    actual
        .get_mut("chronos-domain")
        .expect("chronos-domain is in the allowlist")
        .insert("chronos-channels".to_owned());

    assert_eq!(
        forbidden_edges(&actual, &allowed_graph()),
        ["Forbidden edge: `chronos-domain` → `chronos-channels`."]
    );
}

#[test]
fn detects_edges_against_the_allowed_direction() {
    let mut actual = allowed_graph();
    actual
        .get_mut("chronos-core")
        .expect("chronos-core is in the allowlist")
        .insert("chronos-domain".to_owned());
    actual
        .get_mut("chronos-adapters")
        .expect("chronos-adapters is in the allowlist")
        .insert("chronos".to_owned());

    assert_eq!(
        forbidden_edges(&actual, &allowed_graph()),
        [
            "Forbidden edge: `chronos-adapters` → `chronos`.",
            "Forbidden edge: `chronos-core` → `chronos-domain`.",
        ]
    );
}

#[test]
fn detects_crates_missing_from_allowlist() {
    let mut actual = allowed_graph();
    actual.insert("chronos-extra".to_owned(), BTreeSet::new());
    actual.remove("chronos-web");

    assert_eq!(
        unknown_crates(&actual, &allowed_graph()),
        [
            "Crate `chronos-extra` is not in the allowlist of the crate layout.",
            "Crate `chronos-web` is in the allowlist but missing from the workspace.",
        ]
    );
}

#[test]
fn detects_cycles() {
    let cyclic = graph(&[("a", &["b"]), ("b", &["c"]), ("c", &["a"])]);
    assert_eq!(
        find_cycle(&cyclic),
        Some(vec!["a".into(), "b".into(), "c".into(), "a".into()])
    );

    let acyclic = graph(&[("a", &["b", "c"]), ("b", &["c"]), ("c", &[])]);
    assert_eq!(find_cycle(&acyclic), None);
}

/// Crates, die Fachbereiche nicht erreichen dürfen (Regel 2, ADR-005): Fachbereiche erzeugen
/// nur Ereignisse und kennen keine Nachbarsysteme, Kanäle oder Prozesse.
const UNREACHABLE_FROM_DOMAIN: &[&str] = &[
    "chronos-adapters",
    "chronos-channels",
    "chronos-web",
    "chronos-worker",
];

/// Bausteine, mit denen Fachcode selbst eine Verbindung oder Transaktion beschaffen könnte.
/// Eine Verbindung bekommt er nur über den `Context` des Rahmens. Reine Textsuche: Sie fängt
/// die üblichen Wege (`Pool` deckt `PgPool`, `PoolConnection` und `Pool<Postgres>` ab), kein
/// Beweis. Den Rest sichert der nicht öffentliche Konstruktor von `Context`.
const DATABASE_ACCESS_BYPASSES: &[&str] = &[
    "Pool",
    "ConnectOptions",
    "Connection::connect",
    "connect_lazy",
    ".acquire(",
    ".begin(",
    "Transaction",
    "chronos_core::db",
    "Context::new",
];

/// Entfernt Zeilen- und Blockkommentare, damit Erwähnungen in Kommentaren nicht anschlagen.
fn without_comments(source: &str) -> String {
    let mut result = String::new();
    let mut in_block = false;
    for line in source.lines() {
        let mut rest = line;
        let mut kept = String::new();
        loop {
            if in_block {
                match rest.find("*/") {
                    Some(end) => {
                        rest = &rest[end + 2..];
                        in_block = false;
                    }
                    None => break,
                }
            } else {
                let line_comment = rest.find("//");
                let block_comment = rest.find("/*");
                match (line_comment, block_comment) {
                    (Some(l), Some(b)) if b < l => {
                        kept.push_str(&rest[..b]);
                        rest = &rest[b + 2..];
                        in_block = true;
                    }
                    (Some(l), _) => {
                        kept.push_str(&rest[..l]);
                        break;
                    }
                    (None, Some(b)) => {
                        kept.push_str(&rest[..b]);
                        rest = &rest[b + 2..];
                        in_block = true;
                    }
                    (None, None) => {
                        kept.push_str(rest);
                        break;
                    }
                }
            }
        }
        result.push_str(&kept);
        result.push('\n');
    }
    result
}

fn bypasses_in(source: &str) -> Vec<&'static str> {
    let code = without_comments(source);
    DATABASE_ACCESS_BYPASSES
        .iter()
        .copied()
        .filter(|bypass| code.contains(bypass))
        .collect()
}

fn rust_files(directory: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory).expect("directory is readable") {
        let path = entry.expect("entry is readable").path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

#[test]
fn domain_does_not_reach_adapters() {
    let graph = workspace_graph();
    let reached: Vec<String> = graph["chronos-domain"]
        .iter()
        .filter(|dep| UNREACHABLE_FROM_DOMAIN.contains(&dep.as_str()))
        .cloned()
        .collect();
    assert!(
        reached.is_empty(),
        "{}",
        report(
            "Domain modules reach adapters, channels or processes:",
            &reached
        )
    );
}

#[test]
fn domain_gets_no_database_connection_without_the_frame() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../domain/src");
    let problems: Vec<String> = rust_files(&sources)
        .into_iter()
        .flat_map(|file| {
            let source = std::fs::read_to_string(&file).expect("source file is readable");
            bypasses_in(&source)
                .into_iter()
                .map(|bypass| format!("{} uses `{bypass}`", file.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        problems.is_empty(),
        "{}",
        report(
            "Domain modules bypass the frame (connections only via the Context):",
            &problems
        )
    );
}

#[test]
fn detects_database_access_bypasses() {
    assert_eq!(
        bypasses_in("fn run(ctx: &mut Context) {}"),
        Vec::<&str>::new()
    );
    assert_eq!(bypasses_in("let pool: PgPool = x;"), vec!["Pool"]);
    assert_eq!(bypasses_in("use sqlx::{Pool, Postgres};"), vec!["Pool"]);
    assert_eq!(
        bypasses_in("let c = pool.acquire().await?;"),
        vec![".acquire("]
    );
    assert_eq!(
        bypasses_in("let tx = pool.begin().await?;"),
        vec![".begin("]
    );
    assert_eq!(
        bypasses_in("use chronos_core::db::connect;"),
        vec!["chronos_core::db"]
    );
}

#[test]
fn ignores_bypass_words_in_comments() {
    let source = "// pool.begin() ist verboten\n/* PgPool\n   Transaction */\nfn run() {}\n";
    assert_eq!(bypasses_in(source), Vec::<&str>::new());
    assert_eq!(
        bypasses_in("/* kommentar */ let tx = pool.begin();"),
        vec![".begin("]
    );
}

/// Der Fachkern rechnet nur mit `jiff` (ADR-012); `chrono` ist den Rändern vorbehalten.
const CHRONO_FREE: &[&str] = &["chronos-core", "chronos-domain"];

/// Alle Crates, die `root` über Abhängigkeiten erreicht (ohne Dev-Abhängigkeiten), samt
/// Zwischenstationen. Schlüssel sind Crate-Namen, Versionen spielen für das Verbot keine Rolle.
fn reachable_from(graph: &Graph, root: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut open = vec![root.to_owned()];
    while let Some(krate) = open.pop() {
        for dep in graph.get(&krate).into_iter().flatten() {
            if seen.insert(dep.clone()) {
                open.push(dep.clone());
            }
        }
    }
    seen
}

fn crates_using_forbidden(graph: &Graph, roots: &[&str], forbidden: &str) -> Vec<String> {
    roots
        .iter()
        .filter(|root| reachable_from(graph, root).contains(forbidden))
        .map(|root| format!("`{root}` depends on `{forbidden}`."))
        .collect()
}

/// Abhängigkeitsgraph samt Fremdcrates, aus der aufgelösten Lockdatei.
fn resolved_graph() -> Graph {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let metadata = MetadataCommand::new()
        .manifest_path(manifest)
        .other_options(["--locked".to_owned()])
        .exec()
        .expect("`cargo metadata` can run");
    let resolve = metadata.resolve.expect("dependencies are resolved");
    let names: BTreeMap<_, _> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package.name.to_string()))
        .collect();
    resolve
        .nodes
        .iter()
        .map(|node| {
            let deps = node
                .deps
                .iter()
                .filter(|dep| {
                    dep.dep_kinds
                        .iter()
                        .any(|kind| kind.kind != DependencyKind::Development)
                })
                .map(|dep| names[&dep.pkg].clone())
                .collect();
            (names[&node.id].clone(), deps)
        })
        .collect()
}

#[test]
fn core_and_domain_do_not_depend_on_chrono() {
    let problems = crates_using_forbidden(&resolved_graph(), CHRONO_FREE, "chrono");
    assert!(
        problems.is_empty(),
        "{}",
        report(
            "The domain core must not use `chrono`, only `jiff` (ADR-012, chrono only at the edges):",
            &problems
        )
    );
}

#[test]
fn detects_chrono_in_domain_directly_and_through_another_crate() {
    let direct = graph(&[
        ("chronos-core", &["jiff"]),
        ("chronos-domain", &["chronos-core", "chrono"]),
    ]);
    assert_eq!(
        crates_using_forbidden(&direct, CHRONO_FREE, "chrono"),
        ["`chronos-domain` depends on `chrono`."]
    );

    let indirect = graph(&[
        ("chronos-core", &["sqlx"]),
        ("sqlx", &["sqlx-postgres"]),
        ("sqlx-postgres", &["chrono"]),
        ("chronos-domain", &["chronos-core"]),
    ]);
    assert_eq!(
        crates_using_forbidden(&indirect, CHRONO_FREE, "chrono"),
        [
            "`chronos-core` depends on `chrono`.",
            "`chronos-domain` depends on `chrono`."
        ]
    );

    let clean = graph(&[
        ("chronos-core", &["jiff"]),
        ("chronos-domain", &["chronos-core"]),
        ("chronos-web", &["chrono"]),
    ]);
    assert_eq!(
        crates_using_forbidden(&clean, CHRONO_FREE, "chrono"),
        Vec::<String>::new()
    );
}

/// Anbieter-Clients, die Kosten verursachen können (Abhängigkeitsregel 4, K-005).
const COST_CAUSING_CLIENTS: &[&str] = &["reqwest::", "lettre::", "web_push"];

/// Quellverzeichnisse, in denen kostenverursachende Aufrufe liegen; fehlende werden übersprungen.
const COST_CAUSING_SOURCES: &[&str] = &["../channels/src", "../adapters/src/ai"];

/// Clients, die `source` nutzt, obwohl die Datei die Hülle (`.metered(`) nicht aufruft.
fn unmetered_clients_in(source: &str) -> Vec<&'static str> {
    let code = without_comments(source);
    if code.contains(".metered(") {
        return Vec::new();
    }
    COST_CAUSING_CLIENTS
        .iter()
        .copied()
        .filter(|client| code.contains(client))
        .collect()
}

/// Kostenverursachende Aufrufe laufen durch die Hülle `CostRecorder::metered`: In den Kanälen und
/// KI-Adaptern darf eine Datei Anbieter-Clients nur nutzen, wenn sie selbst `metered(` aufruft.
///
/// Das ist eine Textsuche und kein Beweis: Sie erkennt weder, ob der Client wirklich innerhalb
/// des Aufrufs von `metered(` genutzt wird, noch Clients unter anderem Namen.
#[test]
fn cost_causing_clients_are_only_used_through_the_hull() {
    let problems: Vec<String> = COST_CAUSING_SOURCES
        .iter()
        .map(|directory| Path::new(env!("CARGO_MANIFEST_DIR")).join(directory))
        .filter(|directory| directory.is_dir())
        .flat_map(|directory| rust_files(&directory))
        .flat_map(|file| {
            let source = std::fs::read_to_string(&file).expect("source file is readable");
            unmetered_clients_in(&source)
                .into_iter()
                .map(|client| format!("{} uses `{client}` without `metered(`", file.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        problems.is_empty(),
        "{}",
        report(
            "Cost-causing provider clients must be called through `CostRecorder::metered` (dependency rule 4, K-005):",
            &problems
        )
    );
}

#[test]
fn detects_cost_causing_clients_without_the_hull() {
    assert_eq!(
        unmetered_clients_in("let response = reqwest::Client::new().post(url).send().await?;"),
        vec!["reqwest::"]
    );
    assert_eq!(
        unmetered_clients_in("use lettre::Transport;\nuse web_push::WebPushClient;"),
        vec!["lettre::", "web_push"]
    );
}

#[test]
fn allows_cost_causing_clients_inside_the_hull() {
    let source =
        "recorder.metered(meta, async { reqwest::Client::new().post(url).send().await }).await";
    assert_eq!(unmetered_clients_in(source), Vec::<&str>::new());
    assert_eq!(
        unmetered_clients_in("fn render(mail: &Mail) -> String { mail.text() }"),
        Vec::<&str>::new()
    );
}

#[test]
fn ignores_cost_causing_clients_and_the_hull_in_comments() {
    assert_eq!(
        unmetered_clients_in("// reqwest::Client ist hier verboten\nfn run() {}"),
        Vec::<&str>::new()
    );
    assert_eq!(
        unmetered_clients_in("// metered( steht nur im Kommentar\nuse reqwest::Client;"),
        vec!["reqwest::"]
    );
}

#[test]
fn does_not_mistake_similar_names_for_the_hull() {
    assert_eq!(
        unmetered_clients_in("fn metered(x: u8) {}\nuse reqwest::Client;\nis_metered();"),
        vec!["reqwest::"]
    );
}

/// Dateien mit schreibender Operation, die bewusst keinen Verlaufseintrag schreiben (K-004).
/// Jede Ausnahme braucht eine Begründung; neue Schreiboperationen schreiben stattdessen
/// `record_change`.
const WRITE_WITHOUT_HISTORY: &[(&str, &str)] = &[
    (
        "notifications/delivery.rs",
        "Zustellläufe des Workers ändern nur den Zustand einer Zustellung, keine Fachobjekte (K-003)",
    ),
    (
        "responses/remind.rs",
        "trägt nur Erinnerungsmerker ein und meldet ein Ereignis; kein Fachobjekt ändert sich (#507)",
    ),
    (
        "teams/purge.rs",
        "keine Änderung, kein Ereignis: endgültiges Entfernen nach der Frist (#193)",
    ),
];

/// Ob die Datei eine Operation mit `Mode::Write` registriert, aber `record_change(` nie aufruft.
fn writes_without_history(source: &str) -> bool {
    let code = without_comments(source);
    code.contains("register_operation!(")
        && code.contains("MODE: Mode = Mode::Write")
        && !code.contains("record_change(")
}

/// Jede schreibende Operation hinterlässt einen Verlaufseintrag (ADR-005, K-004). Textsuche pro
/// Datei: Sie sieht nicht, ob jeder Pfad einer Operation `record_change` erreicht, fängt aber
/// die vergessene Operation.
#[test]
fn every_write_operation_records_history_or_is_an_exception() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../domain/src");
    let problems: Vec<String> = rust_files(&sources)
        .into_iter()
        .filter_map(|file| {
            let relative = file
                .strip_prefix(&sources)
                .expect("file is below the sources")
                .to_string_lossy()
                .replace('\\', "/");
            let source = std::fs::read_to_string(&file).expect("source file is readable");
            let excepted = WRITE_WITHOUT_HISTORY
                .iter()
                .any(|(path, _)| *path == relative);
            (writes_without_history(&source) && !excepted).then(|| {
                format!(
                    "{} registers a write operation without `record_change(`",
                    file.display()
                )
            })
        })
        .collect();
    assert!(
        problems.is_empty(),
        "{}",
        report(
            "Write operations must record a history entry (ADR-005, K-004) or be listed in WRITE_WITHOUT_HISTORY with a reason:",
            &problems
        )
    );
}

/// Eine Ausnahme, die keine Schreiboperation ohne Verlauf mehr betrifft, ist veraltet.
#[test]
fn history_exceptions_are_still_needed() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../domain/src");
    let stale: Vec<String> = WRITE_WITHOUT_HISTORY
        .iter()
        .filter(|(path, reason)| {
            let source = std::fs::read_to_string(sources.join(path)).unwrap_or_default();
            reason.is_empty() || !writes_without_history(&source)
        })
        .map(|(path, _)| format!("{path} is listed but needs no exception"))
        .collect();
    assert!(
        stale.is_empty(),
        "{}",
        report("Stale entries in WRITE_WITHOUT_HISTORY:", &stale)
    );
}

#[test]
fn detects_write_operations_without_history() {
    let write = "register_operation!(X);\nconst MODE: Mode = Mode::Write;\n";
    assert!(writes_without_history(write));
    assert!(!writes_without_history(&format!(
        "{write}ctx.record_change(change)?;"
    )));
    assert!(!writes_without_history(
        "register_operation!(X);\nconst MODE: Mode = Mode::Read;\n"
    ));
    assert!(writes_without_history(&format!(
        "{write}// ctx.record_change(change)?;\n"
    )));
}
