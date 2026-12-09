"use strict";
const $ = (s) => document.querySelector(s);
const tauri = window.__TAURI__;
let state,
  busy = false,
  editing = null,
  folder = null,
  timer,
  conflictProfile = null;
let updateProfile = null,
  pendingSources = null,
  inventoryFiles = [];
let detectedBase = null,
  detectedInfo = null;
let detailProfile = null,
  restoreToken = null;
const api = (action, data = {}) => {
  if (!tauri)
    return Promise.reject(
      new Error("Ouvrez ModShift depuis l’application de bureau."),
    );
  return tauri.core.invoke("modshift", { request: { action, ...data } });
};
const active = () => state?.profiles.find((p) => p.id === state.selected);
const manage = (value) => {
  $("#app").classList.toggle("manage", value);
  $("#profile-toggle").setAttribute("aria-expanded", String(value));
  $(".profile-content").inert = !value;
  $(".install-content").inert = value;
  $("#profile-toggle").inert = value;
  $("#profile-toggle").setAttribute("aria-hidden", String(value));
  $("#install-toggle").inert = !value;
  $("#install-toggle").setAttribute("aria-hidden", String(!value));
};
function status(text, error = false) {
  $("footer").hidden = !text;
  $("#status").textContent = text;
  document.body.classList.toggle("error", error);
}
function reset() {
  document.body.classList.remove("success");
  $("#drop-title").textContent = "Déposez vos fichiers";
  $("#drop-subtitle").textContent = "Ils seront installés automatiquement.";
  $("#browse").hidden = false;
  $("#browse").textContent = active()?.folder ? "Parcourir" : "Créer un profil";
  $("#error-details").hidden = true;
  if (active()?.kind === "base" || active()?.kind === "saved") {
    $("#drop-title").textContent = active().name;
    $("#drop-subtitle").textContent =
      "Créez un profil depuis Vanilla ou choisissez une configuration.";
    $("#browse").textContent = "Créer un profil";
  } else if (!active()?.folder) {
    $("#drop-title").textContent = "Choisissez votre dossier";
    $("#drop-subtitle").textContent =
      "Créez un profil pour installer vos fichiers.";
  }
  if (updateProfile === active()?.id) {
    $("#drop-title").textContent = "Mettre à jour le profil";
    $("#drop-subtitle").textContent =
      "Les nouveaux fichiers compléteront cette configuration.";
    $("#browse").textContent = "Choisir des fichiers";
  }
}
function render() {
  $("#active-name").textContent = active()?.name || "Mes profils";

  $("#undo").hidden = !state.can_undo;
  $("#recover").hidden = !state.pending;
  $("#restore-legacy").hidden = !state.active || state.pending;
  if (state.pending) {
    $("#drop-title").textContent = "Installation interrompue";
    $("#drop-subtitle").textContent =
      "Restaurez les fichiers avant de continuer.";
    $("#browse").hidden = true;
    $("#undo").hidden = true;
    status("Récupération nécessaire", true);
  }
  const list = $("#profile-list");
  list.replaceChildren();
  for (const [label, profiles] of [
    ["Vanilla", state.profiles.filter((p) => p.kind === "base")],
    ["Configurations", state.profiles.filter((p) => p.kind !== "base")],
  ]) {
    if (!profiles.length) continue;
    if (state.profiles.some((p) => p.kind === "base")) {
      const title = document.createElement("div");
      title.className = "profile-group";
      title.textContent = label;
      list.append(title);
    }
    for (const profile of profiles) {
      const row = document.createElement("div");
      row.className = "profile-row";
      const select = document.createElement("button");
      select.className = "profile-select";
      select.setAttribute("aria-label", profile.name);
      select.innerHTML =
        '<span class="profile-symbol" aria-hidden="true"></span><span class="profile-text"><span class="profile-label"></span><span class="profile-hint"></span></span><span class="check" aria-hidden="true"></span>';
      const symbol = select.querySelector(".profile-symbol");
      symbol.innerHTML =
        profile.kind === "base"
          ? '<svg viewBox="0 0 24 24" fill="none"><path d="M12 3 4.5 6v5.5c0 4 3 7 7.5 9.5 4.5-2.5 7.5-5.5 7.5-9.5V6L12 3Z"/><path d="m8.5 12 2.5 2.5 4.5-5"/></svg>'
          : profile.kind === "saved"
            ? '<svg viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="8"/><path d="M12 7v5l3 2"/></svg>'
            : '<svg viewBox="0 0 24 24" fill="none"><path d="M3 7V5.5A1.5 1.5 0 0 1 4.5 4h5L12 7h7.5A1.5 1.5 0 0 1 21 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5V7Z"/></svg>';
      select.querySelector(".profile-label").textContent = profile.name;
      const count = state.profile_sizes?.[profile.id];
      select.querySelector(".profile-hint").textContent =
        profile.kind === "base"
          ? "Fichiers d’origine · profil protégé"
          : profile.kind === "saved"
            ? "Configuration sauvegardée"
            : profile.base_id
              ? "Depuis Vanilla" +
                (count ? " · " + count + " fichiers" : " · aucun mod")
              : profile.folder || "Choisir un dossier";
      select.querySelector(".check").textContent =
        state.selected === profile.id ? "✓" : "";
      select.setAttribute(
        "aria-current",
        String(state.selected === profile.id),
      );
      select.title = profile.folder || profile.name;
      select.onclick = () =>
        run(async () => {
          updateProfile = null;
          state = await api("select_profile", { id: profile.id });
          closeForm();
          if (!profile.folder) form(profile);
          else await profileTools(profile);
        });
      const more = document.createElement("button");
      more.className = "profile-more";
      more.textContent = "···";
      more.setAttribute("aria-label", "Modifier " + profile.name);
      more.onclick = (e) => menu(profile, e.clientX, e.clientY);
      row.oncontextmenu = (e) => {
        e.preventDefault();
        menu(profile, e.clientX, e.clientY);
      };
      row.append(select, more);
      list.append(row);
    }
  }
}
function controls() {
  document
    .querySelectorAll(
      "#app-update,.profile-select,.profile-more,#new-profile,#choose-folder,#browse,#undo,#replace,#reject,#recover,#restore-legacy,#profile-form button[type=submit],#profile-tools button,#save-detected,#tools-back,#configure-detected",
    )
    .forEach((button) => {
      button.disabled =
        busy ||
        button.dataset.unavailable === "true" ||
        Boolean(state?.pending && button.id !== "recover");
    });
}
async function run(task, progress = false) {
  if (busy) return;
  clearTimeout(timer);
  busy = true;
  document.body.classList.add("busy");
  $("#app").setAttribute("aria-busy", "true");
  $("#context-menu").hidden = true;
  $("#form-error").hidden = true;
  document.body.classList.toggle("installing", progress);
  controls();
  try {
    await task();
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    if (detailProfile && !$("#profile-tools").hidden) {
      $("#tools-error").textContent = message;
      $("#tools-error").hidden = false;
      status("Vérifiez la configuration", true);
    } else if (
      !$("#profile-form").hidden &&
      $("#app").classList.contains("manage")
    ) {
      $("#form-error").textContent = message;
      $("#form-error").hidden = false;
      status("Vérifiez le profil", true);
    } else {
      manage(false);
      reset();
      $("#drop-title").textContent = "Installation non terminée";
      $("#drop-subtitle").textContent = message.split("\n")[0];
      $("#error-details").hidden = false;
      $("#error-details").open = false;
      $("#error-text").textContent = message;
      status("Une vérification est nécessaire", true);
      if (conflictProfile) {
        conflictProfile = null;
        $("#conflict").hidden = true;
        try {
          await api("cancel_import");
        } catch {}
      }
    }
    try {
      state = await api("snapshot");
    } catch {}
  } finally {
    busy = false;
    document.body.classList.remove("busy", "installing");
    $("#app").setAttribute("aria-busy", "false");
    if (state) render();
    controls();
  }
}
function form(profile = null) {
  $("#tools-back").hidden = true;
  $("#current-offer").hidden = true;
  detectedBase = null;
  detectedInfo = null;
  $("#profile-tools").hidden = true;
  $("#tools-back").hidden = true;
  updateProfile = null;
  $("#current-offer").hidden = true;
  detectedBase = null;
  detectedInfo = null;
  detailProfile = null;
  restoreToken = null;
  $("#panel-title").textContent = profile
    ? "Modifier le profil"
    : "Nouveau profil";
  $("#form-error").hidden = true;
  editing = profile;
  folder = profile?.folder || null;
  $("#profile-form").hidden = false;
  $("#profile-list").hidden = true;
  $("#new-profile").hidden = true;
  $("#profile-name").value = profile?.name || "";
  $("#folder-path").textContent = folder || "";
  $(
    "#profile-form button[type=submit],#profile-tools button,#save-detected,#tools-back,#configure-detected",
  ).textContent = profile ? "Enregistrer" : "Créer le profil";
  manage(true);
  $("#profile-name").focus();
}
function closeForm() {
  updateProfile = null;
  $("#profile-tools").hidden = true;
  $("#tools-back").hidden = true;
  $("#current-offer").hidden = true;
  detectedBase = null;
  detectedInfo = null;
  detailProfile = null;
  restoreToken = null;
  $("#panel-title").textContent = "Mes profils";
  $("#form-error").hidden = true;
  $("#profile-form").hidden = true;
  $("#profile-list").hidden = false;
  $("#new-profile").hidden = false;
  editing = null;
  folder = null;
}
async function chooseFolder() {
  return tauri?.dialog.open({ directory: true, multiple: false });
}
async function setFolder(path) {
  folder = path;
  $("#folder-path").textContent = path;
  if (!$("#profile-name").value.trim()) {
    const parts = path.replace(/[\\/]+$/, "").split(/[\\/]/);
    let name = parts.pop();
    if (/^(mods?|plugins|addons|data)$/i.test(name) && parts.length)
      name = parts.pop();
    $("#profile-name").value = name;
  }
  if (!editing) {
    const response = await api("folder_base", { folder: path });
    state = response.state;
    detectedBase = response.base;
    detectedInfo = null;
    $("#current-offer").hidden = !detectedBase;
    $("#profile-form button[type=submit]").dataset.unavailable = "false";
    if (detectedBase) {
      detectedInfo = await api("base_view", { id: detectedBase });
      $("#profile-form button[type=submit]").dataset.unavailable =
        detectedInfo.ready ? "false" : "true";
      $("#current-summary").textContent = detectedInfo.ready
        ? "Point de départ : Vanilla. L’état présent peut être sauvegardé séparément."
        : "Origine non référencée : préparez Vanilla ou sauvegardez l’état actuel.";
    }
  }
}
async function saveProfile() {
  if (!folder) throw new Error("Choisissez un dossier de destination.");
  state = await api("edit_profile", {
    id: editing?.id || null,
    name: $("#profile-name").value,
    folder,
    duplicate: false,
  });
  closeForm();
  manage(false);
  status("");
  if (pendingSources) {
    const sources = pendingSources;
    pendingSources = null;
    setTimeout(() => install(sources), 0);
  }
}
function menu(profile, x, y) {
  const box = $("#context-menu");
  box.replaceChildren();
  if (profile.kind === "base") {
    const button = document.createElement("button");
    button.textContent = "Configurer Vanilla";
    button.onclick = () => run(() => profileTools(profile));
    box.append(button);
    box.hidden = false;
    box.style.left = Math.max(8, Math.min(x, innerWidth - 205)) + "px";
    box.style.top = Math.max(8, Math.min(y, innerHeight - 60)) + "px";
    return;
  }
  const items = [
    ["Renommer", () => form(profile)],
    ["Modifier le dossier", () => form(profile)],
    [
      "Ouvrir le dossier",
      () =>
        run(() => tauri.core.invoke("open_profile_folder", { id: profile.id })),
    ],
    [
      "Dupliquer",
      () =>
        run(async () => {
          state = await api("edit_profile", {
            id: profile.id,
            name: (() => {
              const base = Array.from(profile.name).slice(0, 48).join("");
              let name = base + " — copie",
                index = 2;
              while (
                state.profiles.some(
                  (p) =>
                    p.name.toLocaleLowerCase() === name.toLocaleLowerCase(),
                )
              )
                name = base + " — copie " + index++;
              return name;
            })(),
            folder: null,
            duplicate: true,
          });
          closeForm();
          manage(false);
          reset();
          status("Profil dupliqué");
        }),
    ],
    [
      "Supprimer le profil",
      () =>
        run(async () => {
          state = await api("delete_profile", { id: profile.id });
          if (state.pending) return;
          if (!state.profiles.length) form();
        }),
    ],
  ];
  for (const [label, action] of items.filter(
    ([label]) =>
      !profile.base_id || !["Modifier le dossier", "Dupliquer"].includes(label),
  )) {
    const button = document.createElement("button");
    button.textContent = label;
    button.setAttribute("role", "menuitem");
    button.onclick = () => {
      box.hidden = true;
      action();
    };
    box.append(button);
  }
  box.hidden = false;
  box.style.left = Math.max(8, Math.min(x, innerWidth - 205)) + "px";
  box.style.top =
    Math.max(8, Math.min(y, innerHeight - box.offsetHeight - 8)) + "px";
  box.querySelector("button").focus();
}
async function finishInstall(id, replace = false) {
  $("#error-details").hidden = true;
  const response = await api("install_direct", {
    id,
    replace,
    updating: updateProfile === id,
  });
  state = response.state;
  if (response.result.conflicts.length) {
    conflictProfile = id;
    $("#conflict").hidden = false;
    $("#browse").hidden = true;
    $("#drop-title").textContent = "Des fichiers existent déjà";
    $("#drop-subtitle").textContent =
      response.result.conflicts.length +
      (response.result.conflicts.length === 1
        ? " fichier différent. L’original sera sauvegardé."
        : " fichiers différents. Les originaux seront sauvegardés.");
    $("#conflict-text").textContent = response.result.conflicts
      .slice(0, 3)
      .join(", ");
    $("#conflict-files").textContent = response.result.conflicts.join("\n");
    $("#conflict-details").open = false;
    status("Votre décision est nécessaire");
    return;
  }
  conflictProfile = null;
  $("#conflict").hidden = true;
  document.body.classList.add("success");
  $("#drop-title").textContent = response.result.installed
    ? response.result.installed +
      (response.result.installed === 1
        ? " fichier installé"
        : " fichiers installés")
    : "Déjà en place";
  $("#drop-subtitle").textContent = response.result.duplicates
    ? response.result.duplicates +
      (response.result.duplicates === 1
        ? " doublon ignoré."
        : " doublons ignorés.")
    : "Tout est en place.";
  $("#browse").hidden = true;
  status("Installation terminée");
  timer = setTimeout(() => {
    reset();
    status("");
  }, 4500);
}
async function install(paths) {
  if (busy || conflictProfile || !paths?.length) return;
  if (!active()?.folder) {
    form(active() || null);
    return;
  }
  if (
    (active().base_id ||
      active().kind === "base" ||
      active().kind === "saved") &&
    updateProfile !== active().id &&
    (active().kind !== "destination" ||
      (state.profile_sizes?.[active().id] || 0) > 0)
  ) {
    pendingSources = paths;
    await run(() => newProfileForm(active().folder));
    return;
  }
  const id = active().id;
  manage(false);
  reset();
  await run(async () => {
    $("#drop-title").textContent = "Installation en cours";
    $("#drop-subtitle").textContent = "Vérification et copie sécurisée…";
    $("#browse").hidden = true;
    status("Installation en cours…");
    await api("preview_import", { sources: paths });
    await finishInstall(id);
  }, true);
}
async function newProfileForm(root = null) {
  root = root || active()?.folder || null;
  form();
  if (root) {
    await setFolder(root);
    $("#profile-name").value = "";
    $("#profile-name").focus();
  }
}

