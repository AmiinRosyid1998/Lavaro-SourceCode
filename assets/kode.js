// Mengambil skrip yang didaftarkan sebagai teks (bukan berkas) dari ekstensinya, lalu menjalankannya.
(() => {
  if (globalThis.__lavaroKode) return;
  Object.defineProperty(globalThis, '__lavaroKode', { value: true });
  const at = (when, f) => {
    if (when === 'document_start' || document.readyState === 'complete') return f();
    if (when === 'document_end') return document.readyState === 'loading' ? document.addEventListener('DOMContentLoaded', f, { once: true }) : f();
    addEventListener('load', f, { once: true });
  };
  const p = chrome.runtime.connect({ name: 'lavaro-skrip' });
  p.onMessage.addListener(m => {
    if (!m?.lavaroSkrip) return;
    p.disconnect();
    for (const s of m.lavaroSkrip) at(s.runAt, () => s.code.forEach(c => __lavaroSkrip.run(s.main, c)));
  });
})();
