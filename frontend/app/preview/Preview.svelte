<script lang="ts">
  import { Check, CircleX, Clock, Ellipsis, Flag, Sparkles, Trash2, TriangleAlert } from "@lucide/svelte";
  import ActionMenu from "#lib/components/ActionMenu.svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Button from "#lib/components/Button.svelte";
  import Card from "#lib/components/Card.svelte";
  import Checkbox from "#lib/components/Checkbox.svelte";
  import CounterTextArea from "#lib/components/CounterTextArea.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import IconButton from "#lib/components/IconButton.svelte";
  import List from "#lib/components/List.svelte";
  import MessageBubble from "#lib/components/MessageBubble.svelte";
  import RadioGroup from "#lib/components/RadioGroup.svelte";
  import Select from "#lib/components/Select.svelte";
  import TextArea from "#lib/components/TextArea.svelte";
  import TextField from "#lib/components/TextField.svelte";

  const variants = [
    { variant: "primary", label: "Primär" },
    { variant: "secondary", label: "Sekundär" },
    { variant: "danger", label: "Gefahr" },
  ] as const;

  const badges = [
    { variant: "neutral", text: "Entwurf", icon: Clock },
    { variant: "brand", text: "Neu", icon: Sparkles },
    { variant: "success", text: "Zugesagt", icon: Check },
    { variant: "warning", text: "Ausstehend", icon: TriangleAlert },
    { variant: "danger", text: "Abgesagt", icon: CircleX },
  ] as const;

  const alerts = [
    { variant: "info", text: "Der Termin wurde verschoben." },
    { variant: "success", text: "Die Rückmeldung ist gespeichert." },
    { variant: "warning", text: "Es fehlen noch Rückmeldungen." },
    { variant: "danger", text: "Die Rückmeldung konnte nicht gespeichert werden." },
  ] as const;

  const events = [
    { title: "Probe am Samstag", when: "Sa, 5. Dezember, 10:00" },
    { title: "Leitungsrunde", when: "Di, 8. Dezember, 19:30" },
    { title: "Aufbau Sommerfest", when: "Fr, 11. Dezember, 17:00" },
  ];

  const groups = [
    { value: "leitung", label: "Leitung" },
    { value: "team", label: "Team" },
    { value: "alle", label: "Alle" },
  ];

  const answers = [
    { value: "yes", label: "Zusagen" },
    { value: "no", label: "Absagen" },
  ];

  const systemMessages = [
    { kind: "moved", time: "Fr 11. Dez, 18:42", text: "Termin verschoben: Mo, 14. Dez, 19:00 → Di, 15. Dez, 19:30 Uhr (Europe/Berlin)" },
    { kind: "place", time: "Fr 11. Dez, 18:44", text: "Ort geändert: Gemeindehaus St. Markus → Pfarrsaal" },
    { kind: "cancelled", time: "Sa 12. Dez, 08:05", text: "Termin entfällt" },
    { kind: "reinstated", time: "Sa 12. Dez, 10:20", text: "Termin findet wieder statt" },
  ] as const;

  const COUNTER_LIMIT = 2000;
  const nearLimit = "Hallo zusammen. ".repeat(117);
  const overLimit = "Hallo zusammen. ".repeat(127);

  const menuItems = [
    { label: "Bearbeiten", onselect: () => clicks++ },
    { label: "Melden", icon: Flag, onselect: () => clicks++ },
    { label: "Löschen", icon: Trash2, destructive: true, onselect: () => clicks++ },
  ];

  const menuItemsDisabled = [
    { label: "Bearbeiten", onselect: () => clicks++ },
    { label: "Gemeldet", icon: Flag, disabled: true, hint: "Du hast diese Nachricht schon gemeldet.", onselect: () => clicks++ },
  ];

  let dialogOpen = $state(false);
  let stackedOpen = $state(false);
  let stackedBusyOpen = $state(false);
  let reminder = $state(false);
  let answer = $state<string | undefined>(undefined);
  let name = $state("");
  let note = $state("");
  let message = $state("");
  let draft = $state("Hallo zusammen, ich bringe Kuchen mit.");
  let group = $state("");
  let clicks = $state(0);
  let closed = $state(0);
</script>

