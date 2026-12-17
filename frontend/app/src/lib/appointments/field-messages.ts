import { t } from "#lib/i18n";
import { DESCRIPTION_MAX_CHARS, LOCATION_MAX_CHARS, TITLE_MAX_CHARS, type FieldError, type FormErrors, type FormField } from "./form";

const MESSAGES = (ranged: boolean): Record<FormField, Partial<Record<FieldError, () => string>>> => ({
  title: {
    required: () => t("appointment-title-error-required"),
    "too-long": () => t("appointment-title-error-too-long", { max: TITLE_MAX_CHARS }),
  },
  team: { required: () => t("appointment-team-error-required") },
  start: { required: () => t(ranged ? "appointment-start-error-required" : "appointment-point-error-required") },
  end: { required: () => t("appointment-end-error-required"), "not-after-start": () => t("appointment-end-error-before-start") },
  location: { "too-long": () => t("appointment-location-error-too-long", { max: LOCATION_MAX_CHARS }) },
  description: { "too-long": () => t("appointment-description-error-too-long", { max: DESCRIPTION_MAX_CHARS }) },
});

/** Meldung zum Fehler eines Feldes; `ranged` unterscheidet „Beginn“ von „Zeitpunkt“. */
export function fieldMessage(errors: FormErrors, field: FormField, ranged: boolean): string | undefined {
  const error = errors[field];
  return error ? MESSAGES(ranged)[field][error]?.() : undefined;
}
