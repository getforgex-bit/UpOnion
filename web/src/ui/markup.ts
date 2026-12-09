import type { UpgradeId } from "../core/types";

const symbols = {
  ascent: '<path d="m3 17 6-6 4 4 8-10m-6 0h6v6"/>',
  gym: '<path d="M5 7v10m14-10v10M2 10v4m20-4v4M5 12h14M9 9v6m6-6v6"/>',
  onions: '<path d="M12 3c-1 4-7 5-7 11a7 7 0 0 0 14 0c0-6-6-7-7-11Z"/><path d="M12 8c-1 3-4 3-4 6a4 4 0 0 0 8 0c0-3-3-3-4-6Z"/><path d="M12 13v2"/>',
  shop: '<path d="M5 10h14l1 11H4l1-11Zm4 0V7a3 3 0 1 1 6 0v3"/><path d="M10 16h4"/>',
  settings: '<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="2"/><circle cx="15" cy="17" r="2"/>',
  reserve: '<path d="M4 9h16v11H4zM3 5h18v4H3zM10 13h4"/>',
  launch: '<path d="m13 2-9 12h7l-1 8 10-13h-7l1-7Z"/>',
  menu: '<path d="M5 12h.01m7 0h.01m7 0h.01" stroke-width="3"/>',
  arrow: '<path d="M4 12h15m-6-6 6 6-6 6"/>',
  shield: '<path d="M12 3 4 6v6c0 5 5 8 8 9 3-1 8-4 8-9V6l-8-3Z"/><path d="m9 12 2 2 4-4"/>',
  sound: '<path d="M3 10v4h4l5 4V6l-5 4H3Zm13-1a4 4 0 0 1 0 6m2-8a7 7 0 0 1 0 10"/>',
  vibration: '<rect x="8" y="4" width="8" height="16" rx="2"/><path d="m4 8-2 4 2 4m16-8 2 4-2 4"/>',
  refresh: '<path d="M20 7v5h-5M4 17v-5h5m-4-2a7 7 0 0 1 12-4l3 6M4 12l3 6a7 7 0 0 0 12-4"/>',
  star: '<path d="m12 2 2.6 6.6 7.1.5-5.5 4.5 1.8 7-6-3.8-6 3.8 1.8-7-5.5-4.5 7.1-.5L12 2Z"/>',
};

type SymbolName = keyof typeof symbols;

const icon = (name: SymbolName) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${symbols[name]}</svg>`;

export const screens = {
  ascent: "Ascenso",
  gym: "Gimnasio",
  onions: "Cebollas",
  shop: "Tienda",
  settings: "Ajustes",
};

export const upgrades: Record<UpgradeId, { title: string; icon: SymbolName; measure: string; description: string }> = {
  Power: { title: "Potencia", icon: "launch", measure: "Impulso", description: "Da más fuerza al deslizamiento." },
  Reach: { title: "Alcance", icon: "arrow", measure: "Arrastre", description: "Reduce el arrastre entre superficies." },
  StartImpulse: { title: "Impulso inicial", icon: "ascent", measure: "Altura", description: "Eleva el disparo del cañón de inicio." },
  Resistance: { title: "Resistencia", icon: "shield", measure: "Efecto", description: "Reduce la probabilidad de perder capas. La zona perfecta conserva su tamaño." },
};

const onionArt = `<svg viewBox="0 0 200 174" class="notebook-onion-art" fill="none" aria-hidden="true">
  <path d="M8 143c42-6 137-7 184 0m-167 9c38-5 111-5 150 0" stroke="currentColor" opacity=".35" stroke-linecap="round"/>
  <path d="M100 16c9 19 17 21 36 34 29 20 45 53 31 80-10 20-40 27-69 27-36 0-62-10-68-36-7-31 15-56 36-72 13-10 23-18 34-33Z" fill="var(--onion-light)" stroke="currentColor" stroke-width="2"/>
  <path d="M100 30c10 19 53 32 59 66 8 34-21 51-60 51-40 0-67-17-60-45 6-33 45-51 61-72Z" fill="var(--onion-core)" stroke="currentColor" stroke-width="1.8"/>
  <path d="M100 45c10 18 48 31 47 63 0 22-23 30-47 30-25 0-50-9-49-32 1-28 33-44 49-61Z" fill="var(--paper)" stroke="currentColor" stroke-width="1.8"/>
  <path d="M100 62c11 13 36 28 34 47-1 14-16 21-34 21-16 0-35-8-35-21 0-20 23-36 35-47Z" fill="var(--onion-core)" stroke="currentColor" stroke-width="1.7"/>
  <path d="M100 80c7 10 21 20 19 30-1 8-10 12-19 12-10 0-21-5-21-13 1-11 14-24 21-29Z" fill="var(--paper)" stroke="currentColor" stroke-width="1.7"/>
  <path d="M100 97c7 5 10 18 0 18-10 0-9-10 0-18Z" fill="var(--onion)" stroke="currentColor" stroke-width="1.5"/>
  <path d="M95 16 94 6m8 9 4-11m-19 150-9 10m18-7-4 13m13-14 6 13m4-14 8 8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>