<main>
  <h1>Vorschau Basiskomponenten</h1>
  <p>
    Klicks: <output aria-label="Klicks">{clicks}</output>, geschlossen:
    <output aria-label="Geschlossen">{closed}</output>
  </p>

  <section aria-labelledby="h-button">
    <h2 id="h-button">Button</h2>
    {#each variants as { variant, label }}
      <div class="row">
        <Button {variant} onclick={() => clicks++}>{label}</Button>
        <Button {variant} disabled onclick={() => clicks++}>{label} deaktiviert</Button>
        <Button {variant} loading onclick={() => clicks++}>{label} lädt …</Button>
      </div>
    {/each}
    <div class="row focus-demo">
      {#each variants as { variant, label }}
        <Button {variant} onclick={() => clicks++}>{label} Fokus</Button>
      {/each}
    </div>
  </section>

  <section aria-labelledby="h-badge">
    <h2 id="h-badge">Badge</h2>
    <div class="row">
      {#each badges as { variant, text }}
        <Badge {variant}>{text}</Badge>
      {/each}
    </div>
    <div class="row">
      {#each badges as { variant, text, icon }}
        <Badge {variant} {icon}>{text} mit Symbol</Badge>
      {/each}
    </div>
  </section>

  <section aria-labelledby="h-alert">
    <h2 id="h-alert">Alert</h2>
    <div class="stack">
      {#each alerts as { variant, text }}
        <Alert {variant} onclose={() => closed++}>{text} (mit Schließen)</Alert>
        <Alert {variant}>{text} (ohne Schließen)</Alert>
      {/each}
    </div>
  </section>

  <section aria-labelledby="h-card">
    <h2 id="h-card">Karte</h2>
    <div class="stack">
      <Card title="Probe am Samstag">Beginn um 10:00 Uhr im Gemeindehaus. Bitte bis Donnerstag zu- oder absagen.</Card>
      <Card title="Probe am Samstag mit Aktion">
        Beginn um 10:00 Uhr im Gemeindehaus. Bitte bis Donnerstag zu- oder absagen.
        {#snippet action()}
          <Button variant="secondary" onclick={() => clicks++}>Abbrechen</Button>
        {/snippet}
      </Card>
    </div>
  </section>

  <section aria-labelledby="h-list">
    <h2 id="h-list">Liste</h2>
    <div class="stack">
      <List items={events} emptyText="Keine Einträge.">
        {#snippet item(event)}
          <div>{event.title}</div>
          <div class="detail">{event.when}</div>
        {/snippet}
      </List>
      <List items={[]} emptyText="Keine Einträge.">
        {#snippet item()}{/snippet}
      </List>
      <List items={[]} emptyText="Keine Einträge." loading>
        {#snippet item()}{/snippet}
      </List>
    </div>
  </section>

  <section aria-labelledby="h-fields">
    <h2 id="h-fields">Eingabefelder</h2>
    <div class="fields">
      <TextField label="Name" bind:value={name} placeholder="Vor- und Nachname" autocomplete="name" required />
      <TextField label="Name mit Hinweis" value="Anna" hint="Wird in der Teamliste angezeigt." />
      <TextField label="Name deaktiviert" value="Anna" disabled />
      <TextField label="Name mit Fehler" value="" error="Bitte einen Namen eingeben." required />

      <TextArea label="Notiz" bind:value={note} />
      <TextArea label="Notiz mit Hinweis" hint="Höchstens 500 Zeichen." />
      <TextArea label="Notiz deaktiviert" value="Keine Änderung möglich." disabled />
      <TextArea label="Notiz mit Fehler" value="Zu lang" error="Die Notiz ist zu lang." />

      <Checkbox label="Erinnerung per E-Mail" bind:checked={reminder} />
      <Checkbox label="Erinnerung mit Hinweis" hint="Einen Tag vor dem Termin." checked />
      <Checkbox label="Erinnerung deaktiviert" disabled />
      <Checkbox label="Erinnerung deaktiviert und gewählt" disabled checked />
      <Checkbox label="Erinnerung mit Fehler" error="Bitte bestätigen." required />

      <RadioGroup label="Rückmeldung" options={answers} bind:value={answer} required />
      <RadioGroup label="Rückmeldung mit Hinweis" options={answers} hint="Gilt für diesen Termin." value="yes" />
      <RadioGroup label="Rückmeldung deaktiviert" options={answers} disabled value="no" />
      <RadioGroup label="Rückmeldung mit Fehler" options={answers} error="Bitte eine Antwort wählen." required />

      <Select label="Gruppe" options={groups} placeholder="Bitte wählen" bind:value={group} />
      <Select label="Gruppe mit Hinweis" options={groups} placeholder="Bitte wählen" hint="Bestimmt, wer den Termin sieht." />
      <Select label="Gruppe deaktiviert" options={groups} value="team" disabled />
      <Select label="Gruppe mit Fehler" options={groups} placeholder="Bitte wählen" error="Bitte eine Gruppe wählen." required />
    </div>
  </section>

  <section aria-labelledby="h-counter">
    <h2 id="h-counter">Textbereich mit Zähler</h2>
    <div class="fields">
      <CounterTextArea label="Nachricht" maxLength={20} bind:value={message} placeholder="Nachricht schreiben …" />
      <CounterTextArea label="Nachricht mit Text" maxLength={COUNTER_LIMIT} bind:value={draft} />
      <CounterTextArea label="Nachricht nahe am Limit" maxLength={COUNTER_LIMIT} value={nearLimit} />
      <CounterTextArea label="Nachricht über dem Limit" maxLength={COUNTER_LIMIT} value={overLimit} />
      <CounterTextArea label="Nachricht mit Fehler" maxLength={COUNTER_LIMIT} error="Bitte eine Nachricht eingeben." />
      <CounterTextArea label="Nachricht mit Hinweis" maxLength={COUNTER_LIMIT} hint="Sichtbar für alle Eingeladenen." />
      <CounterTextArea label="Nachricht deaktiviert" maxLength={COUNTER_LIMIT} value="Keine Änderung möglich." disabled />
    </div>
  </section>

  <section aria-labelledby="h-bubble">
    <h2 id="h-bubble">Nachrichtenblase</h2>
    {#snippet more()}
      <IconButton label="Weitere Aktionen" onclick={() => clicks++}><Icon icon={Ellipsis} size="lg" /></IconButton>
    {/snippet}
    <ul class="messages">
      <li>
        <MessageBubble variant="other" name="Emma Brandt" time="09:15" datetime="2026-12-11T09:15" menu={more}>
          Ich bringe Kuchen mit.{"\n"}Kann jemand die Getränke übernehmen?
        </MessageBubble>
      </li>
      <li>
        <MessageBubble variant="own" time="09:18" datetime="2026-12-11T09:18" menu={more}>Getränke übernehme ich.</MessageBubble>
      </li>
      <li>
        <MessageBubble variant="other" time="09:21" datetime="2026-12-11T09:21" menu={more}>Bin etwas später da.</MessageBubble>
      </li>
      <li>
        <MessageBubble variant="other" name="Jonas Keller" time="09:30" datetime="2026-12-11T09:30" reported menu={more}>
          Das ist doch Quatsch.
        </MessageBubble>
      </li>
      <li><MessageBubble variant="deleted" /></li>
      {#each systemMessages as { kind, time, text }}
        <li><MessageBubble variant="system" {kind} {time}>{text}</MessageBubble></li>
      {/each}
    </ul>
  </section>

  <section aria-labelledby="h-menu">
    <h2 id="h-menu">Aktionsmenü</h2>
    <div class="row">
      <ActionMenu label="Aktionen" items={menuItems} />
      <ActionMenu label="Aktionen mit gesperrtem Eintrag" items={menuItemsDisabled} />
    </div>
    <div class="row end">
      <ActionMenu label="Aktionen am rechten Rand" items={menuItems} />
    </div>
  </section>

  <section aria-labelledby="h-dialog">
    <h2 id="h-dialog">Dialog</h2>
    <Button variant="secondary" onclick={() => (dialogOpen = true)}>Dialog öffnen</Button>
    <Dialog bind:open={dialogOpen} title="Termin absagen?">
      Alle Eingeladenen erhalten eine Nachricht. Das lässt sich nicht rückgängig machen.
      {#snippet actions()}
        <Button variant="secondary" onclick={() => (dialogOpen = false)}>Abbrechen</Button>
        <Button
          variant="danger"
          onclick={() => {
            clicks++;
            dialogOpen = false;
          }}>Absagen</Button
        >
      {/snippet}
    </Dialog>

    <h3 id="h-stacked">Gestapelte Aktionen</h3>
    <div class="row">
      <Button variant="secondary" onclick={() => (stackedOpen = true)}>Gestapelte Aktionen öffnen</Button>
      <Button variant="secondary" onclick={() => (stackedBusyOpen = true)}>Gestapelte Aktionen laden öffnen</Button>
    </div>
    <Dialog bind:open={stackedOpen} title="Team löschen?" stackedActions>
      Die Beschriftung der Haupt-Aktion nennt das Ergebnis und wird dadurch lang.
      {#snippet primaryAction()}
        <Button
          variant="danger"
          onclick={() => {
            clicks++;
            stackedOpen = false;
          }}>Team und 3 Unter-Teams endgültig löschen</Button
        >
      {/snippet}
      {#snippet secondaryAction()}
        <Button variant="secondary" onclick={() => (stackedOpen = false)}>Abbrechen</Button>
      {/snippet}
    </Dialog>
    <Dialog bind:open={stackedBusyOpen} title="Team wird gelöscht" stackedActions busy>
      Die Aktion läuft, bis dahin lässt sich der Dialog nicht schließen.
      {#snippet primaryAction()}
        <Button variant="danger" loading>Lädt …</Button>
      {/snippet}
      {#snippet secondaryAction()}
        <Button variant="secondary" disabled>Abbrechen</Button>
      {/snippet}
    </Dialog>
  </section>
</main>

<style>
  :global(body) {
    margin: 0;
    background: var(--bg-page);
    color: var(--text-primary);
    font-family: var(--typography-family), sans-serif;
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  main {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-6) var(--space-4);
  }

  h1 {
    margin: 0 0 var(--space-4);
    font-family: var(--typography-heading-h1-font-family), sans-serif;
    font-size: var(--typography-heading-h1-font-size);
    line-height: var(--typography-heading-h1-line-height);
  }

  h2 {
    margin: var(--space-8) 0 var(--space-4);
    font-family: var(--typography-heading-h2-font-family), sans-serif;
    font-size: var(--typography-heading-h2-font-size);
    line-height: var(--typography-heading-h2-line-height);
  }

  p {
    color: var(--text-secondary);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  /* Fokus lässt sich nicht statisch zeigen; dies spiegelt den Fokusrahmen der Komponente (Wireframe S105, Zustand „Fokus“). */
  .focus-demo :global(button) {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .end {
    justify-content: flex-end;
  }

  .fields {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .messages {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .detail {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }
</style>