function renderInventory() {
  const query = $("#file-filter").value.trim().toLocaleLowerCase();
  const list = $("#file-list");
  list.replaceChildren();
  for (const file of inventoryFiles.filter((f) =>
    [f.name, f.relative, f.effect, f.kind]
      .join(" ")
      .toLocaleLowerCase()
      .includes(query),
  )) {
    const item = document.createElement("details");
    item.className = "mod-entry";
    const summary = document.createElement("summary");
    const sign = document.createElement("span");
    sign.className = "file-status " + file.status;
    sign.textContent =
      { added: "+", modified: "~", removed: "−", unverified: "·" }[
        file.status
      ] || "·";
    const text = document.createElement("span");
    text.className = "file-title";
    const name = document.createElement("strong");
    name.textContent = file.name;
    const role = document.createElement("span");
    role.textContent = file.effect;
    text.append(name, role);
    summary.append(sign, text);
    item.append(summary);
    const info = document.createElement("dl");
    for (const [label, value] of [
      [
        "État",
        {
          added: "Ajouté",
          modified: "Modifié",
          removed: "Retiré",
          unverified: "Origine non vérifiée",
        }[file.status],
      ],
      ["Chemin du pack", file.relative],
      ["Emplacement", file.absolute],
      ["Type", file.kind],
      ["Rôle", file.effect],
      ["Certitude", file.confidence],
      ["Source", file.evidence],
    ]) {
      const term = document.createElement("dt");
      term.textContent = label;
      const detail = document.createElement("dd");
      detail.textContent = value || "Non disponible";
      info.append(term, detail);
    }
    if (file.resources?.length) {
      const term = document.createElement("dt");
      term.textContent = "Ressources déclarées";
      const value = document.createElement("dd");
      value.textContent = file.resources.join("\n");
      value.className = "resource-paths";
      info.append(term, value);
    }
    if (!file.available && file.status !== "removed") {
      const warning = document.createElement("dd");
      warning.textContent =
        "Copie de sauvegarde indisponible : la restauration sera refusée.";
      info.append(warning);
    }
    item.append(info);
    list.append(item);
  }
  if (!list.children.length) {
    const empty = document.createElement("p");
    empty.className = "inventory-empty";
    empty.textContent = inventoryFiles.length
      ? "Aucun fichier ne correspond."
      : "Aucun fichier ajouté à ce profil.";
    list.append(empty);
  }
}
$("#file-filter").oninput = renderInventory;