</svg>`;

const button = (action: string, content: string, style = "") =>
  `<button type="button" data-action="${action}" class="notebook-button ${style}">${content}</button>`;

const coin = (kind: "ascent" | "launch", key: string) =>
  `<div class="notebook-coin">${icon(kind)}<span>${kind === "ascent" ? "Puntos de ascenso" : "Puntos de lanzamiento"}<strong data-value="${key}"></strong></span></div>`;

export const uiMarkup = `
<main class="notebook" aria-label="Proyecto Cebolla">
  <div class="notebook-pages" data-view="pages">
    <section class="notebook-page notebook-cover" data-screen="ascent" aria-labelledby="notebook-title">
      <div class="notebook-cover-heading">
        <p class="notebook-kicker">Proyecto Cebolla</p>
        <h1 id="notebook-title">Cuaderno<br>de ascenso</h1>
      </div>
      <div class="notebook-cover-art" aria-hidden="true">
        <svg viewBox="0 0 320 240" fill="none">
          <path d="M0 176c29-10 54-6 80-17m170-61c24-2 45-23 69-25M2 183c26-9 66-15 80-20m166-57c26-3 47-23 70-27" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>
          <path d="M45 139C65 47 154 5 227 44m-17-3 17 3-5-15" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-dasharray="4 7"/>
          <path d="M258 142v19m-9-9h18M58 91v12m-6-6h12m213-72v14m-7-7h14" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>
        </svg>
        ${onionArt}
      </div>
      <div class="notebook-cover-action">
        <p>Desliza hacia la próxima pared. Toca cuando el indicador cruce el centro para lograr un tiro perfecto.</p>
        ${button("start", `Empezar ascenso ${icon("arrow")}`, "is-primary")}
        <p class="notebook-record">Tu récord <strong data-value="record"></strong></p>
      </div>
    </section>
    <section class="notebook-page" data-screen="gym" aria-labelledby="gym-title" hidden>
      <header class="notebook-page-header"><h1 id="gym-title">Gimnasio</h1>${coin("launch", "gym-coins")}</header>
      <div class="notebook-page-content">
        <article class="notebook-card">
          <div class="notebook-card-heading"><h2>Máquina de saltos</h2><strong class="notebook-tag" data-value="gym-multiplier"></strong></div>
          <div class="notebook-machine notebook-trampoline" data-view="trampoline" aria-label="Trampolín">
            <div class="notebook-jumper" data-view="jumper">${icon("onions")}</div>
            <div class="notebook-spring" aria-hidden="true"></div>
            <div class="notebook-circles" data-view="circles"></div>
          </div>
          <div class="notebook-meter-heading"><strong data-value="gym-level"></strong><span data-value="gym-xp"></span></div>
          <div class="notebook-meter" data-view="xp-meter" role="progressbar" aria-label="Experiencia de salto" aria-valuemin="0" aria-valuemax="100"><span></span></div>
          ${button("jump-level", `<span data-value="gym-level-action">Mejorar</span>${icon("ascent")}`, "is-primary")}
        </article>
        <article class="notebook-card notebook-cannon-card">
          <div>
            <h2>Cañón de entrenamiento</h2>
            <p data-value="cannon-production"></p>
          </div>
          <div class="notebook-cannon-machine" aria-hidden="true">
            <svg viewBox="0 0 104 54" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M6 45h92M87 5c3 5 3 14 0 23m6-25c3 7 3 18 0 25M16 38 13 24l24-8 4 13-25 9Z" fill="var(--paper-shade)"/>
              <circle cx="16" cy="40" r="5" fill="var(--paper)"/>
              <path d="M22 14 18 9m7 2 1-5" />
            </svg>
            <span class="notebook-cannon-shot" data-view="cannon-shot"></span>
          </div>
        </article>
        <article class="notebook-card notebook-rebirth">
          <h2>Renacer el multiplicador</h2>
          <p>Reinicia el nivel y la experiencia. Conserva tu multiplicador y aumenta la experiencia por salto y el límite de nivel.</p>
          ${button("jump-rebirth", `Renacer ${icon("refresh")}`)}
        </article>
      </div>
    </section>
    <section class="notebook-page" data-screen="onions" aria-labelledby="onion-title" hidden>
      <header class="notebook-page-header"><h1 id="onion-title">Cebollas</h1>${coin("ascent", "onion-coins")}</header>
      <div class="notebook-page-content">
        <article class="notebook-card notebook-onion-card">
          <p class="notebook-stage" data-value="onion-stage"></p>
          ${onionArt}
          <h2>Capas máximas <strong data-value="onion-layers"></strong></h2>
          <div class="notebook-meter" data-view="onion-meter" role="progressbar" aria-label="Capas máximas de la etapa" aria-valuemin="0"><span></span></div>
          <p>Las capas te protegen durante los impactos.</p>
          ${button("buy-layer", `<span data-value="onion-buy"></span>${icon("onions")}`, "is-primary")}
        </article>
        <article class="notebook-card notebook-rebirth">
          <div class="notebook-card-heading"><h2>Renacer cebollas</h2><strong class="notebook-tag">${icon("reserve")} <span data-value="onion-reserves"></span></strong></div>
          <p>Al llegar al límite, reinicia las capas compradas, gana una reserva y desbloquea un límite superior.</p>
          ${button("onion-rebirth", `Renacer ${icon("refresh")}`)}
        </article>
      </div>
    </section>
    <section class="notebook-page" data-screen="shop" aria-labelledby="shop-title" hidden>
      <header class="notebook-page-header"><h1 id="shop-title">Tienda</h1>${coin("launch", "shop-coins")}</header>
      <div class="notebook-page-content notebook-shop">
        ${Object.entries(upgrades).map(([id, item]) => `
          <article class="notebook-card notebook-upgrade" data-upgrade="${id}" hidden>
            <div class="notebook-card-heading">
              <div class="notebook-upgrade-name"><span class="notebook-upgrade-icon">${icon(item.icon)}</span><h2>${item.title}</h2></div>
              <strong class="notebook-level" data-value="${id}-level"></strong>
            </div>
            <p>${item.description}</p>
            <div class="notebook-upgrade-footer">
              <span>${item.measure} <strong data-value="${id}-effect"></strong></span>
              ${button(`upgrade-${id}`, `${icon("launch")} <span data-value="${id}-cost"></span>`)}
            </div>
          </article>
        `).join("")}
      </div>
    </section>
    <section class="notebook-page" data-screen="settings" aria-labelledby="settings-title" hidden>
      <header class="notebook-page-header"><h1 id="settings-title">Ajustes</h1></header>
      <div class="notebook-page-content">
        <article class="notebook-card notebook-setting-card">
          <h2>Sonido y vibración</h2>
          <button class="notebook-switch" type="button" role="switch" aria-checked="false" data-action="sound">${icon("sound")} Sonido<span></span></button>
          <button class="notebook-switch" type="button" role="switch" aria-checked="false" data-action="vibration">${icon("vibration")} Vibración<span></span></button>
        </article>
        <article class="notebook-card notebook-setting-card">
          <h2>Progreso</h2>
          <dl class="notebook-stats"><div><dt>Mejor altura</dt><dd data-value="settings-record"></dd></div><div><dt>Mejor puntuación</dt><dd data-value="settings-score"></dd></div><div><dt>Partidas jugadas</dt><dd data-value="settings-runs"></dd></div></dl>
          ${button("reset", "Borrar progreso", "is-danger")}
        </article>
        <footer class="notebook-credits"><strong>Proyecto Cebolla · v0.1.0</strong><span>Concepto de Yusuel de Jesús Medina Morgan · Forgex Games</span></footer>
      </div>
    </section>
    <nav class="notebook-nav" aria-label="Pantallas">
      ${Object.entries(screens).map(([key, label]) => `<button type="button" data-go="${key}">${icon(key as SymbolName)}<span>${label}</span></button>`).join("")}
    </nav>
  </div>
  <section class="notebook-hud" data-view="hud" aria-label="Ascenso" hidden>
    <header class="notebook-hud-header">
      <div class="notebook-hud-top">
        <div><span>Puntos</span><strong data-value="run-score"></strong></div>
        <div><span>Altura</span><strong data-value="run-height"></strong></div>
        <div><span>Multip.</span><strong data-value="run-mult"></strong></div>
        <button class="notebook-icon-button" type="button" aria-label="Opciones del ascenso" data-action="abandon">${icon("menu")}</button>
      </div>
      <div class="notebook-hud-material"><span data-value="run-material"></span></div>
    </header>
    <div class="notebook-hud-footer">
      <div class="notebook-hud-counts">
        <span>${icon("onions")} <strong data-value="run-active"></strong> activas</span>
        <span>${icon("reserve")} <strong data-value="run-reserves"></strong> reservas</span>
        <span><strong data-value="run-layers"></strong> capas</span>
      </div>
      <div class="notebook-timing" data-view="timing" aria-label="Precisión. La zona perfecta está en el centro.">
        <div class="notebook-timing-label"><span>Precisión</span><strong data-value="timing-label"></strong></div>
        <div class="notebook-timing-track" aria-hidden="true">
          <span data-zone="good"></span><span data-zone="excellent"></span><span data-zone="perfect"></span><i data-view="needle"></i>
        </div>
      </div>
      <p class="notebook-starting" data-view="starting" hidden>Cañón de inicio</p>
    </div>
  </section>
  <section class="notebook-result" data-view="result" aria-labelledby="result-title" hidden>
    <article class="notebook-card">
      <span class="notebook-result-mark" aria-hidden="true">${icon("ascent")}</span>
      <h1 id="result-title">Fin del ascenso</h1>
      <dl class="notebook-stats">
        <div><dt>Puntos de ascenso</dt><dd data-value="result-score"></dd></div>
        <div><dt>Altura máxima</dt><dd data-value="result-height"></dd></div>
      </dl>
      ${button("start", `Otra vez ${icon("arrow")}`, "is-primary")}
      ${button("exit", "Salir")}
    </article>
  </section>
  <div class="notebook-toast" role="status" aria-atomic="true" data-view="toast"></div>
  <dialog class="notebook-dialog" aria-labelledby="notebook-dialog-title" aria-describedby="notebook-dialog-description">
    <h2 id="notebook-dialog-title"></h2><p id="notebook-dialog-description"></p>
    <div class="notebook-dialog-actions">
      <button type="button" class="notebook-button" data-action="cancel" autofocus>Cancelar</button>
      <button type="button" class="notebook-button is-primary" data-action="confirm"></button>
    </div>
  </dialog>
</main>`;
