import { mount } from "svelte";
import "./guest.css";
import { createGuestFlow, type GuestPage } from "./flow.svelte";
import GuestApp from "./GuestApp.svelte";
import { useBrowserLanguage } from "./i18n";

// Die HTML-Seite nennt per `data-page`, welche Gastseite läuft; einen Router gibt es nicht (ADR-007 Variante A).
const PAGES: readonly GuestPage[] = ["entry", "join", "return"];
const page = PAGES.find((name) => name === document.body.dataset.page);
if (!page) throw new Error(`Unbekannte Gastseite: ${document.body.dataset.page}`);
useBrowserLanguage();
const flow = createGuestFlow(page, { location, history });
mount(GuestApp, { target: document.body, props: { flow, page } });
void flow.start();
