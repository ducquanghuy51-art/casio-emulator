/**
 * Thin Web / PWA App Host (DES-004).
 * Zero hardcoded models or plugins — boots strictly from build-time `generated-registry.mjs`!
 */

import { CalcComposer } from "./packages/composer/src/index.mjs";
import { TARGET_CONFIG, buildRegistry } from "./generated-registry.mjs";

async function boot() {
  const params = new URLSearchParams(window.location.search);
  const isSmoke = params.get("p4smoke") === "1";
  // Keep headless Chrome virtual-time loop active until async WebAssembly.compile resolves
  const smokeKeepAlive = isSmoke ? setInterval(() => {}, 40) : null;

  try {
    const rootEl = document.getElementById("app-root");
    document.title = TARGET_CONFIG.appName;

    const registry = buildRegistry();
    const composer = new CalcComposer({
      rootEl,
      registry,
      targetConfig: TARGET_CONFIG,
    });

    await composer.mount();
    window.__CASIO_COMPOSER__ = composer;
    window.__CASIO_TARGET__ = TARGET_CONFIG;

    // Optional automated smoke hook for Gate P4 headless verification
    if (isSmoke) {
      const report = {
        targetId: TARGET_CONFIG.targetId,
        mode: TARGET_CONFIG.mode,
        initialModel: composer.selection.model,
        initialKeys: rootEl.querySelectorAll("[data-key-id]").length,
        selectCount: rootEl.querySelectorAll("select").length,
        displayAfterCalc: null,
        switchedModel: null,
        switchedKeys: null,
      };

      // Press initial smoke keys (provided via ?keys=KEY_6,KEY_MUL,KEY_7,KEY_EQ)
      const initKeys = (params.get("keys") || "").split(",").filter(Boolean);
      for (const k of initKeys) {
        await composer.pressKey(k);
      }
      report.displayAfterCalc = composer.lastFrame?.display ?? null;

      // If super-app has >= 2 models, exercise live model switch generically!
      if (TARGET_CONFIG.mode === "super-app" && TARGET_CONFIG.include.models.length >= 2) {
        const nextModel = TARGET_CONFIG.include.models.find((m) => m !== composer.selection.model);
        if (nextModel) {
          await composer.swapModel(nextModel);
          report.switchedModel = composer.selection.model;
          report.switchedKeys = rootEl.querySelectorAll("[data-key-id]").length;
          const altKeys = (params.get("altKeys") || "").split(",").filter(Boolean);
          for (const k of altKeys) {
            await composer.pressKey(k);
          }
          report.switchedDisplay = composer.lastFrame?.display ?? null;
        }
      }

      const tag = document.createElement("script");
      tag.id = "p4-app-smoke";
      tag.type = "application/json";
      tag.textContent = JSON.stringify(report, null, 2);
      document.body.appendChild(tag);
      try {
        await fetch("/__p4_report", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(report),
        });
      } catch {
        // Optional local audit endpoint
      }
    }
  } finally {
    if (smokeKeepAlive !== null) clearInterval(smokeKeepAlive);
  }
}

boot().catch(async (err) => {
  const rootEl = document.getElementById("app-root");
  if (rootEl) {
    rootEl.innerHTML = `<pre style="color:#fca5a5;padding:16px;font-family:monospace;">Boot Error: ${String(err?.stack || err)}</pre>`;
  }
  const errPayload = { error: String(err?.message || err) };
  const tag = document.createElement("script");
  tag.id = "p4-app-smoke";
  tag.type = "application/json";
  tag.textContent = JSON.stringify(errPayload);
  document.body.appendChild(tag);
  if (new URLSearchParams(window.location.search).get("p4smoke") === "1") {
    try {
      await fetch("/__p4_report", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(errPayload),
      });
    } catch {
      // ignore
    }
  }
});
