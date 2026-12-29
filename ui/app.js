"use strict";
const $ = (s) => document.querySelector(s);
const tauri = window.__TAURI__;
let cachePlan = null,
  cacheInstallation = null;
let recognition = null,
  targetExplicit = false;
let state,
  busy = false,
  current = null,
  editing = null,
  sources = [],
  candidates = [],
  inventory = [],
  applyToken = null,
  previousCitizen = null,
  applyKind = null,
  lastView = "list";
const api = (action, data = {}) =>
  tauri.core.invoke("modshift", { request: { action, ...data } });
const visibleProfiles = () =>
  (state?.profiles || []).filter(
    (p) =>
      p.kind !== "base" &&
      (p.folder || p.entries?.length || state.profile_sizes?.[p.id] || 0),
  );
const active = () => state?.profiles.find((p) => p.id === state.selected);
const gameName = (game) =>
  ({ five_m: "FiveM", legacy: "GTA V Legacy", enhanced: "GTA V Enhanced" })[
    game
  ] || game;
const targets = () =>
  (state?.installations || []).filter(
    (t, i, all) =>
      all.findIndex((x) => x.root.toLowerCase() === t.root.toLowerCase()) === i,
  );
const fileCount = n => n === 1 ? "1 fichier" : n.toLocaleString("fr-FR") + " fichiers";
const pageState = {};
let inspectFields = [],
  inspectPages = [],
  inspectIndex = 0,
  inspectReturn = "details",
  errorMessage = "",
  previewChanges = [];
function paginate(container, items, makeRow, key, rowHeight = 38) {
  container.replaceChildren();
  const capacity = Math.max(
    1,
    Math.floor((container.clientHeight - 25) / rowHeight),
  );
  const count = Math.max(1, Math.ceil(items.length / capacity));
  pageState[key] = Math.min(pageState[key] || 0, count - 1);
  const index = pageState[key];
  const body = document.createElement("div");
  body.className = "page-items";
  items
    .slice(index * capacity, (index + 1) * capacity)
    .forEach((item, n) => body.append(makeRow(item, index * capacity + n)));
  container.append(body);
  if (count > 1) {
    const nav = document.createElement("div");
    nav.className = "page-nav";
    const prev = document.createElement("button");
    prev.textContent = "‹";
    prev.className = "quiet";
    prev.setAttribute("aria-label", "Page précédente");
    prev.disabled = index === 0 || busy;
    prev.dataset.unavailable = index === 0 ? "true" : "false";
    const label = document.createElement("span");
    label.textContent = index + 1 + " / " + count;
    const next = document.createElement("button");
    next.textContent = "›";
    next.className = "quiet";
    next.setAttribute("aria-label", "Page suivante");
    next.disabled = index === count - 1 || busy;
    next.dataset.unavailable = index === count - 1 ? "true" : "false";
    prev.onclick = () => {
      pageState[key]--;
      paginate(container, items, makeRow, key, rowHeight);
    };
    next.onclick = () => {
      pageState[key]++;
      paginate(container, items, makeRow, key, rowHeight);
    };
    nav.append(prev, label, next);
    container.append(nav);
  }
  decorateIcons();
}
function showInspector(
  fields,
  returnView = "details",
  title = current?.name || "Détails",
) {
  $("#reshade-help").hidden = !fields.some(([_, value]) =>
    String(value).includes("ReShade"),
  );
  inspectReturn = returnView;
  inspectFields = fields;
  inspectPages = [];
  inspectIndex = 0;
  rebuildInspectorPages(fields);
  view("inspect", title);
  manage(true);
  renderInspector();
}
function rebuildInspectorPages(fields) {
  inspectPages = [];
  const width = Math.max(180, $(".profile-content").clientWidth - 48);
  const height = Math.max(
    38,
    $(".profile-content").clientHeight -
      145 -
      ($("#reshade-help").hidden ? 0 : 40),
  );
  const length = Math.max(
    45,
    Math.min(210, Math.floor(width / 7) * Math.max(2, Math.floor(height / 17))),
  );
  for (const [label, raw] of fields) {
    if (!raw) continue;
    const text = String(raw);
    for (let i = 0; i < text.length; i += length)
      inspectPages.push({ label, value: text.slice(i, i + length) });
  }
}
function renderInspector() {
  const item = inspectPages[inspectIndex] || {
    label: "Détails",
    value: "Aucune information",
  };
  $("#inspector-label").textContent = item.label;
  $("#inspector-value").textContent = item.value;
  $("#inspect-page").textContent =
    inspectIndex + 1 + " / " + inspectPages.length;
  $("#inspect-prev").dataset.unavailable =
    inspectIndex === 0 ? "true" : "false";
  $("#inspect-next").dataset.unavailable =
    inspectIndex >= inspectPages.length - 1 ? "true" : "false";
  controls();
}
function refreshPages() {
  if (!state) return;
  if (lastView === "list") render();
  if (lastView === "files") renderSources();
  if (lastView === "details") renderInventory();
  if (lastView === "apply") renderChanges();
  if (lastView === "inspect") {
    const oldIndex = inspectIndex;
    const title = $("#panel-title").textContent;
    rebuildInspectorPages(inspectFields);
    inspectIndex = Math.min(oldIndex, inspectPages.length - 1);
    renderInspector();
  }
}
function renderChanges() {
  paginate(
    $("#restore-files"),
    previewChanges,
    (change) => {
      const row = document.createElement("button");
      row.className = "change-row quiet";
      const text =
        typeof change === "string"
          ? change
          : { add: "Ajouter", replace: "Remplacer", remove: "Retirer" }[
              change.action
            ] +
            " · " +
            (change.game ? change.game + " · " : "") + change.path;
      row.textContent = text;
      row.title = text;
      row.onclick = () =>
        showInspector(
          change.root ? [["Fichier concerné", text], ["Installation", change.root]] : [["Fichier concerné", text]],
          "apply", "Changements",
        );
      return row;
    },
    "changes",
    32,
  );
}
let palettePage = 0,
  settingsReturn = { name: "list", title: "Mes profils", managed: false };
