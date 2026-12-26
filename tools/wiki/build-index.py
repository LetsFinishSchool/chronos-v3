#!/usr/bin/env python3
"""Erzeugt wiki/index.md aus dem Frontmatter der Wiki-Seiten.

Aufruf:  python3 -I tools/wiki/build-index.py           schreibt wiki/index.md
         python3 -I tools/wiki/build-index.py --check   prüft nur, schreibt nichts

Jede Seite braucht `title`, `type` und `description` (ein Satz, einzeilig, in Anführungszeichen).
Ausgenommen sind README.md, log/, index.md und Dateien mit führendem Unterstrich (Vorlagen).
Exit 1, wenn eine Seite ein Pflichtfeld nicht hat. Hintergrund: wiki/lessons/index-wird-erzeugt.md
"""
import re
import sys
from pathlib import Path

WIKI = Path(__file__).resolve().parents[2] / "wiki"
INDEX = WIKI / "index.md"

# Reihenfolge und Überschriften der Gruppen im Index.
GROUPS = [
    ("concept", "Konzepte"),
    ("code", "Code"),
    ("decision", "Entscheidungen"),
    ("lesson", "Lektionen"),
    ("ticket", "Tickets"),
    ("status", "Berichte"),
    ("proposal", "Vorschläge an `docs/`"),
]

# Einträge ohne Markdown-Seite: (Pfad relativ zu wiki/, Titel, Typ, Beschreibung).
EXTRA_ENTRIES = [
    (
        "diagramme/crate-zuschnitt.excalidraw",
        "Crate-Zuschnitt (Diagramm)",
        "concept",
        "Acht Crates mit erlaubten und verbotenen Kanten zu `docs/arc42/05-bausteine/02-crate-zuschnitt.md` "
        "(Excalidraw, SVG-Vorschau, Skript `crate-zuschnitt.py`).",
    ),
]

HEADER = """# Wiki-Index

Agenten: zuerst hier lesen. Eine Zeile pro Seite, nach Typ gruppiert.

Erzeugt von `tools/wiki/build-index.py` aus dem Frontmatter der Seiten, nicht eingecheckt und nicht von Hand zu ändern. Beschreibung ändern: `description` im Frontmatter der Seite.
"""


def is_page(path):
    rel = path.relative_to(WIKI)
    return (
        path.suffix == ".md"
        and path.name not in ("README.md", "index.md")
        and not path.name.startswith("_")
        and rel.parts[0] != "log"
    )


def parse_frontmatter(text):
    lines = text.split("\n")
    if not lines or lines[0].strip() != "---":
        return None
    fields = {}
    for line in lines[1:]:
        if line.strip() == "---":
            return fields
        m = re.match(r"^([A-Za-z][\w-]*):[ \t]*(.*?)\s*$", line)
        if m:
            fields[m.group(1)] = unquote(m.group(2))
    return None


def unquote(value):
    if len(value) >= 2 and value[0] == '"' and value[-1] == '"':
        return re.sub(r'\\(["\\])', r"\1", value[1:-1])
    if len(value) >= 2 and value[0] == "'" and value[-1] == "'":
        return value[1:-1].replace("''", "'")
    return value


def collect():
    entries, problems = [], []
    known_types = {t for t, _ in GROUPS}
    for path in sorted(WIKI.rglob("*.md")):
        if not is_page(path):
            continue
        rel = path.relative_to(WIKI).as_posix()
        fields = parse_frontmatter(path.read_text(encoding="utf-8"))
        if fields is None:
            problems.append(f"{rel}: Frontmatter fehlt oder nicht mit --- geschlossen")
            continue
        missing = [k for k in ("title", "type", "description") if not fields.get(k)]
        if missing:
            problems.append(f"{rel}: {', '.join(missing)} fehlt")
            continue
        if fields["type"] not in known_types:
            problems.append(f"{rel}: unbekannter type '{fields['type']}'")
            continue
        if fields["description"] in (">", "|", ">-", "|-"):
            problems.append(f"{rel}: description muss einzeilig sein")
            continue
        entries.append((rel, fields["title"], fields["type"], fields["description"]))
    return entries + EXTRA_ENTRIES, problems


def render(entries):
    out = [HEADER]
    for type_, heading in GROUPS:
        group = sorted((e for e in entries if e[2] == type_), key=lambda e: e[0])
        if not group:
            continue
        out.append(f"## {heading}")
        out.extend(f"- [{title}]({rel}): {desc}" for rel, title, _, desc in group)
        out.append("")
    return "\n".join(out)


def main(argv):
    check = "--check" in argv
    entries, problems = collect()
    if problems:
        print("Wiki-Seiten mit unvollständigem Frontmatter:", file=sys.stderr)
        for p in problems:
            print(f"  {p}", file=sys.stderr)
        return 1
    if check:
        return 0
    text = render(entries)
    if not INDEX.exists() or INDEX.read_text(encoding="utf-8") != text:
        INDEX.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