async function profileTools(profile) {
  detailProfile = profile;
  restoreToken = null;
  updateProfile = null;
  $("#profile-form").hidden = true;
  $("#profile-list").hidden = true;
  $("#new-profile").hidden = true;
  $("#profile-tools").hidden = false;
  $("#tools-back").hidden = false;
  $("#panel-title").textContent = profile.name;
  $("#panel-title").title = profile.name;
  $("#tools-error").hidden = true;
  $("#restore-preview").hidden = true;
  manage(true);
  const details = await api("profile_details", { id: profile.id });
  const info =
    profile.base_id || profile.kind === "base" || profile.kind === "saved"
      ? await api("base_view", { id: profile.id })
      : null;
  detectedInfo = info;
  inventoryFiles = details.files;
  $("#file-filter").value = "";
  $("#profile-inventory").hidden = profile.kind === "base";
  $("#file-filter").hidden = details.files.length < 5;
  $("#inventory-count").textContent =
    details.files.length +
    (details.files.length === 1 ? " fichier" : " fichiers");
  $("#inventory-origin").textContent =
    details.scope.includes("indisponible") ||
    details.scope.includes("non garantie")
      ? "origine non vérifiée"
      : profile.base_id
        ? "vs Vanilla"
        : "imports";
  $("#base-status").textContent = details.scope;
  $("#base-detected").hidden = profile.kind !== "base";
  if (info)
    $("#base-detected").textContent =
      info.detected +
      (info.detected === 1
        ? " fichier de mod détecté"
        : " fichiers de mods détectés") +
      (info.modified
        ? " · " + info.modified + " différences avec la base"
        : "");
  $("#capture-current").hidden = profile.kind !== "base";
  $("#capture-current").textContent = "Sauvegarder l’état actuel";
  $("#reference-folder").hidden = profile.kind !== "base" || info?.ready;
  $("#official-guides").hidden = !info || info.ready || profile.kind !== "base";
  $("#official-guides").open = false;
  $("#new-from-base").hidden = !info?.ready || profile.kind !== "base";
  $("#update-profile").hidden = profile.kind === "base";
  $("#update-profile").dataset.unavailable = details.can_update
    ? "false"
    : "true";
  $("#update-profile").textContent = profile.base_id
    ? "Mettre à jour"
    : "Ajouter des fichiers";
  $("#preview-state").textContent =
    profile.kind === "base" ? "Restaurer Vanilla" : "Activer ce profil";
  $("#preview-state").hidden =
    profile.kind === "base" ? !info?.ready : !details.can_restore;
  $("#preview-state").dataset.unavailable = (
    profile.kind === "base" ? info?.ready : details.can_restore
  )
    ? "false"
    : "true";
  $("#preview-state").classList.toggle("primary", profile.kind !== "base");
  $("#profile-tools").classList.toggle(
    "with-inventory",
    profile.kind !== "base",
  );
  renderInventory();
}
$("#new-from-base").onclick = () =>
  run(() => newProfileForm(detailProfile.folder));
