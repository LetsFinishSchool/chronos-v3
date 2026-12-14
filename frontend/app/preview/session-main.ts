import { mount } from "svelte";
import "#lib/tokens/tokens.css";
import "#lib/tokens/fonts.css";
import SessionPreview from "./SessionPreview.svelte";

mount(SessionPreview, { target: document.body });
