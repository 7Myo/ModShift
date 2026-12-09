const { test, expect } = require("@playwright/test");
async function boot(page, empty = false, mode = null) {
  await page.addInitScript(
    ({ empty, mode }) => {
      const state = {
        profiles: empty
          ? []
          : [
              { id: "one", name: "FiveM", folder: "C:\\Games\\FiveM\\mods" },
              { id: "two", name: "GTA V", folder: "C:\\Games\\GTA V\\mods" },
            ],
        selected: "one",
        can_undo: false,
        pending: mode === "pending",
      };
      if (mode?.startsWith("base")) {
        state.profiles = [
          {
            id: "base",
            name: "FiveM · Vanilla",
            kind: "base",
            base_id: "base",
            folder: "C:\\Games\\FiveM.app",
          },
        ];
        state.selected = "base";
      }
      if (mode === "inventory") {
        state.profiles = [
          {
            id: "base",
            name: "FiveM · Vanilla",
            kind: "base",
            base_id: "base",
            folder: "C:\\Games\\FiveM.app",
          },
          {
            id: "mods",
            name: "Tracers & Armes",
            kind: "destination",
            base_id: "base",
            folder: "C:\\Games\\FiveM.app",
          },
        ];
        state.selected = "mods";
        state.profile_sizes = { mods: 6 };
        state.referenceReady = true;
      }
      window.testInstallRequests = [];
      window.__TAURI__ = {
        core: {
          invoke: async (command, args = {}) => {
            if (command === "check_updates")
              return mode === "update"
                ? { version: "1.0.2", code_changed: true }
                : mode === "code-update"
                  ? { version: null, code_changed: true }
                  : { version: null, code_changed: false };
            if (command === "install_update") {
              window.updateInvoked = true;
              return null;
            }
            if (command === "native_material") return false;
            if (command === "open_profile_folder") return null;
            if (command === "open_official") {
              window.openedOfficial = args.link;
              return null;
            }
            const r = args.request;
            if (r.action === "folder_base") {
              if (mode === "inventory") return { base: "base", state };
              if (mode === "detected") {
                state.profiles = [
                  {
                    id: "base",
                    name: "FiveM · Vanilla",
                    kind: "base",
                    base_id: "base",
                    folder: "C:\\Games\\FiveM.app",
                  },
                ];
                return { base: "base", state };
              }
              return { base: null, state };
            }
            if (r.action === "profile_details") {
              const p = state.profiles.find((p) => p.id === r.id);
              if (mode === "inventory" && r.id === "mods")
                return {
                  profile: r.id,
                  scope: "Différences enregistrées par rapport à Vanilla",
                  base: "base",
                  can_update: true,
                  can_restore: true,
                  files: [
                    {
                      name: "tracers.rpf",
                      relative: "mods/tracers.rpf",
                      effect: "Effets de projectiles probables",
                      kind: "Textures FiveM",
                      confidence: "Probable, non confirmé en jeu",
                      evidence:
                        "Chemins cibles du manifeste assembly.xml validé",
                      resources: ["x64v.rpf > models/tracerfx.ytd"],
                    },
                    {
                      name: "w_pistol.ydr",
                      relative: "mods/weapons/w_pistol.ydr",
                      effect: "Modèles d’armes — remplacement probable",
                      kind: "Ressource GTA",
                      confidence: "Indice de chemin",
                      evidence: "Chemin fourni",
                      resources: [],
                    },
                    {
                      name: "weapons.awc",
                      relative: "mods/audio/weapons.awc",
                      effect: "Audio d’armes probable",
                      kind: "Audio",
                      confidence: "Probable",
                      evidence: "Chemin fourni",
                      resources: [],
                    },
                    {
                      name: "visual.fx",
                      relative: "reshade-shaders/visual.fx",
                      effect: "Shader visuel",
                      kind: "Effet visuel",
                      confidence: "Format identifié",
                      evidence: "Format local",
                      resources: [],
                    },
                    {
                      name: "bloodfx.dat",
                      relative: "citizen/common/data/effects/bloodfx.dat",
                      effect: "Effets de sang probables",
                      kind: "À identifier",
                      confidence: "Probable",
                      evidence: "Chemin fourni",
                      resources: [],
                    },
                    {
                      name: "unknown.rpf",
                      relative: "mods/unknown.rpf",
                      effect: "Effet non identifié",
                      kind: "Archive RPF",
                      confidence: "Non identifié",
                      evidence: "Contenu non identifié",
                      resources: [],
                    },
                  ].map((f) => ({
                    ...f,
                    absolute:
                      "C:\\Games\\FiveM.app\\" +
                      f.relative.replaceAll("/", "\\"),
                    status: "added",
                    available: true,
                    bytes: 1024,
                  })),
                };
              return {
                profile: r.id,
                scope:
                  p.kind === "base"
                    ? "Vanilla non vérifiée · originaux nécessaires"
                    : "Historique des imports · comparaison Vanilla indisponible",
                base: p.base_id || null,
                can_update: p.kind !== "base",
                can_restore: p.kind === "saved",
                files: [],
              };
            }
            if (r.action === "base_view")
              return {
                base: "base",
                ready: state.referenceReady || mode === "base-ready",
                detected: 1,
                modified: 0,
                partial: !state.referenceReady && mode !== "base-ready",
                game: "five_m",
              };
            if (r.action === "set_base_reference") state.referenceReady = true;
            if (r.action === "preview_configuration")
              return {
                token: "restore-token",
                changes: ["mods/pack.rpf", "citizen/common/data/effects.dat"],
                partial: false,
              };
            if (r.action === "commit_configuration") state.selected = "base";
            if (
              r.action === "capture_current" ||
              r.action === "capture_installation"
            ) {
              state.profiles.push({
                id: "saved",
                name: r.name,
                kind: "saved",
                base_id: "base",
                folder: state.profiles[0].folder,
              });
              state.selected = "saved";
              return { id: "saved", state };
            }
            if (r.action === "recover") state.pending = false;
            if (r.action === "edit_profile" && mode === "profile-error")
              throw new Error("Ce nom existe déjà.");
            if (r.action === "preview_import" && mode === "error")
              throw new Error("Archive illisible. Déposez un ZIP valide.");
            if (r.action === "select_profile") state.selected = r.id;
            if (r.action === "edit_profile") {
              state.profiles.push({
                id: "new",
                name: r.name,
                folder: r.folder,
                ...(mode === "inventory"
                  ? { kind: "destination", base_id: "base" }
                  : {}),
              });
              if (mode === "inventory") state.profile_sizes.new = 0;
              state.selected = "new";
            }
            if (r.action === "install_direct") {
              window.testInstallRequests.push(r);
              if (mode === "inventory") state.profile_sizes[r.id] = 2;
              if (mode === "conflict" && !r.replace)
                return {
                  state,
                  result: {
                    conflicts: ["textures/a.ytd"],
                    installed: 0,
                    duplicates: 0,
                  },
                };
              state.can_undo = true;
              return {
                result: { installed: 2, duplicates: 0, conflicts: [] },
                state,
              };
            }
            if (r.action === "undo_direct") state.can_undo = false;
            return state;
          },
        },
        dialog: {
          open: async ({ directory }) =>
            directory ? "C:\\Games\\Skyrim\\mods" : ["C:\\Downloads\\pack.zip"],
        },
        webview: {
          getCurrentWebview: () => ({
            onDragDropEvent: async (callback) => {
              window.testDrop = callback;
            },
          }),
        },
      };
    },
    { empty, mode },
  );
  await page.goto("http://127.0.0.1:3000");
}
test("panels share space during a reversible transition; profile selects immediately", async ({
  page,
}) => {
  await boot(page);
  await expect(page.locator("#active-name")).toHaveText("FiveM");
  const before = await page.locator("#profiles-panel").boundingBox();
  await page.locator("#profile-toggle").click();
  await page.waitForTimeout(170);
  const { middle, bottom } = await page.evaluate(() => ({
    middle: document
      .querySelector("#profiles-panel")
      .getBoundingClientRect()
      .toJSON(),
    bottom: document
      .querySelector("#install-panel")
      .getBoundingClientRect()
      .toJSON(),
  }));
  expect(middle.height).toBeGreaterThan(before.height + 10);
  expect(Math.abs(bottom.y - middle.y - middle.height - 12)).toBeLessThan(2);
  await page.getByRole("button", { name: "GTA V", exact: true }).click();
  await expect(page.locator("#app")).toHaveClass(/manage/);
  await expect(page.locator("#profile-inventory")).toBeVisible();
  await expect(page.locator("#active-name")).toHaveText("GTA V");
  await page.locator("#install-toggle").click();
  await expect(page.locator("#app")).not.toHaveClass(/manage/);
});
test("first launch creates a profile with a native-folder suggested name", async ({
  page,
}) => {
  await boot(page, true);
  await page
    .getByRole("button", { name: "Choisir un dossier", exact: true })
    .click();
  await expect(page.locator("#profile-name")).toHaveValue("Skyrim");
  await page.locator("#profile-name").fill("Skyrim");
  await page
    .getByRole("button", { name: "Créer le profil", exact: true })
    .click();
  await expect(page.locator("#active-name")).toHaveText("Skyrim");
  await expect(page.locator("#app")).not.toHaveClass(/manage/);
});
test("native drop installs and exposes undo", async ({ page }) => {
  await boot(page);
  await page.evaluate(() =>
    window.testDrop({
      payload: { type: "drop", paths: ["C:\\Downloads\\pack.zip"] },
    }),
  );
  await expect(page.locator("#drop-title")).toHaveText("2 fichiers installés");
  await page.locator("#undo").click();
  await expect(page.locator("#status")).toContainText("restaurés");
});
for (const colorScheme of ["light", "dark"])
  test(`capture ${colorScheme} installation and profiles`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await boot(page);
    await expect(page.locator("#active-name")).toHaveText("FiveM");
    await page.screenshot({ path: `artifacts/${colorScheme}-install.png` });
    await page.locator("#profile-toggle").click();
    await page.waitForTimeout(400);
    await page.screenshot({ path: `artifacts/${colorScheme}-profiles.png` });
    await page.setViewportSize({ width: 390, height: 306 });
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    ).toBeTruthy();
  });

