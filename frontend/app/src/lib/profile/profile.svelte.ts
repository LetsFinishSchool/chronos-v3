import { availableLanguages, setLanguage, useBrowserLanguage } from "#lib/i18n";
import { getProfile, updateProfile } from "./api";
import { createProfileState } from "./state.svelte";

const profileState = createProfileState({
  get: () => getProfile(),
  update: updateProfile,
  // Ein gespeicherter Wert ohne Katalog (nur Deutsch und Englisch haben einen) stört nichts: Es bleibt bei der Browsersprache.
  applyLanguage: (language, { fromStorage }) => {
    if (language === null) {
      if (!fromStorage) useBrowserLanguage();
    } else if (availableLanguages().includes(language)) {
      setLanguage(language);
    }
  },
});

export const profile = profileState.state;
export const loadProfile = profileState.load;
export const startProfile = () => profileState.start();
export const saveProfile = profileState.save;
