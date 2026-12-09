"use strict";
const $ = (s) => document.querySelector(s);
const tauri = window.__TAURI__;
let state,
  busy = false,
  current = null,
  editing = null,
  sources = [],
  candidates = [],
  inventory = [],
  applyToken = null,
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
function status(text, error = false) {
  $("#status").textContent = text;
  $("footer").hidden = !text;
  document.body.classList.toggle("error", error);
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
  $("#continue-files").disabled =
    busy || !candidates.length || !$("#target-game").value || state?.pending;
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
      $("#panel-error").textContent = message;
      $("#panel-error").hidden = false;
    } else {
      $("#error-details").hidden = false;
      $("#error-details").open = true;
      $("#error-text").textContent = message;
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
  lastView = name;
  for (const [id, key] of [
    ["profile-list", "list"],
    ["profile-tools", "details"],
    ["file-step", "files"],
    ["profile-form", "name"],
    ["delete-confirm", "delete"],
  ])
    $("#" + id).hidden = name !== key;
  $("#new-profile").hidden = name !== "list";
  $("#tools-back").hidden = name === "list";
  $("#panel-title").textContent = title;
  $("#panel-error").hidden = true;
}
function render() {
  $("#active-name").textContent =
    visibleProfiles().find((p) => p.id === state.selected)?.name ||
    "Mes profils";
  $("#undo").hidden = !state.can_undo || state.pending;
  $("#recover").hidden = !state.pending;
  $("#browse").hidden = state.pending;
  if (state.pending) {
    $("#drop-title").textContent = "Installation interrompue";
    $("#drop-subtitle").textContent =
      "Récupérez les fichiers avant de continuer.";
  }
  const list = $("#profile-list");
  list.replaceChildren();
  if (!visibleProfiles().length) {
    const p = document.createElement("p");
    p.className = "empty-state";
    p.textContent = "Vos packs, prêts à être appliqués.";
    list.append(p);
  }
  for (const p of visibleProfiles()) {
    const button = document.createElement("button");
    button.className = "profile-select";
    button.setAttribute("aria-label", p.name);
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
          : (state.profile_sizes?.[p.id] || 0) + " fichiers · enregistré";
    text.append(name, hint);
    const arrow = document.createElement("span");
    arrow.className = "row-arrow";
    arrow.textContent = state.applied_profile === p.id ? "✓" : "›";
    button.append(symbol, text, arrow);
    button.onclick = () => run(() => showProfile(p));
    list.append(button);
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
  const list = $("#file-list");
  list.replaceChildren();
  const query = $("#file-filter").value.toLocaleLowerCase();
  for (const file of inventory.filter((f) =>
    [f.name, f.relative, f.effect]
      .join(" ")
      .toLocaleLowerCase()
      .includes(query),
  )) {
    const details = document.createElement("details");
    details.className = "mod-entry";
    const summary = document.createElement("summary");
    const text = document.createElement("span");
    const name = document.createElement("strong");
    name.textContent = file.name;
    const effect = document.createElement("span");
    effect.className = "muted";
    effect.textContent = file.effect;
    text.append(name, effect);
    summary.append(text);
    details.append(summary);
    const info = document.createElement("dl");
    for (const [label, value] of [
      ["Destination", file.absolute],
      ["Chemin", file.relative],
      ["Type", file.kind],
      ["Rôle", file.effect],
      ["Certitude", file.confidence],
      ["Source", file.evidence],
      ["Ressources", file.resources?.join("\n")],
    ]) {
      if (!value) continue;
      const dt = document.createElement("dt");
      dt.textContent = label;
      const dd = document.createElement("dd");
      dd.textContent = value;
      info.append(dt, dd);
    }
    details.append(info);
    list.append(details);
  }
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
  $("#locate-game").hidden = choices.length > 0;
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
  $("#source-count").textContent = candidates.length + " fichiers";
  const list = $("#source-list");
  list.replaceChildren();
  sources.forEach((source, i) => {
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
    list.append(row);
  });
  renderTargets();
  controls();
}
async function previewSources(next) {
  const target = $("#target-game").value;
  if (!next.length) {
    candidates = [];
    sources = [];
  } else {
    const result = await api("preview_import", { sources: next });
    candidates = result.candidates;
    sources = next;
  }
  renderSources();
  renderTargets(target);
}
async function beginFiles(paths = [], profile = null) {
  await api("cancel_import");
  current = null;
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
  return (await tauri.dialog.open({ multiple: true, directory: false })) || [];
}
async function addSources(paths) {
  if (!paths?.length) return;
  if (lastView !== "files" && lastView !== "name") await beginFiles(paths);
  else {
    view("files", editing ? "Modifier le profil" : "Nouveau profil");
    await previewSources([...new Set([...sources, ...paths])]);
  }
}
$("#new-profile").onclick = () =>
  run(async () => {
    await beginFiles();
    await addSources(await chooseFiles());
  });
$("#browse").onclick = () =>
  run(async () => {
    await beginFiles();
    await addSources(await chooseFiles());
  });
$("#add-files").onclick = () =>
  run(async () => addSources(await chooseFiles()));
$("#continue-files").onclick = () => {
  view("name", editing ? "Modifier le profil" : "Nouveau profil");
  $("#save-summary").textContent =
    candidates.length +
    " fichiers · " +
    $("#target-game").selectedOptions[0].textContent +
    " · installation après Appliquer";
  $("#save-profile").textContent = editing ? "Enregistrer" : "Créer le profil";
  $("#profile-name").focus();
};
$("#back-files").onclick = () =>
  view("files", editing ? "Modifier le profil" : "Nouveau profil");
$("#profile-form").onsubmit = (e) => {
  e.preventDefault();
  run(async () => {
    const response = await api("save_package", {
      id: editing?.id || null,
      name: $("#profile-name").value,
      installation: $("#target-game").value,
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
$("#apply-profile").onclick = () =>
  run(async () => {
    applyKind = current.kind === "package" ? "package" : "configuration";
    const preview = await api("preview_" + applyKind, { id: current.id });
    applyToken = preview.token;
    const changes = preview.changes;
    $("#restore-summary").textContent = changes.length
      ? changes.length +
        " fichiers concernés. L’état précédent pourra être restauré."
      : "Cette configuration est déjà appliquée.";
    $("#restore-files").textContent = changes
      .map((c) =>
        typeof c === "string"
          ? c
          : { add: "Ajouter", replace: "Remplacer", remove: "Retirer" }[
              c.action
            ] +
            " · " +
            c.path,
      )
      .join("\n");
    $("#restore-preview").hidden = false;
    $("#confirm-apply").textContent = changes.length
      ? "Confirmer et appliquer"
      : "Terminer";
    $("#restore-preview").scrollIntoView({ block: "nearest" });
  });
$("#confirm-apply").onclick = () =>
  run(async () => {
    state = await api(
      applyKind === "package" ? "apply_package" : "commit_configuration",
      { token: applyToken },
    );
    applyToken = null;
    view("list", "Mes profils");
    manage(false);
    status("Profil appliqué");
  });
$("#cancel-apply").onclick = () => {
  applyToken = null;
  $("#restore-preview").hidden = true;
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
  backupOffer();
  controls();
};
$("#backup-current").onclick = () =>
  run(async () => {
    const result = await api("capture_installation", {
      id: $("#backup-current").dataset.base,
      name: "Configuration avant mes packs",
    });
    state = result.state;
    status("Configuration actuelle sauvegardée");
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
    renderTargets();
  });
async function backToList() {
  await api("cancel_import");
  sources = [];
  candidates = [];
  editing = null;
  current = null;
  view("list", "Mes profils");
}
$("#tools-back").onclick = () =>
  run(async () => {
    if (lastView === "name") view("files", "Nouveau profil");
    else await backToList();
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
  if (e.key === "Escape" && !busy)
    run(async () => {
      if (lastView === "name") view("files", "Nouveau profil");
      else {
        await backToList();
        manage(false);
      }
    });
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
    if (type === "drop" && !busy) run(() => addSources(paths));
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