const appearance = window.modshiftAppearance;
function decorateIcons() {
  const map = {
    settings: "settings",
    "tools-back": "chevron-left",
    "new-profile": "plus",
    "add-files": "plus",
    browse: "upload",
    "apply-profile": "check",
    "save-profile": "check",
    "cache-preview": "chevron-right",
    "cache-target-cancel": "chevron-left",
    "cancel-apply": "chevron-left",
    "edit-profile": "edit",
    "delete-profile": "trash",
    undo: "undo",
    recover: "refresh",
    "app-update": "refresh",
    "cache-refresh": "refresh",
    "cache-confirm": "trash",
    "continue-files": "chevron-right",
    "continue-target": "chevron-right",
    "back-sources": "chevron-left",
    "back-files": "chevron-left",
    "back-backup": "chevron-left",
    "confirm-apply": "check",
    "confirm-delete": "trash",
    "backup-current": "plus",
  };
  for (const [id, name] of Object.entries(map)) {
    const button = $("#" + id);
    if (!button || button.querySelector("svg")) continue;
    const text = button.textContent
      .trim()
      .replace(/^[＋↶‹←]\s*/, "")
      .replace(/\s*→$/, "");
    const svg = appearance.icon(name);
    if (!text) button.replaceChildren(svg);
    else if (name === "chevron-right") button.replaceChildren(text, svg);
    else button.replaceChildren(svg, text);
  }
  for (const [id, name] of [
    ["appearance-choice", "appearance"],
    ["motion-choice", "motion"],
    ["cache-choice", "cache"],
  ]) {
    const row = $("#" + id);
    if (!row.querySelector(":scope > svg")) row.prepend(appearance.icon(name));
  }
  document.querySelectorAll(".chevron").forEach((el) => {
    if (!el.querySelector("svg")) el.append(appearance.icon("chevron-down"));
  });
  document.querySelectorAll(".page-nav button").forEach((button) => {
    if (button.querySelector("svg")) return;
    const left = (button.getAttribute("aria-label") || "")
      .toLowerCase()
      .includes("préc");
    button.replaceChildren(
      appearance.icon(left ? "chevron-left" : "chevron-right"),
    );
  });
  document.querySelectorAll(".symbol,.hero-icon").forEach((el) => {
    if (!el.querySelector("svg"))
      el.replaceChildren(
        appearance.icon(el.classList.contains("folder") ? "folder" : "upload"),
      );
  });
  document.querySelectorAll(".row-arrow").forEach((el) => {
    if (!el.querySelector("svg"))
      el.replaceChildren(
        appearance.icon(el.textContent === "✓" ? "check" : "chevron-right"),
      );
  });
  document.querySelectorAll(".source-row button").forEach((button) => {
    if (!button.querySelector("svg"))
      button.replaceChildren(appearance.icon("close"));
  });
  document.querySelectorAll(".file-row").forEach((button) => {
    if (!button.querySelector("svg"))
      button.append(appearance.icon("chevron-right"));
  });
}
function renderSettings() {
  $("#appearance-name").textContent = appearance.current().name;
  $("#motion-state").textContent = appearance.motion() ? "Activées" : "Système";
  $("#motion-choice").setAttribute("aria-pressed", String(appearance.motion()));
  decorateIcons();
}
const previewObserver = new ResizeObserver((entries) => {
  for (const { target, contentRect } of entries) {
    const stage = target.shadowRoot?.querySelector(".preview-stage");
    if (stage && contentRect.width > 0 && contentRect.height > 0) {
      const ratio = contentRect.width / contentRect.height;
      const width = Math.max(800, 350 * ratio);
      stage.style.width = `${width}px`;
      stage.style.height = `${width / ratio}px`;
      stage.style.transform = `scale(${contentRect.width / width})`;
    }
  }
});
function applicationSkeleton(item) {
  const host = document.createElement("span");
  host.className = "palette-skeleton";
  host.dataset.tone = item.tone === "system" ? document.documentElement.dataset.tone : item.tone;
  host.setAttribute("aria-hidden", "true");
  host.inert = true;
  const shadow = host.attachShadow({ mode: "open" });
  for (const href of ["style.css", "preview.css"]) {
    const link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = href;
    shadow.append(link);
  }
  const stage = document.createElement("div");
  stage.className = "preview-stage";
  const header = $("header").cloneNode(true);
  const app = $("#app").cloneNode(true);
  app.className = "";
  app.removeAttribute("aria-busy");
  app.querySelector(".profile-content").remove();
  app.querySelectorAll("[hidden]").forEach((node) => node.remove());
  stage.append(header, app);
  stage.querySelectorAll("[inert]").forEach((node) => node.inert = false);
  stage.querySelectorAll("[disabled]").forEach((node) => node.disabled = false);
  stage.querySelectorAll("[title]").forEach((node) => node.removeAttribute("title"));
  const walker = document.createTreeWalker(stage, NodeFilter.SHOW_TEXT);
  const texts = [];
  while (walker.nextNode()) texts.push(walker.currentNode);
  for (const text of texts) {
    if (!text.textContent.trim()) continue;
    const bar = document.createElement("span");
    bar.className = "redacted";
    text.replaceWith(bar);
  }
  shadow.append(stage);
  previewObserver.observe(host);
  return host;
}
function renderPalettes() {
  const grid = $("#palette-grid");
  previewObserver.disconnect();
  grid.replaceChildren();
  const palette = appearance.current();
  $("#palette-current").textContent = "Palette · " + palette.name;
  for (const item of appearance.palettes.slice(
    palettePage * 6,
    palettePage * 6 + 6,
  )) {
    const tile = document.createElement("button");
    tile.className = "palette-tile";
    tile.dataset.palette = item.id;
    tile.title = item.name;
    tile.setAttribute("aria-label", item.name);
    tile.setAttribute("aria-pressed", String(item.id === palette.id));
    tile.append(applicationSkeleton(item));
    tile.onclick = () => {
      appearance.setPalette(item.id);
      renderPalettes();
      renderSettings();
    };
    grid.append(tile);
  }
  $("#palette-page").textContent =
    palettePage + 1 + " / " + Math.ceil(appearance.palettes.length / 6);
  $("#palette-prev").dataset.unavailable = palettePage === 0 ? "true" : "false";
  $("#palette-next").dataset.unavailable =
    (palettePage + 1) * 6 >= appearance.palettes.length ? "true" : "false";
  controls();
  decorateIcons();
}
function returnFromSettings() {
  view(settingsReturn.name, settingsReturn.title);
  manage(settingsReturn.managed);
  refreshPages();
}
function status(text, error = false) {
  $("#status").textContent = text;
  $("#status").title = text;
  $("footer").hidden = !text;
  document.body.classList.toggle("error", error);
  if (!error) $("#error-details").hidden = true;
}
function manage(value) {
  $("#app").classList.toggle("manage", value);
  $("#profile-toggle").setAttribute("aria-expanded", String(value));
  $("#profile-toggle").inert = value;
  $("#profile-toggle").setAttribute("aria-hidden", String(value));
  $(".profile-content").inert = !value;
  $(".install-content").inert = value;
  $("#install-toggle").inert = !value;
  $("#install-toggle").setAttribute("aria-hidden", String(!value));
}
function controls() {
  document.querySelectorAll("button,input,select").forEach((el) => {
    el.disabled =
      busy ||
      (state?.pending && el.id !== "recover") ||
      el.dataset.unavailable === "true";
  });
  $("#continue-files").disabled = busy || !candidates.length || state?.pending;
  $("#continue-target").disabled =
    busy || !$("#target-game").value || state?.pending;
  $("#cache-confirm").disabled = busy || state?.pending || !cachePlan?.files;
  $("#cache-preview").disabled = busy || state?.pending || !$("#cache-target").value;
  decorateIcons();
}
async function run(task) {
  if (busy) return;
  busy = true;
  controls();
  $("#app").setAttribute("aria-busy", "true");
  $("#panel-error").hidden = true;
  try {
    await task();
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    if ($("#app").classList.contains("manage")) {
      errorMessage = message;
      showInspector(
        [["Erreur", message]],
        lastView,
        "L’opération n’a pas abouti",
      );
    } else {
      $("#error-details").hidden = false;
      errorMessage = message;
    }
    status("L’opération n’a pas abouti", true);
  } finally {
    busy = false;
    $("#app").setAttribute("aria-busy", "false");
    render();
    controls();
  }
}
function view(name, title) {
  if (name !== "palettes") {
    previewObserver.disconnect();
    $("#palette-grid").replaceChildren();
  }
  lastView = name;
  for (const [id, key] of [
    ["profile-list", "list"],
    ["profile-tools", "details"],
    ["file-step", "files"],
    ["profile-form", "name"],
    ["delete-confirm", "delete"],
    ["target-step", "target"],
    ["backup-step", "backup"],
    ["file-inspector", "inspect"],
    ["restore-preview", "apply"],
    ["settings-panel", "settings"],
    ["palette-panel", "palettes"],
    ["cache-target-panel", "cache-target"],
    ["cache-panel", "cache"],
  ])
    $("#" + id).hidden = name !== key;
  $("#new-profile").hidden = name !== "list";
  $("#tools-back").hidden = name === "list";
  $("#panel-title").textContent = title;
  $("#panel-title").title = title;
  $("#panel-error").hidden = true;
  requestAnimationFrame(refreshPages);
  setTimeout(refreshPages, 370);
}
function render() {
  $("#active-name").textContent =
    visibleProfiles().find((p) => p.id === state.applied_profile)?.name ||
    "Mes profils";
  $("#undo").hidden = !state.can_undo || state.pending;
  $("#recover").hidden = !state.pending;
  $("#browse").hidden = state.pending;
  if (!state.pending) {
    $("#drop-title").textContent = "Déposez vos fichiers";
    $("#drop-subtitle").textContent = "Un profil sera créé et les ajouts seront installés automatiquement.";
  } else {
    $("#drop-title").textContent = "Installation interrompue";
    $("#drop-subtitle").textContent =
      "Récupérez les fichiers avant de continuer.";
  }
  const list = $("#profile-list");
  list.replaceChildren();
  const empty = visibleProfiles().length === 0;
  $(".profile-content").classList.toggle("profiles-empty", empty);
  $("#new-profile").textContent = empty ? "Créer un profil" : "＋ Nouveau profil";
  paginate(
    list,
    visibleProfiles().sort((a, b) =>
      Number(b.name === previousCitizen) - Number(a.name === previousCitizen)),
    (p) => {
      const button = document.createElement("button");
      button.className = "profile-select";
      button.setAttribute("aria-label", p.name);
      button.title = "Appliquer " + p.name;
      const symbol = document.createElement("span");
      symbol.className = "folder symbol";
      symbol.setAttribute("aria-hidden", "true");
      const text = document.createElement("span");
      text.className = "profile-text";
      const name = document.createElement("strong");
      name.textContent = p.name;
      const hint = document.createElement("span");
      hint.className = "muted";
      hint.textContent =
        state.applied_profile === p.id
          ? "Dernier profil appliqué"
          : p.kind === "saved"
            ? "Configuration sauvegardée"
            : fileCount(state.profile_sizes?.[p.id] || 0) + " · Appliquer";
      text.append(name, hint);
      const arrow = document.createElement("span");
      arrow.className = "row-arrow";
      arrow.textContent = state.applied_profile === p.id ? "✓" : "›";
      button.append(symbol, text, arrow);
      button.onclick = () => run(async () => {
        await showProfile(p);
        if ($("#apply-profile").dataset.unavailable !== "true") await previewProfile("", true);
      });
      const details = document.createElement("button");
      details.className = "quiet profile-info";
      details.title = "Détails de " + p.name;
      details.setAttribute("aria-label", details.title);
      details.append(appearance.icon("info"));
      details.onclick = () => run(() => showProfile(p));
      const row = document.createElement("div");
      row.className = "profile-choice";
      row.append(button, details);
      return row;
    },
    "profiles",
    window.innerHeight < 390 ? 40 : 52,
  );
  if (!visibleProfiles().length) {
    const p = document.createElement("p");
    p.className = "empty-state";
    p.textContent = "Vos packs, prêts à être appliqués.";
    list.append(p);
  }
}
async function showProfile(profile) {
  current = profile;
  editing = null;
  applyToken = null;
  state = await api("select_profile", { id: profile.id });
  const info = await api("profile_details", { id: profile.id });
  inventory = info.files;
  view("details", profile.name);
  manage(true);
  $("#restore-preview").hidden = true;
  $("#profile-state").textContent =
    state.applied_profile === profile.id
      ? "Dernier profil appliqué par ModShift"
      : profile.kind === "package"
        ? "Enregistré · pas encore appliqué"
        : info.scope;
  $("#apply-profile").dataset.unavailable = info.can_restore ? "false" : "true";
  $("#apply-profile").textContent = "Appliquer";
  $("#edit-profile").hidden = profile.kind === "saved";
  $("#file-filter").hidden = inventory.length < 5;
  $("#file-filter").value = "";
  renderInventory();
}
function renderInventory() {
  const query = $("#file-filter").value.toLocaleLowerCase();
  paginate(
    $("#file-list"),
    inventory.filter((file) =>
      [file.name, file.relative]
        .join(" ")
        .toLocaleLowerCase()
        .includes(query),
    ),
    (file) => {
      const button = document.createElement("button");
      button.className = "file-row quiet";
      const text = document.createElement("span"),
        name = document.createElement("strong"),
        role = document.createElement("span");
      name.textContent = file.name;
      role.textContent = file.relative;
      role.className = "muted";
      text.append(name, role);
      button.append(text);
      button.onclick = () =>
        showInspector(
          [
            ["Nom", file.name],
            ["Destination", file.absolute],
            ["Chemin", file.relative],
            ["Type", file.kind],
            ["Ressources", file.resources?.join("\n")],
          ],
          "details",
          file.name,
        );
      return button;
    },
    "inventory",
    38,
  );
}
function renderTargets(preferred) {
  const select = $("#target-game"),
    previous = preferred || select.value;
  select.replaceChildren();
  const inferred = [
    ...new Set(candidates.map((f) => f.rule?.game).filter(Boolean)),
  ];
  const choices = targets().filter(
    (t) => !inferred.length || inferred.includes(t.game),
  );
  const option = document.createElement("option");
  option.value = "";
  option.textContent = choices.length
    ? "Choisir le jeu"
    : "Aucun jeu compatible détecté";
  select.append(option);
  for (const t of choices) {
    const o = document.createElement("option");
    o.value = t.id;
    o.textContent = gameName(t.game);
    o.title = t.root;
    select.append(o);
  }
  select.value = choices.some((t) => t.id === previous)
    ? previous
    : choices.length === 1
      ? choices[0].id
      : "";
  $("#locate-game").hidden = false;
  backupOffer();
}
function backupOffer() {
  const target = targets().find((t) => t.id === $("#target-game").value);
  const base = (state?.profiles || []).find(
    (p) =>
      p.kind === "base" &&
      p.folder?.toLowerCase() === target?.root.toLowerCase(),
  );
  $("#backup-offer").hidden = !base;
  $("#backup-current").dataset.base = base?.id || "";
}
function renderSources() {
  $("#source-count").textContent = fileCount(candidates.length);
  const list = $("#source-list");
  list.replaceChildren();
  paginate(
    list,
    sources,
    (source, i) => {
      const row = document.createElement("div");
      row.className = "source-row";
      const text = document.createElement("span");
      text.textContent = source.split(/[\\/]/).pop();
      text.title = source;
      const remove = document.createElement("button");
      remove.className = "quiet";
      remove.textContent = "×";
      remove.setAttribute("aria-label", "Retirer " + text.textContent);
      remove.onclick = () =>
        run(async () => {
          const next = sources.filter((_, n) => n !== i);
          await previewSources(next);
        });
      row.append(text, remove);
      return row;
    },
    "sources",
    32,
  );
  renderTargets();
  controls();
}
async function previewSources(next) {
  const target = $("#target-game").value;
  if (!next.length) {
    candidates = [];
    sources = [];
    recognition = null;
    status("");
  } else {
    status("Analyse des fichiers…");
    const result = await api("preview_import", { sources: next });
    candidates = result.candidates;
    recognition = await api("recognize_import", { preferred: "" });
    recognition.excluded = result.excluded || 0;
    recognition.warnings = result.warnings || [];
    const note = recognition.warnings.join(" ");
    status(note);
    sources = next;
  }
  renderSources();
  renderTargets(target);
}
async function beginFiles(paths = [], profile = null) {
  await api("cancel_import");
  current = null;
  targetExplicit = false;
  recognition = null;
  editing = profile;
  sources = [];
  candidates = [];
  view("files", profile ? "Modifier le profil" : "Nouveau profil");
  manage(true);
  status("");
  $("#profile-name").value = profile?.name || "";
  if (profile) paths = await api("package_sources", { id: profile.id });
  await previewSources(paths);
  if (profile) {
    const target = targets().find(
      (t) => t.root.toLowerCase() === profile.folder?.toLowerCase(),
    );
    renderTargets(target?.id);
  }
}
async function chooseFiles() {
  const result = await tauri.core.invoke("pick_sources");
  return typeof result === "string" ? [result] : result || [];
}
async function addSources(paths) {
  if (!paths?.length) return;
  if (lastView !== "files" && lastView !== "name") await beginFiles(paths);
  else {
    view("files", editing ? "Modifier le profil" : "Nouveau profil");
    await previewSources([...new Set([...sources, ...paths])]);
  }
}
$("#new-profile").onclick = () => run(async () => addSources(await chooseFiles()));
$("#browse").onclick = () => run(async () => addSources(await chooseFiles()));
$("#add-files").onclick = () =>
  run(async () => addSources(await chooseFiles()));
