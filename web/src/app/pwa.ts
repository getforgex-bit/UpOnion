// Registro del service worker (solo en producción; en `npm run dev` no se registra).
export function registerServiceWorker(): void {
  if (!import.meta.env.PROD || !("serviceWorker" in navigator)) return;
  // Dentro del APK los ficheros ya son locales (assets) y el WebView no enruta el service worker.
  if (/\bCebollaApp\//.test(navigator.userAgent)) return;
  const url = new URL("sw.js", document.baseURI);
  const scope = new URL("./", document.baseURI).pathname;
  const register = () =>
    navigator.serviceWorker.register(url, { scope }).catch((err) => console.warn("[pwa] service worker:", err));
  if (document.readyState === "complete") void register();
  else window.addEventListener("load", () => void register());
}
