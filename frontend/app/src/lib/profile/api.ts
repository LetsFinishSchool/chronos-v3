import { ApiError, call } from "@chronos/api";
import type { CallOptions } from "@chronos/api";
import type { NameError } from "./form";

export type Profile = { displayName: string | null; language: string | null };

export async function getProfile(options?: CallOptions): Promise<Profile> {
  const { display_name, language } = await call("person.get_profile", {}, options);
  return { displayName: display_name, language };
}

export type UpdateProfileResult = { kind: "saved"; profile: Profile } | { kind: "invalid-name"; error: NameError } | { kind: "failed" };

const SERVER_REASONS = new Map<string, NameError>([
  ["empty", "required"],
  ["too_long", "too-long"],
]);

// `language: null` ist erlaubt (Browsersprache); das erzeugte Schema der Eingabe verliert die Null (siehe #308), deshalb die Zusicherung.
export async function updateProfile(displayName: string, language: string | null, options?: CallOptions): Promise<UpdateProfileResult> {
  try {
    const result = await call("person.update_profile", { display_name: displayName.trim(), language: language as string }, options);
    return { kind: "saved", profile: { displayName: result.display_name, language: result.language } };
  } catch (error) {
    if (error instanceof ApiError && error.code === "validation_error" && error.params.field === "display_name") {
      const reason = SERVER_REASONS.get(error.params.reason ?? "");
      if (reason) return { kind: "invalid-name", error: reason };
    }
    return { kind: "failed" };
  }
}
