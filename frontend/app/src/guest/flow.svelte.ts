import {
  createGuestClient,
  createJoinClient,
  createJoinStash,
  GuestNameError,
  guestFailure,
  JOIN_PATH,
  joinFailure,
  nameProblem,
  returnLinkUrl,
  takeTokenFromFragment,
  type GuestClient,
  type GuestLinkKind,
  type JoinClient,
  type JoinStash,
  type NameProblem,
} from "@chronos/api";

/** So lange bleibt die Meldung „Du bist jetzt Mitglied“ stehen, bevor die Seite zur Team-Seite weiterleitet. */
export const REDIRECT_DELAY_MS = 1500;

export const teamPath = (teamId: string) => `/teams/${teamId}`;

const loginUrl = (returnTo: string) => `/auth/login?return_to=${encodeURIComponent(returnTo)}`;

/** Welche Seite des Einstiegs läuft: Gast-Link, Team-Beitritt oder Rückkehr-Link. */
export type GuestPage = "entry" | "join" | "return";

export type Link = { kind: GuestLinkKind; title: string; guestsOnly: boolean };

export type View =
  | { name: "loading" }
  | { name: "invalid" }
  | { name: "unavailable" }
  | { name: "choice"; link: Link }
  | { name: "name"; link: Link; canGoBack: boolean }
  /** Angemeldet: ein Knopf bis zum Beitritt. */
  | { name: "account"; link: Link; accountName: string | null }
  /** Beitritt mit Konto zu einem Unter-Team: abgelehnt, nur der Gast-Weg bleibt. */
  | { name: "denied"; link: Link }
  | { name: "joined"; link: Link; teamId: string; alreadyMember: boolean }
  | { name: "ready" };

type Environment = {
  client?: GuestClient;
  location: { hash: string; pathname: string; search: string; origin: string };
  history: { replaceState(data: unknown, unused: string, url?: string | URL | null): void };
  copyText?: (text: string) => Promise<void>;
  join?: JoinClient;
  /** Umweg-Speicher für das Token während der Anmeldung; ohne Angabe `sessionStorage`. */
  stash?: JoinStash;
  /** Wechselt die Seite (Anmeldung, Team-Seite); ohne Angabe `location.assign`. */
  navigate?: (url: string) => void;
  redirectDelayMs?: number;
};

function browserStash(): JoinStash {
  let store: Storage | undefined;
  try {
    store = window.sessionStorage;
  } catch {
    store = undefined;
  }
  return createJoinStash(store);
}

export type CopyState = "idle" | "copied" | "failed";

/**
 * Zustand der Gastseiten. Token und Rückkehr-Token leben nur in diesem Objekt (nicht in
 * `localStorage`, `sessionStorage` oder Cookies der Seite): Das Fragment ist nach dem Lesen
 * aus der Adresszeile entfernt, der Rückkehr-Token kommt einmal vom Server.
 */
