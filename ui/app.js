"use strict";
const $ = (s) => document.querySelector(s);
const tauri = window.__TAURI__;
let state,
  busy = false,
  editing = null,
  folder = null,
  timer,
  conflictProfile = null;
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
}
function render() {
  $("#active-name").textContent = active()?.name || "Mes profils";
  $("#profile-count").textContent = String(state.profiles.length);
  $("#undo").hidden = !state.can_undo;
  $("#recover").hidden = !state.pending;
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
        if (!profile.folder) form(profile);
        else manage(false);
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
async function run(task) {
  if (busy) return;
  clearTimeout(timer);
  busy = true;
  document.body.classList.add("busy");
  $("#app").setAttribute("aria-busy", "true");
  $("#error-details").hidden = true;
  try {
    await task();
  } catch (error) {
    manage(false);
    reset();
    status("Impossible de terminer l’opération", true);
    $("#drop-title").textContent = "Une vérification est nécessaire";
    $("#drop-subtitle").textContent = String(error).split("\n")[0];
    $("#error-details").hidden = false;
    $("#error-text").textContent = String(error);
    try {
      state = await api("snapshot");
    } catch {
      /* Keep original error visible. */
    }
  } finally {
    busy = false;
    document.body.classList.remove("busy");
    $("#app").setAttribute("aria-busy", "false");
    if (state) render();
  }
}
function form(profile = null) {
  editing = profile;
  folder = profile?.folder || null;
  $("#profile-form").hidden = false;
  $("#profile-list").hidden = true;
  $("#new-profile").hidden = true;
  $("#profile-name").value = profile?.name || "";
  $("#folder-path").textContent = folder || "";
  $("#profile-form button[type=submit]").textContent = profile
    ? "Enregistrer"
    : "Créer le profil";
  manage(true);
  $("#profile-name").focus();
}
function closeForm() {
  $("#profile-form").hidden = true;
  $("#profile-list").hidden = false;
  $("#new-profile").hidden = false;
  editing = null;
  folder = null;
}
async function chooseFolder() {
  return tauri?.dialog.open({ directory: true, multiple: false });
}
function setFolder(path) {
  folder = path;
  $("#folder-path").textContent = path;
  if (!$("#profile-name").value.trim()) {
    const parts = path.replace(/[\\/]+$/, "").split(/[\\/]/);
    let name = parts.pop();
    if (/^(mods?|plugins|addons|data)$/i.test(name) && parts.length)
      name = parts.pop();
    $("#profile-name").value = name;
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
            name: profile.name + " — copie",
            folder: null,
            duplicate: true,
          });
        }),
    ],
    [
      "Supprimer le profil",
      () =>
        run(async () => {
          state = await api("delete_profile", { id: profile.id });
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
  const response = await api("install_direct", { id, replace });
  state = response.state;
  if (response.result.conflicts.length) {
    conflictProfile = id;
    $("#conflict").hidden = false;
    $("#browse").hidden = true;
    $("#drop-title").textContent = "Des fichiers existent déjà";
    $("#drop-subtitle").textContent =
      response.result.conflicts.length +
      " fichier(s) différent(s). Les originaux seront sauvegardés.";
    $("#conflict-text").textContent = response.result.conflicts
      .slice(0, 3)
      .join(", ");
    status("Votre décision est nécessaire");
    return;
  }
  conflictProfile = null;
  $("#conflict").hidden = true;
  document.body.classList.add("success");
  $("#drop-title").textContent =
    response.result.installed + " fichier(s) installé(s)";
  $("#drop-subtitle").textContent = response.result.duplicates
    ? response.result.duplicates + " doublon(s) ignoré(s)."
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
    form(active());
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
  });
}
$("#profile-toggle").onclick = () => {
  if (!conflictProfile) manage(true);
};
$("#install-toggle").onclick = () => {
  closeForm();
  manage(false);
};
$("#new-profile").onclick = () => form();
$("#cancel-form").onclick = () => closeForm();
$("#choose-folder").onclick = () =>
  run(async () => {
    const path = await chooseFolder();
    if (path) setFolder(path);
  });
$("#profile-form").onsubmit = (e) => {
  e.preventDefault();
  run(saveProfile);
};
$("#browse").onclick = () => {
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
    } catch {
      /* Opaque material remains available. */
    }
  }
  await run(async () => {
    state = await api("snapshot");
    if (!state.profiles.length) form();
    else if (!state.selected)
      state = await api("select_profile", {
        id: state.active || state.profiles[0].id,
      });
    if (state.pending) {
      manage(false);
      status("Récupération nécessaire", true);
    }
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
            setFolder(paths[0]);
            await saveProfile();
          });
        else install(paths);
      }
    });
}
init();
