import {
  createGuestClient,
  GuestNameError,
  guestFailure,
  nameProblem,
  returnLinkUrl,
  takeTokenFromFragment,
  type GuestClient,
  type GuestLinkKind,
  type NameProblem,
} from "@chronos/api";

/** Welche Seite des Einstiegs läuft: Gast-Link, Team-Beitritt oder Rückkehr-Link. */
export type GuestPage = "entry" | "join" | "return";

export type Link = { kind: GuestLinkKind; title: string; guestsOnly: boolean };

export type View =
  | { name: "loading" }
  | { name: "invalid" }
  | { name: "unavailable" }
  | { name: "choice"; link: Link }
  | { name: "name"; link: Link; canGoBack: boolean }
  | { name: "ready" };

type Environment = {
  client?: GuestClient;
  location: { hash: string; pathname: string; search: string; origin: string };
  history: { replaceState(data: unknown, unused: string, url?: string | URL | null): void };
  copyText?: (text: string) => Promise<void>;
};

export type CopyState = "idle" | "copied" | "failed";

/**
 * Zustand der Gastseiten. Token und Rückkehr-Token leben nur in diesem Objekt (nicht in
 * `localStorage`, `sessionStorage` oder Cookies der Seite): Das Fragment ist nach dem Lesen
 * aus der Adresszeile entfernt, der Rückkehr-Token kommt einmal vom Server.
 */
export function createGuestFlow(page: GuestPage, env: Environment) {
  const client = env.client ?? createGuestClient();
  const token = takeTokenFromFragment(env.location, env.history);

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
    start,
    continueAsGuest,
    goBack,
    submit,
    copyReturnLink,
    renewReturnLink,
  };
}

export type GuestFlow = ReturnType<typeof createGuestFlow>;