test("conflict waits for an explicit decision", async ({ page }) => {
  await boot(page, false, "conflict");
  await page.locator("#browse").click();
  await expect(page.locator("#conflict")).toBeVisible();
  await expect(page.locator("#drop-title")).toHaveText(
    "Des fichiers existent déjà",
  );
  await page.screenshot({ path: "artifacts/conflict.png" });
  await page.locator("#replace").click();
  await expect(page.locator("#drop-title")).toHaveText("2 fichiers installés");
});
test("unresolved errors retain accessible details", async ({ page }) => {
  await boot(page, false, "error");
  await page.locator("#browse").click();
  await expect(page.locator("#drop-subtitle")).toContainText(
    "Archive illisible",
  );
  await page.locator("#error-details summary").click();
  await expect(page.locator("#error-text")).toContainText("ZIP valide");
  await page.screenshot({ path: "artifacts/error.png" });
  await page.waitForTimeout(4600);
  await expect(page.locator("#error-text")).toBeVisible();
});

test("empty state leads directly back to profile creation", async ({
  page,
}) => {
  await boot(page, true);
  await page.locator("#cancel-form").click();
  await expect(page.locator("#drop-title")).toHaveText(
    "Choisissez votre dossier",
  );
  await page.locator("#browse").click();
  await expect(page.locator("#profile-form")).toBeVisible();
  await page.waitForTimeout(400);
  await page.screenshot({ path: "artifacts/create-profile.png" });
});
test("profile validation preserves the form and entered name", async ({
  page,
}) => {
  await boot(page, true, "profile-error");
  await page.locator("#choose-folder").click();
  await page.locator("#profile-name").fill("Skyrim");
  await page.locator("#profile-form button[type=submit]").click();
  await expect(page.locator("#form-error")).toHaveText("Ce nom existe déjà.");
  await expect(page.locator("#profile-name")).toHaveValue("Skyrim");
  await expect(page.locator("#app")).toHaveClass(/manage/);
});
test("recovery is explicit and blocks writes until restored", async ({
  page,
}) => {
  await boot(page, false, "pending");
  await expect(page.locator("#drop-title")).toHaveText(
    "Installation interrompue",
  );
  await expect(page.locator("#browse")).toBeHidden();
  await page.locator("#recover").click();
  await expect(page.locator("#recover")).toBeHidden();
  await expect(page.locator("#browse")).toBeVisible();
});
test("profile names are rendered as text and reduced motion remains usable", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await boot(page, true);
  await page.locator("#choose-folder").click();
  await page.locator("#profile-name").fill("<img src=x onerror=alert(1)>");
  await page.locator("#profile-form button[type=submit]").click();
  await expect(page.locator("#active-name")).toHaveText(
    "<img src=x onerror=alert(1)>",
  );
  expect(await page.locator("#active-name img").count()).toBe(0);
  await page.locator("#profile-toggle").click();
  await expect(page.locator("#app")).toHaveClass(/manage/);
});

