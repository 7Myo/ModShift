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
      window.__TAURI__ = {
        core: {
          invoke: async (command, args = {}) => {
            if (command === "native_material") return false;
            if (command === "open_profile_folder") return null;
            if (command === "open_official") {
              window.openedOfficial = args.link;
              return null;
            }
            const r = args.request;
            if (r.action === "folder_base") {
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
              });
              state.selected = "new";
            }
            if (r.action === "install_direct") {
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
  await expect(page.locator("#app")).not.toHaveClass(/manage/);
  await expect(page.locator("#active-name")).toHaveText("GTA V");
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
  await page.locator("#browse").click();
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
    "état précédent sauvegardé",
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
  await page.locator("#browse").click();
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
  await page.locator("#browse").click();
  await page.locator("#official-guides summary").click();
  await page.locator('[data-official="epic_help"]').click();
  await expect
    .poll(() => page.evaluate(() => window.openedOfficial))
    .toBe("epic_help");
});