export function createGuestFlow(page: GuestPage, env: Environment) {
  const client = env.client ?? createGuestClient();
  const join = env.join ?? createJoinClient();
  const navigate = env.navigate ?? ((url: string) => window.location.assign(url));
  const fromFragment = takeTokenFromFragment(env.location, env.history);
  // Der Umweg-Speicher wird auf der Beitrittsseite immer geleert; ein Token im Link geht dem gespeicherten vor.
  const stash = page === "join" ? (env.stash ?? browserStash()) : undefined;
  const fromStash = stash?.take();
  const token = fromFragment ?? fromStash;

  let view = $state<View>({ name: "loading" });
  let link = $state<Link | undefined>(undefined);
  let name = $state("");
  let problem = $state<NameProblem | undefined>(undefined);
  let saving = $state(false);
  let saveFailed = $state(false);
  let returnToken = $state<string | undefined>(undefined);
  let copy = $state<CopyState>("idle");
  let renewing = $state(false);
  let renewFailed = $state(false);
  let leaving = $state(false);
  let joining = $state(false);
  let joinFailed = $state(false);

  const returnUrl = $derived(returnToken === undefined ? undefined : returnLinkUrl(env.location.origin, returnToken));

  function enterName(found: Link) {
    const choiceFirst = page === "join" && found.kind === "team" && !found.guestsOnly;
    view = choiceFirst ? { name: "choice", link: found } : { name: "name", link: found, canGoBack: false };
  }

  function fail(error: unknown) {
    view = { name: guestFailure(error) === "invalid_link" ? "invalid" : "unavailable" };
  }

  async function start() {
    view = { name: "loading" };
    if (token === undefined) {
      view = { name: "invalid" };
      return;
    }
    try {
      if (page === "return") {
        await client.returnWithToken(token);
        view = { name: "ready" };
        return;
      }
      if (page === "join") {
        const account = await join.account();
        if (account.signedIn) {
          const preview = await join.preview(token);
          link = { kind: "team", title: preview.teamName, guestsOnly: preview.guestsOnly };
          view = preview.guestsOnly ? { name: "denied", link } : { name: "account", link, accountName: account.name };
          return;
        }
      }
      const session = await client.session(token);
      if (session.state === "ready") {
        returnToken = session.returnToken;
        view = { name: "ready" };
        return;
      }
      link = { kind: session.kind, title: session.title, guestsOnly: session.guestsOnly };
      enterName(link);
    } catch (error) {
      fail(error);
    }
  }

  function continueAsGuest() {
    if (view.name === "choice") view = { name: "name", link: view.link, canGoBack: true };
    else if (view.name === "denied") view = { name: "name", link: view.link, canGoBack: false };
  }

  /** Das Fragment geht über die Anmeldung verloren; das Token wartet im Umweg-Speicher und wird bei der Rückkehr gelöscht. */
  function continueWithAccount() {
    if (view.name !== "choice" || token === undefined || leaving) return;
    leaving = true;
    stash?.keep(token);
    navigate(loginUrl(JOIN_PATH));
  }

  /** Die Seite kommt aus dem Zurück-Verlauf des Browsers (bfcache) zurück, etwa nach einem Abbruch der Anmeldung: Der Umweg ist beendet. */
  function resume() {
    if (!leaving) return;
    leaving = false;
    stash?.drop();
  }

  async function joinTeam() {
    if (view.name !== "account" || token === undefined || joining) return;
    const current = view.link;
    joining = true;
    joinFailed = false;
    try {
      const result = await join.redeem(token);
      view = { name: "joined", link: current, teamId: result.teamId, alreadyMember: !result.joined };
      if (result.joined) setTimeout(() => navigate(teamPath(result.teamId)), env.redirectDelayMs ?? REDIRECT_DELAY_MS);
    } catch (error) {
      const failure = joinFailure(error);
      if (failure === "invalid_link") view = { name: "invalid" };
      else if (failure === "guests_only") view = { name: "denied", link: current };
      else if (failure === "signed_out") view = { name: "choice", link: current };
      else joinFailed = true;
    } finally {
      joining = false;
    }
  }

  function goBack() {
    if (view.name === "name" && view.canGoBack) view = { name: "choice", link: view.link };
  }

  async function submit() {
    if (token === undefined || saving || view.name !== "name") return;
    problem = nameProblem(name);
    saveFailed = false;
    if (problem !== undefined) return;
    saving = true;
    try {
      const session = await client.session(token, name.trim());
      if (session.state === "ready") {
        returnToken = session.returnToken;
        view = { name: "ready" };
      } else {
        saveFailed = true;
      }
    } catch (error) {
      if (error instanceof GuestNameError) problem = error.problem;
      else if (guestFailure(error) === "invalid_link") view = { name: "invalid" };
      else saveFailed = true;
    } finally {
      saving = false;
    }
  }

  async function copyReturnLink() {
    if (returnUrl === undefined) return;
    try {
      await (env.copyText ?? ((text: string) => navigator.clipboard.writeText(text)))(returnUrl);
      copy = "copied";
    } catch {
      copy = "failed";
    }
  }

  async function renewReturnLink() {
    if (renewing) return;
    renewing = true;
    renewFailed = false;
    try {
      returnToken = await client.newReturnLink();
      copy = "idle";
    } catch (error) {
      if (guestFailure(error) === "invalid_link") view = { name: "invalid" };
      else renewFailed = true;
    } finally {
      renewing = false;
    }
  }

  return {
    get view() {
      return view;
    },
    get name() {
      return name;
    },
    set name(value: string) {
      name = value;
      if (problem !== undefined) problem = undefined;
    },
    get problem() {
      return problem;
    },
    get saving() {
      return saving;
    },
    get saveFailed() {
      return saveFailed;
    },
    get returnUrl() {
      return returnUrl;
    },
    get copy() {
      return copy;
    },
    get renewing() {
      return renewing;
    },
    get renewFailed() {
      return renewFailed;
    },
    get leaving() {
      return leaving;
    },
    get joining() {
      return joining;
    },
    get joinFailed() {
      return joinFailed;
    },
    start,
    continueAsGuest,
    continueWithAccount,
    resume,
    joinTeam,
    goBack,
    submit,
    copyReturnLink,
    renewReturnLink,
  };
}

export type GuestFlow = ReturnType<typeof createGuestFlow>;