test("official GitHub mark opens only the fixed owner profile", async ({
  page,
}) => {
  await boot(page);
  const button = page.getByRole("button", {
    name: "GitHub de 7Myo, ouvrir dans le navigateur",
  });
  await expect(button.locator("img")).toHaveAttribute(
    "src",
    "assets/github-mark.svg",
  );
  expect(
    await button
      .locator("img")
      .evaluate((img) => img.complete && img.naturalWidth > 0),
  ).toBeTruthy();
  await button.click();
  await expect
    .poll(() => page.evaluate(() => window.openedOfficial))
    .toBe("github");
});

test("Vanilla is visible but restoration stays blocked without originals", async ({
  page,
}) => {
  await boot(page, false, "base-unknown");
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "FiveM · Vanilla", exact: true })
    .click();
  await expect(page.locator("#base-status")).toContainText("non vérifiée");
  await expect(page.locator("#preview-state")).toBeHidden();
  await page.waitForTimeout(400);
  await page.screenshot({ path: "artifacts/vanilla-unknown.png" });
  await page.locator("#reference-folder").click();
  await expect(page.locator("#preview-state")).toBeEnabled();
  await page.locator("#preview-state").click();
  await expect(page.locator("#restore-summary")).toContainText("2 fichier");
  await page.locator("#confirm-state").click();
  await expect(page.locator("#status")).toContainText(
    "Configuration appliquée",
  );
});
test("logo B is present and the current detected mods can be saved separately", async ({
  page,
}) => {
  await boot(page, false, "base-unknown");
  await expect(page.locator(".brand img")).toHaveAttribute(
    "src",
    "assets/modshift.svg",
  );
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "FiveM · Vanilla", exact: true })
    .click();
  await page.locator("#capture-current").click();
  await expect(page.locator("#active-name")).toHaveText(
    "Configuration actuelle",
  );
  await expect(page.locator("#status")).toHaveText("Configuration sauvegardée");
});