$("#configure-detected").onclick = () =>
  run(() => profileTools(state.profiles.find((p) => p.id === detectedBase)));
$("#update-profile").onclick = () => {
  const id = detailProfile.id;
  closeForm();
  updateProfile = id;
  manage(false);
  reset();
  $("#drop-title").textContent = "Mettre à jour le profil";
  $("#drop-subtitle").textContent =
    "Les nouveaux fichiers compléteront cette configuration.";
  $("#browse").textContent = "Choisir des fichiers";
  status("");
};
$("#save-detected").onclick = () =>
  run(async () => {
    const name = Array.from(
      $("#profile-name").value.trim() || "Configuration actuelle",
    )
      .slice(0, 48)
      .join("");
    const response = await api(
      detectedInfo?.ready ? "capture_current" : "capture_installation",
      { id: detectedBase, name },
    );
    state = response.state;
    closeForm();
    manage(false);
    reset();
    status("Configuration actuelle sauvegardée");
  });
document.querySelectorAll("[data-official]").forEach(
  (button) =>
    (button.onclick = async () => {
      try {
        await tauri.core.invoke("open_official", {
          link: button.dataset.official,
        });
      } catch {
        status("Impossible d’ouvrir l’aide officielle", true);
      }
    }),
);
$("#tools-back").onclick = () => {
  closeForm();
  render();
};
$("#reference-folder").onclick = () =>
  run(async () => {
    const path = await chooseFolder();
    if (!path) return;
    state = await api("set_base_reference", { id: detailProfile.id, path });
    await profileTools(detailProfile);
  });
