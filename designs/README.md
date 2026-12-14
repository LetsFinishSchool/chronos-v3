# designs/

Entwürfe und Design-Grundlagen für Chronos. Nicht Teil von `docs/`: nichts hier ist freigegeben, solange kein Vorschlag nach `docs/` angenommen ist.

| Pfad | Inhalt |
|---|---|
| `tokens/tokens.json` | Design-Tokens im W3C-DTCG-Format: Farben (Primitives, Hell/Dunkel), Abstände, Radien, Typografie, Schatten, Verläufe. Von Hand gepflegte Quelle der Werte. |
| `wireframes/` | Wireframes je Story als Excalidraw (siehe unten) |
| `entwurf/` | Designentwurf mit zwei Richtungen als klickbarer Prototyp (siehe unten) |

Es liegt bewusst kein Figma-Export im Repo, nur die extrahierten Werte.

## Designentwurf
[`entwurf/`](entwurf/README.md) zeigt das Erscheinungsbild als klickbaren Prototyp in zwei Richtungen. **Richtung A „Lagerfeuer“ gilt** (Wahl des Product Owners 2026-12-13, beschrieben in K-012). Richtung B „Kompass“ ist verworfen und bleibt nur zur Nachvollziehbarkeit der Entscheidung im Repo; sie ist keine Vorlage.

Wireframes zeigen weiterhin bewusst schlicht Layout und Zustände; das Aussehen kommt aus Tokens und Komponenten. Solange Richtung A dort noch nicht vollständig übernommen ist, ist [`entwurf/richtung-a/`](entwurf/richtung-a/index.html) die Referenz für das Aussehen.

## Wireframes
- Werkzeug: Excalidraw. Pro Story **eine** Datei `wireframes/S<Ticketnummer>-<kurzname>.excalidraw` mit drei beschrifteten Rahmen **Mobil 320 px**, **Tablet 768 px** und **Desktop 1280 px**; daneben der SVG-Export gleichen Namens (für Review im PR ohne Editor).
- Jeder Rahmen zeigt alle Zustände der Story (normal, leer, laden, Fehler, ohne Berechtigung).
- Farben und Abstände nur über Token-Namen (`bg.surface`, `text.brand`, `space.4`), nie über Hex-Werte.
- Das Ticket verlinkt den Pfad im Abschnitt „Hinweise“.
- **App-Rahmen:** Navigation je Größe, Kopfzeile und Staging-Band sind eine gemeinsame Komponente in S105 (`wireframes/S105-basiskomponenten.excalidraw`). Story-Wireframes zeichnen den Rahmen nur als Platzhalter mit seinem Namen und zeigen den Inhalt in der mittigen Spalte (`size.content-max`).
- **Dialoge:** unter 768 px (`breakpoint.tablet`) als Bottom Sheet, ab 768 px mittig als Dialog.

### Fehlende Komponenten
Fehlt für eine Story eine Komponente, entscheidet der Wireframe-Task selbst, ohne Rückfrage und ohne vorgeschalteten Design-System-Task. Fehlende **Tokens** bleiben ein eigener Task davor.

1. **Erst suchen.** Geht das Ziel mit einer vorhandenen Komponente, einer Variante oder einer Kombination mehrerer? Dann wird nichts angelegt.
2. **Echter Mehrwert** liegt vor, wenn mindestens eines zutrifft: das Muster kehrt in mehreren Bildschirmen oder Stories wieder (auch absehbar); ohne Komponente bräuchte jede Stelle eine eigene Sonderlösung, die Bedienung, Barrierefreiheit oder Einheitlichkeit verschlechtert; sie bündelt Zustände und Verhalten, die sonst jede Stelle neu zeichnen müsste. Reine Optik oder eine einmalige Anordnung ist keine Komponente und wird direkt im Story-Wireframe gezeichnet.
3. **Anlegen.** Die Komponente kommt als eigener Zeichner und Abschnitt (Rahmen mit Zuständen und Anmerkung) in `wireframes/generator/S105-basiskomponenten.py`; `S105-basiskomponenten.excalidraw` und `.svg` werden neu erzeugt. Der Story-Wireframe ruft den Zeichner auf, er kopiert ihn nicht. Es gelten nur vorhandene Tokens, `check.py` muss grün sein.
4. **Im PR** steht der Abschnitt „Neue Komponenten“, auch als „keine“. Je neuer Komponente: Name und Fundort in S105; **Wert** (welches Problem sie löst, wo sie gebraucht wird); **betrachtete Alternativen** (mindestens: vorhandene Komponente oder Variante, und „im Wireframe gezeichnet, keine Komponente“) mit Grund, warum sie nicht genügen.
5. **Svelte-Umsetzung** ist nicht Teil des Wireframe-Tasks. Die Liste im PR ist die Grundlage für einen Folge-Task im Komponentenprojekt (`frontend/app/src/lib/components/`), der vor den Bildschirm-Tasks steht.