test("new profile flow offers a separate backup for an existing installation", async ({
  page,
}) => {
  await boot(page, true, "detected");
  await page.locator("#choose-folder").click();
  await expect(page.locator("#current-offer")).toBeVisible();
  await expect(page.locator("#current-summary")).toContainText(
    "non référencée",
  );
  await page.locator("#save-detected").click();
  await expect(page.locator("#status")).toHaveText(
    "Configuration actuelle sauvegardée",
  );
});
test("official recovery help uses fixed native destinations", async ({
  page,
}) => {
  await boot(page, false, "base-unknown");
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "FiveM · Vanilla", exact: true })
    .click();
  await page.locator("#official-guides summary").click();
  await page.locator('[data-official="epic_help"]').click();
  await expect
    .poll(() => page.evaluate(() => window.openedOfficial))
    .toBe("epic_help");
});

test("profile inventory shows paths and evidence, and can be filtered", async ({
  page,
}) => {
  await boot(page, false, "inventory");
  await page.locator("#profile-toggle").click();
  await page.locator('.profile-select[aria-label="Tracers & Armes"]').click();
  await expect(page.locator("#inventory-count")).toHaveText("6 fichiers");
  await page.waitForTimeout(400);
  await page.screenshot({ path: "artifacts/profile-inventory.png" });
  await page.locator("#file-filter").fill("tracer");
  await expect(page.locator(".mod-entry")).toHaveCount(1);
  await page.locator(".mod-entry summary").click();
  await expect(page.locator(".mod-entry dl")).toContainText("assembly.xml");
  await expect(page.locator(".mod-entry dl")).toContainText("mods/tracers.rpf");
  await expect(page.locator(".mod-entry dl")).toBeVisible();
  await page.locator(".mod-entry dl").scrollIntoViewIfNeeded();
  await page.waitForTimeout(150);
  await page.screenshot({ path: "artifacts/profile-file-details.png" });
  await page.emulateMedia({ colorScheme: "dark" });
  await page.screenshot({ path: "artifacts/profile-file-details-dark.png" });
  await page.setViewportSize({ width: 390, height: 350 });
  await page.locator(".mod-entry summary").scrollIntoViewIfNeeded();
  await expect(page.locator(".mod-entry summary")).toBeInViewport();
  await page.screenshot({ path: "artifacts/profile-compact.png" });
});
test("updating a profile is an explicit action", async ({ page }) => {
  await boot(page, false, "inventory");
  await page.locator("#profile-toggle").click();
  await page.locator('.profile-select[aria-label="Tracers & Armes"]').click();
  await page.locator("#update-profile").click();
  await page.locator("#browse").click();
  await expect
    .poll(() => page.evaluate(() => window.testInstallRequests.length))
    .toBe(1);
  const request = await page.evaluate(() => window.testInstallRequests[0]);
  expect(request.id).toBe("mods");
  expect(request.updating).toBe(true);
});
test("a drop outside update mode creates a new Vanilla-based profile", async ({
  page,
}) => {
  await boot(page, false, "inventory");
  await page.evaluate(() =>
    window.testDrop({
      payload: { type: "drop", paths: ["C:\\Downloads\\pack.zip"] },
    }),
  );
  await expect(page.locator("#profile-form")).toBeVisible();
  expect(await page.evaluate(() => window.testInstallRequests.length)).toBe(0);
  await page.locator("#profile-name").fill("Pack B");
  await page.locator("#profile-form button[type=submit]").click();
  await expect
    .poll(() => page.evaluate(() => window.testInstallRequests.length))
    .toBe(1);
  const request = await page.evaluate(() => window.testInstallRequests[0]);
  expect(request.id).toBe("new");
  expect(request.updating).toBe(false);
});