$("#capture-current").onclick = () =>
  run(async () => {
    const response = await api(
      detectedInfo?.ready ? "capture_current" : "capture_installation",
      {
        id: detailProfile.id,
        name: "Configuration actuelle",
      },
    );
    state = response.state;
    closeForm();
    manage(false);
    reset();
    status("Configuration sauvegardée");
  });
$("#preview-state").onclick = () =>
  run(async () => {
    const result = await api("preview_configuration", { id: detailProfile.id });
    restoreToken = result.token;
    $("#restore-preview").hidden = false;
    $("#restore-summary").textContent =
      result.changes.length === 0
        ? "Cette configuration est déjà appliquée."
        : result.changes.length +
          " fichiers seront modifiés. L’état actuel sera sauvegardé.";
    $("#restore-files").textContent = result.changes.join("\n");
    $("#confirm-state").textContent = result.changes.length
      ? "Appliquer et sauvegarder l’état actuel"
      : "Utiliser ce profil";
  });
$("#confirm-state").onclick = () =>
  run(async () => {
    state = await api("commit_configuration", { token: restoreToken });
    closeForm();
    manage(false);
    reset();
    status("Configuration appliquée");
  }, true);
$("#github").onclick = async () => {
  try {
    await tauri.core.invoke("open_official", { link: "github" });
  } catch (error) {
    status("Impossible d’ouvrir GitHub", true);
  }
};
$("#profile-toggle").onclick = () => {
  if (!conflictProfile) manage(true);
};
$("#install-toggle").onclick = () => {
  pendingSources = null;
  closeForm();
  manage(false);
};
$("#new-profile").onclick = () => {
  pendingSources = null;
  run(() => newProfileForm());
};
$("#cancel-form").onclick = () => {
  pendingSources = null;
  closeForm();
  if (!state?.profiles.length) {
    manage(false);
    reset();
    status("");
  }
};
$("#choose-folder").onclick = () =>
  run(async () => {
    const path = await chooseFolder();
    if (path) await setFolder(path);
  });
