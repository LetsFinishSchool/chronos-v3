export const SERVICE_WORKER_URL = "/sw.js";

// Fehler bleiben ohne Folge: ohne Worker läuft die App weiter, nur Push und Offline-Seite fehlen.
export async function registerServiceWorker(
  nav: Pick<Navigator, "serviceWorker"> | undefined = typeof navigator === "undefined" ? undefined : navigator,
): Promise<ServiceWorkerRegistration | null> {
  if (!nav || !("serviceWorker" in nav)) return null;
  try {
    return await nav.serviceWorker.register(SERVICE_WORKER_URL, { scope: "/" });
  } catch {
    return null;
  }
}
