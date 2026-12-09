"use strict";
const $ = (s) => document.querySelector(s);
const tauri = window.__TAURI__;
let state,
  busy = false,
  editing = null,
  folder = null,
  timer,
  conflictProfile = null;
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
  $("#install-toggle").inert = !value;
};
function status(text, error = false) {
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
      "Configuration protégée. Gérez-la depuis Mes profils.";
    $("#browse").textContent = "Voir le profil";
  } else if (!active()?.folder) {
    $("#drop-title").textContent = "Choisissez votre dossier";
    $("#drop-subtitle").textContent =
      "Créez un profil pour installer vos fichiers.";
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
  $("#profile-list").replaceChildren();
  for (const profile of state.profiles) {
    const row = document.createElement("div");
    row.className = "profile-row";
    const select = document.createElement("button");
    select.className = "profile-select";
    select.innerHTML =
      '<span class="folder symbol"></span><span class="profile-label"></span><span class="check"></span>';
    select.querySelector(".profile-label").textContent = profile.name;
    select.querySelector(".check").textContent =
      state.selected === profile.id ? "✓" : "";
    select.title =
      profile.folder || "Choisir un dossier pour cet ancien profil";
    select.onclick = () =>
      run(async () => {
        state = await api("select_profile", { id: profile.id });
        closeForm();
        if (profile.kind === "base" || profile.kind === "saved")
          await profileTools(profile);
        else if (!profile.folder) form(profile);
        else {
          manage(false);
          reset();
          status("Prêt à installer");
        }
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
    $("#profile-list").append(row);
  }
}
function controls() {
  document
    .querySelectorAll(
      ".profile-select,.profile-more,#new-profile,#choose-folder,#browse,#undo,#replace,#reject,#recover,#restore-legacy,#profile-form button[type=submit],#profile-tools button,#save-detected",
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
    "#profile-form button[type=submit],#profile-tools button,#save-detected",
  ).textContent = profile ? "Enregistrer" : "Créer le profil";
  manage(true);
  $("#profile-name").focus();
}
function closeForm() {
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
    if (detectedBase) {
      detectedInfo = await api("base_view", { id: detectedBase });
      $("#current-summary").textContent = detectedInfo.ready
        ? "Une installation connue est présente. Vous pouvez sauvegarder son état actuel."
        : "Configuration actuelle non référencée. Sauvegardez-la sans la confondre avec Vanilla.";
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
  status("Prêt à installer");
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
  for (const [label, action] of items) {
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
  const response = await api("install_direct", { id, replace });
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
    status("Prêt à installer");
  }, 4500);
}
async function install(paths) {
  if (busy || conflictProfile || !paths?.length) return;
  if (!active()?.folder) {
    form(active() || null);
    return;
  }
  if (active().kind === "base" || active().kind === "saved") {
    await run(() => profileTools(active()));
    status("Créez un profil pour ajouter des mods");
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
async function profileTools(profile) {
  detailProfile = profile;
  restoreToken = null;
  $("#profile-form").hidden = true;
  $("#profile-list").hidden = true;
  $("#new-profile").hidden = true;
  $("#profile-tools").hidden = false;
  $("#tools-back").hidden = false;
  $("#panel-title").textContent = profile.name;
  $("#tools-error").hidden = true;
  $("#restore-preview").hidden = true;
  manage(true);
  const info = await api("base_view", { id: profile.id });
  detectedInfo = info;
  $("#base-status").textContent =
    profile.kind === "saved" && info.complete
      ? "Sauvegarde complète · origine non vérifiée"
      : info.ready
        ? "Originaux disponibles · référence fournie"
        : "Vanilla non vérifiée · originaux nécessaires";
  $("#base-detected").textContent =
    info.detected +
    (info.detected === 1
      ? " fichier de mod détecté"
      : " fichiers de mods détectés") +
    (info.modified ? " · " + info.modified + " différences avec la base" : "");
  $("#capture-current").textContent = "Sauvegarder l’état actuel";
  $("#official-guides").hidden = info.ready;
  $("#official-guides").open = false;
  $("#reference-folder").hidden = profile.kind !== "base";
  $("#preview-state").textContent =
    profile.kind === "base"
      ? "Restaurer Vanilla"
      : "Restaurer cette configuration";
  $("#preview-state").dataset.unavailable =
    profile.kind === "base" && !info.ready ? "true" : "false";
  $("#preview-state").hidden = profile.kind === "base" && !info.ready;
  $("#preview-state").disabled =
    busy || $("#preview-state").dataset.unavailable === "true";
}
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
      result.changes.length +
      " fichier(s) changeront. L’état actuel sera sauvegardé.";
    $("#restore-files").textContent = result.changes.join("\n");
  });
$("#confirm-state").onclick = () =>
  run(async () => {
    state = await api("commit_configuration", { token: restoreToken });
    closeForm();
    manage(false);
    reset();
    status("Configuration restaurée · état précédent sauvegardé");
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
  closeForm();
  manage(false);
};
$("#new-profile").onclick = () => form();
$("#cancel-form").onclick = () => {
  closeForm();
  if (!state?.profiles.length) {
    manage(false);
    reset();
    status("Créez votre premier profil");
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
  if (active()?.kind === "base" || active()?.kind === "saved") {
    run(() => profileTools(active()));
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
            await saveProfile();
          });
        else install(paths);
      }
    });
}
init();