$("#profile-form").onsubmit = (e) => {
  e.preventDefault();
  run(saveProfile);
};
$("#browse").onclick = () => {
  if (
    (active()?.kind === "base" || active()?.kind === "saved") &&
    updateProfile !== active()?.id
  ) {
    run(() => newProfileForm(active().folder));
    return;
  }
  if (!active()?.folder) {
    form(active() || null);
    return;
  }
  if (!busy)
    tauri?.dialog
      .open({ multiple: true, directory: false })
      .then(install)
      .catch((e) => run(() => Promise.reject(e)));
};
$("#replace").onclick = () => run(() => finishInstall(conflictProfile, true));
$("#reject").onclick = () =>
  run(async () => {
    await api("cancel_import");
    conflictProfile = null;
    $("#conflict").hidden = true;
    reset();
    status("Installation annulée");
  });
$("#undo").onclick = () =>
  run(async () => {
    state = await api("undo_direct");
    reset();
    status("Installation annulée · fichiers restaurés");
  });
$("#restore-legacy").onclick = () =>
  run(async () => {
    state = await api("restore_legacy");
    reset();
    status("Anciens fichiers restaurés");
  }, true);
$("#recover").onclick = () =>
  run(async () => {
    state = await api("recover");
    reset();
    status("État précédent restauré");
  });