test("idle interface has no redundant status footer", async ({ page }) => {
  await boot(page);
  await expect(page.locator("footer")).toBeHidden();
  await expect(page.locator("#status")).toBeEmpty();
  await page.screenshot({ path: "artifacts/idle-clean.png" });
});

test("release update is visible at top left and installs only on click", async ({
  page,
}) => {
  await boot(page, false, "update");
  const button = page.locator("#app-update");
  await expect(button).toBeVisible();
  await expect(button).toHaveText("Mettre à jour");
  await expect(button).toBeEnabled();
  expect(await page.evaluate(() => window.updateInvoked)).toBeUndefined();
  await page.screenshot({ path: "artifacts/update-available.png" });
  await button.click();
  await expect.poll(() => page.evaluate(() => window.updateInvoked)).toBe(true);
});
test("unpublished code opens repository without installing", async ({
  page,
}) => {
  await boot(page, false, "code-update");
  await expect(page.locator("#app-update")).toHaveText("Code disponible");
  await page.locator("#app-update").click();
  await expect
    .poll(() => page.evaluate(() => window.openedOfficial))
    .toBe("repository");
  expect(await page.evaluate(() => window.updateInvoked)).toBeUndefined();
  await page.screenshot({ path: "artifacts/update-code.png" });
});