$("#continue-files").onclick = () => {
  if (recognition?.ready) {
    $("#continue-target").onclick();
    return;
  }
  if (recognition?.files?.some((f) => f.reason?.includes("ReShade"))) {
    showInspector(
      recognition.files.filter((f) => !f.ready).map((f) => [f.name, f.reason]),
      "files",
      "Compatibilité ReShade",
    );
    return;
  }
  view("target", "Destination du pack");
  controls();
};
$("#back-sources").onclick = () =>
  view("files", editing ? "Modifier le profil" : "Nouveau profil");
$("#continue-target").onclick = () => {
  view("name", editing ? "Modifier le profil" : "Nouveau profil");
  $("#save-summary").textContent =
    fileCount(candidates.length) + " · " +
    (recognition?.excluded
      ? `${graphicsLabel()} · ${recognition.excluded} exclus`
      : recognition?.ready
      ? "Destinations détectées"
      : $("#target-game").selectedOptions[0].textContent) +
    " · installation après Appliquer";
  $("#save-profile").textContent = editing ? "Enregistrer" : "Créer le profil";
  decorateIcons();
  $("#profile-name").focus();
};
$("#back-files").onclick = () => view("target", "Destination du pack");
$("#profile-form").onsubmit = (e) => {
  e.preventDefault();
  run(async () => {
    const response = await api("save_package", {
      id: editing?.id || null,
      name: $("#profile-name").value,
      installation: targetExplicit ? $("#target-game").value : "",
    });
    state = response.state;
    sources = [];
    candidates = [];
    editing = null;
    await showProfile(state.profiles.find((p) => p.id === response.id));
    status("Profil enregistré");
  });
};
$("#edit-profile").onclick = () => run(() => beginFiles([], current));
$("#apply-profile").onclick = () => run(() => previewProfile());
async function previewProfile(summary = "", switching = false) {
  applyKind = current.kind === "package" ? "package" : "configuration";
  const preview = await api("preview_" + applyKind, { id: current.id });
  applyToken = preview.token;
  const changes = preview.changes;
  previousCitizen = preview.citizen_backup || null;
  const safeSwitch = switching && applyKind === "package";
  if (!summary && changes.every(change =>
    change.action === "add" || (safeSwitch && change.managed === true))) {
    await commitProfile();
    return;
  }
  const saved = previousCitizen ? `Ancien Citizen dans Mes profils · ${previousCitizen}. ` : "";
  $("#restore-summary").textContent = saved + (summary || (changes.length
    ? fileCount(changes.length) + (changes.length === 1 ? " concerné." : " concernés.") + " L’état précédent pourra être restauré."
    : "Cette configuration est déjà appliquée."));
  previewChanges = changes;
  pageState.changes = 0;
  view("apply", "Appliquer le profil");
  renderChanges();
  $("#confirm-apply").textContent = changes.length
    ? "Confirmer et appliquer"
    : "Terminer";
}
function graphicsLabel() {
  const citizen = recognition?.files?.some(f => /^citizen\//i.test(f.relative));
  const shaders = candidates.some(f => f.rule?.kind === "Pack ReShade");
  return citizen ? (shaders ? "Citizen + ReShade" : "Citizen") :
    shaders ? "ReShade seul" : "Pack";
}

async function dropSources(paths) {
  const home = !$("#app").classList.contains("manage");
  if (state.pending || !paths?.length) return;
  if (home) await beginFiles(paths);
  else return addSources(paths);
  if (!recognition?.ready) {
    const blocked = recognition?.files?.filter(f => !f.ready && f.reason) || [];
    if (blocked.length) showInspector(blocked.map(f => [f.name, f.reason]), "files", "Installation en attente");
    return;
  }
  const label = graphicsLabel();
  const first = paths[0].split(/[\\/]/).pop().replace(/\.[^.]+$/, "").trim();
  const base = (first || label).slice(0, 52).trim() + (paths.length > 1 ? " +" + (paths.length - 1) : "");
  let name = base;
  for (let i = 2; state.profiles.some(p => p.name.toLowerCase() === name.toLowerCase()); i++)
    name = base + " (" + i + ")";
  status("Préparation du profil…");
  const response = await api("save_package", { id: null, name, installation: "" });
  state = response.state;
  await showProfile(state.profiles.find(p => p.id === response.id));
  const warnings = [...recognition.warnings];
  if (candidates.some(f => f.rule?.kind === "Image PNG" &&
      !/^(layer|crosshair|reticle)\.png$/i.test(f.name.split(/[\\/]/).pop()))) {
    warnings.push("Vérifiez que l’image est bien un calque ReShade.");
  }
  const note = warnings.join(" ");
  const summary = recognition.excluded || note
    ? `${label} · Fichiers retenus : ${candidates.length} · Exclus : ${recognition.excluded}. ${note}`
    : "";
  status("");
  await previewProfile(summary, true);
}
async function commitProfile() {
  status(previousCitizen
    ? "Sauvegarde et remplacement du pack Citizen…"
    : "Sauvegarde et installation en cours…");
  state = await api(
    applyKind === "package" ? "apply_package" : "commit_configuration",
    { token: applyToken },
  );
  applyToken = null;
  if (previousCitizen) pageState.profiles = 0;
  view("list", "Mes profils");
  manage(false);
  status(previousCitizen
    ? `Profil appliqué · Ancien Citizen dans Mes profils · ${previousCitizen}`
    : "Profil appliqué");
}
$("#confirm-apply").onclick = () => run(commitProfile);
$("#cancel-apply").onclick = () => {
  applyToken = null;
  view("details", current.name);
};
$("#delete-profile").onclick = () => view("delete", current.name);
$("#cancel-delete").onclick = () => run(() => showProfile(current));
$("#confirm-delete").onclick = () =>
  run(async () => {
    state = await api("delete_profile", { id: current.id });
    current = null;
    view("list", "Mes profils");
    status("Profil supprimé · fichiers conservés");
  });
$("#undo").onclick = () =>
  run(async () => {
    state = await api("undo_direct");
    status("État précédent restauré");
  });
$("#recover").onclick = () =>
  run(async () => {
    state = await api("recover");
    status("Fichiers récupérés");
  });
$("#target-game").onchange = () => {
  targetExplicit = true;
  backupOffer();
  controls();
};
$("#show-backup").onclick = () => view("backup", "Sauvegarder le jeu");
$("#back-backup").onclick = () => view("target", "Destination du pack");
$("#backup-current").onclick = () =>
  run(async () => {
    const result = await api("capture_installation", {
      id: $("#backup-current").dataset.base,
      name: "Configuration avant mes packs",
    });
    state = result.state;
    status("Configuration actuelle sauvegardée");
    view("target", "Destination du pack");
  });
$("#locate-game").onclick = () =>
  run(async () => {
    const path = await tauri.dialog.open({ directory: true, multiple: false });
    if (!path) return;
    const result = await api("folder_base", { folder: path });
    state = result.state;
    if (!result.base)
      throw new Error(
        "Choisissez l’installation de FiveM ou GTA V, pas le dossier de vos mods.",
      );
    const base = state.profiles.find((p) => p.id === result.base);
    const target = targets().find(
      (t) => t.root.toLowerCase() === base?.folder?.toLowerCase(),
    );
    targetExplicit = true;
    renderTargets(target?.id);
  });
async function backToList() {
  await api("cancel_import");
  sources = [];
  candidates = [];
  editing = null;
  current = null;
  view("list", "Mes profils");
}
async function navigateBack() {
  if (lastView === "cache" || lastView === "cache-target") {
    cacheSettings();
    return;
  }
  if (lastView === "settings") {
    returnFromSettings();
    return;
  }
  if (lastView === "palettes") {
    view("settings", "Paramètres");
    renderSettings();
    return;
  }
  if (lastView === "inspect") {
    view(
      inspectReturn,
      inspectReturn === "details"
        ? current?.name || "Profil"
        : inspectReturn === "apply"
          ? "Appliquer le profil"
          : inspectReturn === "cache" || inspectReturn === "cache-target"
            ? "Vider les caches"
            : inspectReturn === "settings" ? "Paramètres" : "Nouveau profil",
    );
    return;
  }
  if (lastView === "name") {
    view("target", "Destination du pack");
    return;
  }
  if (lastView === "target") {
    view("files", "Nouveau profil");
    return;
  }
  if (lastView === "backup") {
    view("target", "Destination du pack");
    return;
  }
  if (lastView === "apply" || lastView === "delete") {
    view("details", current.name);
    return;
  }
  await backToList();
}
$("#reshade-help").onclick = () =>
  tauri.core
    .invoke("open_official", { link: "reshade" })
    .catch(() => status("Impossible d’ouvrir ReShade", true));
$("#settings").onclick = () => {
  if (lastView === "settings" || lastView === "palettes") {
    returnFromSettings();
    return;
  }
  settingsReturn = {
    name: lastView,
    title: $("#panel-title").textContent,
    managed: $("#app").classList.contains("manage"),
  };
  view("settings", "Paramètres");
  manage(true);
  renderSettings();
};
function cacheSettings() {
  cachePlan = null;
  view("settings", "Paramètres");
  renderSettings();
}
function cacheTargets() {
  const select = $("#cache-target");
  select.replaceChildren();
  for (const installation of targets().filter((t) => t.game === "five_m")) {
    const option = document.createElement("option");
    option.value = installation.id;
    option.textContent = installation.root;
    select.append(option);
  }
  view("cache-target", "Vider les caches");
  controls();
}
async function previewCaches(id) {
  cachePlan = null;
  cacheInstallation = id;
  const preview = await api("preview_caches", { installation: id });
  cachePlan = preview;
  $("#cache-size").textContent = preview.files
    ? `${fileCount(preview.files)} · ${(preview.bytes / 1048576).toLocaleString("fr-FR", { maximumFractionDigits: 1 })} Mo`
    : "Les caches sont déjà vides.";
  $("#cache-size").title = preview.root;
  view("cache", "Vider les caches");
}
$("#cache-choice").onclick = () => run(async () => {
  cachePlan = null;
  const clients = targets().filter((t) => t.game === "five_m");
  const selected = clients.find((t) => t.root.toLowerCase() === active()?.folder?.toLowerCase());
  if (selected || clients.length === 1) await previewCaches((selected || clients[0]).id);
  else cacheTargets();
});
$("#cache-preview").onclick = () => run(() => previewCaches($("#cache-target").value));
$("#cache-refresh").onclick = () => run(() => previewCaches(cacheInstallation));
$("#cache-confirm").onclick = () => run(async () => {
  if (!cachePlan?.files) return;
  const token = cachePlan.token;
  cachePlan = null;
  $("#cache-size").textContent = "Nettoyage en cours…";
  $("#cache-size").classList.add("clearing");
  try {
    const result = await api("clear_caches", { token });
    cacheSettings();
    const size = (result.bytes / 1048576).toLocaleString("fr-FR", {
      maximumFractionDigits: 1,
    });
    const files = result.files === 1 ? "1 fichier supprimé"
      : `${result.files.toLocaleString("fr-FR")} fichiers supprimés`;
    status(`Caches vidés · ${files} · ${size} Mo`);
  } catch (error) {
    $("#cache-size").textContent = "Nettoyage interrompu. Actualisez l’aperçu.";
    throw error;
  } finally {
    $("#cache-size").classList.remove("clearing");
  }
});
$("#cache-cancel").onclick = cacheSettings;
$("#cache-target-cancel").onclick = cacheSettings;
$("#cache-locate").onclick = () => run(async () => {
  const folder = await tauri.dialog.open({ directory: true, multiple: false });
  if (!folder) return;
  const result = await api("locate_cache_installation", { folder });
  state = result.state;
  await previewCaches(result.id);
});
$("#appearance-choice").onclick = () => {
  view("palettes", "Apparence");
  palettePage = Math.floor(
    appearance.palettes.findIndex((p) => p.id === appearance.current().id) / 6,
  );
  renderPalettes();
};
$("#motion-choice").onclick = () => {
  appearance.toggleMotion();
  renderSettings();
};
$("#palette-prev").onclick = () => {
  if (palettePage > 0) palettePage--;
  renderPalettes();
};
$("#palette-next").onclick = () => {
  if ((palettePage + 1) * 6 < appearance.palettes.length) palettePage++;
  renderPalettes();
};
$("#tools-back").onclick = () => run(navigateBack);
$("#show-error").onclick = () =>
  showInspector([["Erreur", errorMessage]], lastView, "Détails de l’erreur");
$("#error-details").onclick = () =>
  showInspector([["Erreur", errorMessage]], "list", "Détails de l’erreur");
$("#inspect-prev").onclick = () => {
  if (inspectIndex > 0) inspectIndex--;
  renderInspector();
};
$("#inspect-next").onclick = () => {
  if (inspectIndex < inspectPages.length - 1) inspectIndex++;
  renderInspector();
};
let resizeFrame;
window.addEventListener("resize", () => {
  cancelAnimationFrame(resizeFrame);
  resizeFrame = requestAnimationFrame(refreshPages);
});
$("#cancel-files").onclick = () => run(backToList);
$("#profile-toggle").onclick = () => {
  view("list", "Mes profils");
  manage(true);
};
$("#install-toggle").onclick = () =>
  run(async () => {
    await backToList();
    manage(false);
  });
$("#file-filter").oninput = renderInventory;
$("#github").onclick = () =>
  tauri.core
    .invoke("open_official", { link: "github" })
    .catch(() => status("Impossible d’ouvrir GitHub", true));
document.addEventListener("dragover", (e) => e.preventDefault());
document.addEventListener("drop", (e) => e.preventDefault());
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !busy) run(navigateBack);
});
async function init() {
  try {
    if (await tauri.core.invoke("native_material"))
      document.body.classList.add("native-material");
  } catch {}
  await run(async () => {
    state = await api("snapshot");
    view("list", "Mes profils");
    manage(false);
  });
  await tauri.webview.getCurrentWebview().onDragDropEvent((event) => {
    const { type, paths } = event.payload;
    document
      .querySelectorAll(".dragging")
      .forEach((e) => e.classList.remove("dragging"));
    if (type === "enter" || type === "over")
      $("#app").classList.contains("manage")
        ? $("#profiles-panel").classList.add("dragging")
        : $("#install-panel").classList.add("dragging");
    if (type === "drop" && !busy) run(() => dropSources(paths));
  });
}
let updateVersion = null;
let lastUpdateCheck = 0;
async function checkUpdates() {
  if (!tauri || busy || Date.now() - lastUpdateCheck < 300000) return;
  lastUpdateCheck = Date.now();
  try {
    const result = await tauri.core.invoke("check_updates");
    updateVersion = result.version || null;
    const button = $("#app-update");
    button.hidden = !updateVersion && !result.code_changed;
    button.textContent = updateVersion ? "Mettre à jour" : "Code disponible";
    button.title = updateVersion
      ? "Installer ModShift " + updateVersion
      : "Nouveaux commits sur GitHub · aucune version installable disponible";
    button.setAttribute("aria-label", button.title);
    controls();
  } catch {}
}
$("#app-update").onclick = async () => {
  if (!updateVersion) {
    tauri.core
      .invoke("open_official", { link: "repository" })
      .catch(() => status("Impossible d’ouvrir GitHub", true));
    return;
  }
  await run(async () => {
    status("Téléchargement et vérification de la mise à jour…");
    await tauri.core.invoke("install_update");
  });
  lastUpdateCheck = 0;
  await checkUpdates();
};
setInterval(checkUpdates, 1800000);
window.addEventListener("focus", checkUpdates);
init()
  .then(checkUpdates)
  .catch((e) => status(String(e), true));