document.addEventListener("pointerdown", (e) => {
  if (!$("#context-menu").contains(e.target)) $("#context-menu").hidden = true;
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    pendingSources = null;
    $("#context-menu").hidden = true;
    if (!conflictProfile && state?.profiles.length) {
      closeForm();
      manage(false);
    }
  }
});
document.addEventListener("dragover", (e) => e.preventDefault());
document.addEventListener("drop", (e) => e.preventDefault());
async function init() {
  manage(false);
  if (tauri) {
    try {
      if (await tauri.core.invoke("native_material"))
        document.body.classList.add("native-material");
    } catch {}
  }
  await run(async () => {
    state = await api("snapshot");
    if (state.pending) return;
    if (!state.profiles.length) form();
    else if (!state.selected)
      state = await api("select_profile", {
        id: state.active || state.profiles[0].id,
      });
    reset();
  });
  if (tauri)
    await tauri.webview.getCurrentWebview().onDragDropEvent((event) => {
      const type = event.payload.type;
      const panel = $("#app").classList.contains("manage")
        ? $("#profiles-panel")
        : $("#install-panel");
      document
        .querySelectorAll(".dragging")
        .forEach((el) => el.classList.remove("dragging"));
      if (type === "over" || type === "enter") panel.classList.add("dragging");
      if (type === "drop" && !busy) {
        const paths = event.payload.paths;
        if ($("#app").classList.contains("manage"))
          run(async () => {
            if (paths.length !== 1)
              throw new Error("Déposez un seul dossier pour créer un profil.");
            form();
            await setFolder(paths[0]);
            if (!detectedBase || detectedInfo?.ready) await saveProfile();
          });
        else install(paths);
      }
    });
}
init()
  .then(checkUpdates)
  .catch(() => {});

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
