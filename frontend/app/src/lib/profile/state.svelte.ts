import type { Profile, UpdateProfileResult } from "./api";

export type ProfileStatus = "idle" | "loading" | "ready" | "error";

export type ProfileDeps = {
  get: () => Promise<Profile>;
  update: (displayName: string, language: string | null) => Promise<UpdateProfileResult>;
  /** Setzt die Oberflächensprache; `null` heißt Browsersprache, ein Tag ohne Katalog bleibt wirkungslos. */
  applyLanguage: (language: string | null, options: { fromStorage: boolean }) => void;
};

/**
 * Das Profil der angemeldeten Person im Seitenzustand: Konto-Menü und Profilseite lesen denselben Namen.
 * Eine Ladeantwort, die vor einem Speichern abgeschickt wurde, wird verworfen, damit sie das Gespeicherte nicht überschreibt.
 */
export function createProfileState(deps: ProfileDeps) {
  const state = $state<{ status: ProfileStatus; displayName: string | null; language: string | null }>({
    status: "idle",
    displayName: null,
    language: null,
  });
  let saves = 0;
  let inflight: Promise<void> | undefined;

  function show(profile: Profile) {
    state.displayName = profile.displayName;
    state.language = profile.language;
  }

  async function run(): Promise<void> {
    const startedAt = saves;
    // Ein erneutes Laden bei schon bekanntem Profil lässt das Formular stehen.
    if (state.status !== "ready") state.status = "loading";
    try {
      const profile = await deps.get();
      if (startedAt !== saves) return;
      show(profile);
      deps.applyLanguage(profile.language, { fromStorage: true });
      state.status = "ready";
    } catch {
      if (startedAt === saves && state.status !== "ready") state.status = "error";
    }
  }

  /** Lädt das Profil; gleichzeitige Aufrufe teilen sich eine Anfrage. Ein Fehler setzt nur den Status. */
  function load(): Promise<void> {
    inflight ??= run().finally(() => {
      inflight = undefined;
    });
    return inflight;
  }

  return {
    state,
    load,
    /** Einmal beim Start der angemeldeten Oberfläche. */
    start(): void {
      if (state.status === "idle") void load();
    },
    async save(displayName: string, language: string | null): Promise<UpdateProfileResult> {
      saves += 1;
      const result = await deps.update(displayName, language);
      if (result.kind === "saved") {
        show(result.profile);
        deps.applyLanguage(result.profile.language, { fromStorage: false });
        state.status = "ready";
      }
      return result;
    },
  };
}
