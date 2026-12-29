const { test, expect } = require("@playwright/test");
async function boot(page, mode = "normal") {
  await page.addInitScript(
    ({ mode }) => {
      const state = {
        profiles: [
          {
            id: "base",
            name: "GTA V Legacy · Vanilla",
            kind: "base",
            folder: "C:\\FiveM.app",
          },
          {
            id: "pack",
            name: "Pack Réaliste",
            kind: "package",
            folder: "C:\\FiveM.app",
            entries: [],
          },
        ],
        selected: "pack",
        applied_profile: null,
        can_undo: false,
        pending: mode === "pending",
        installations:
          mode === "no-game"
            ? []
            : [{ id: "game", game: "five_m", root: "C:\\FiveM.app" }],
        profile_sizes: { pack: 2 },
      };
      if (mode === "cache-multi") state.installations = [
        { id: "one", game: "five_m", root: "C:\\First\\FiveM.app" },
        { id: "two", game: "five_m", root: "D:\\Second\\FiveM.app" },
      ];
      if (mode === "switch") {
        state.profiles.push({id:"night", kind:"package", name:"Nuit", folder:"C:\\FiveM.app"});
        state.applied_profile = "night";
        state.profile_sizes.night = 3;
      }
      if (mode === "empty") state.profiles = [state.profiles[0]];
      if (mode === "xss")
        state.profiles[1].name = '<img src=x onerror="window.injected=true">';
      const file = (name) => ({
        name,
        relative: "mods/" + name,
        absolute: "C:\\FiveM.app\\mods\\" + name,
        effect: "Effets de projectiles probables",
        kind: "Textures FiveM",
        confidence: "Probable, non confirmé en jeu",
        evidence: "Chemins du manifeste assembly.xml validé",
        resources: ["x64v.rpf > models/tracerfx.ytd"],
        available: true,
      });
      window.requests = [];
      window.nativeOptions = [];
      window.updateInvoked = false;
      window.__TAURI__ = {
        core: {
          invoke: async (command, args = {}) => {
            if (command === "native_material") return false;
            if (command === "pick_sources") {
              window.nativeOptions.push({ mixed: true });
              return mode === "mixed" ? ["C:\\Packs\\citizen", "D:\\Packs\\weapons.rpf"] : ["C:\\Downloads\\tracers.rpf", "D:\\Packs\\weapons.rpf"];
            }
            if (command === "check_updates")
              return {
                version: mode === "update" ? "1.1.1" : null,
                code_changed: mode === "code",
              };
            if (command === "install_update") {
              window.updateInvoked = true;
              return null;
            }
            if (command === "open_official") {
              window.openedOfficial = args.link;
              return null;
            }
            const r = args.request;
            window.requests.push(r);
            if (r.action === "preview_caches") return { token: "cache-token", root: "C:\\FiveM.app", files: mode === "cache-empty" ? 0 : 3, bytes: 1048576 };
            if (r.action === "clear_caches") {
              if (mode === "cache-error") throw new Error("Nettoyage interrompu : fichier verrouillé. Actualisez l’aperçu.");
              return { files: 3, bytes: 1048576 };
            }
            if (r.action === "locate_cache_installation") {
              state.installations.push({ id: "located", game: "five_m", root: r.folder });
              return { id: "located", state };
            }
            if (r.action === "recognize_import" && mode === "reshade-error")
              return {
                ready: false,
                files: [
                  {
                    name: "Layer.png",
                    reason:
                      "Configuration ReShade existante ambiguë. Aucun fichier ne sera remplacé.",
                  },
                ],
              };
            if (r.action === "recognize_import" && ["citizen-drop", "citizen-swap"].includes(mode))
              return { ready: true, files: [{ relative: "citizen/common/data/visualsettings.dat" }] };
            if (r.action === "recognize_import" && mode === "shader-drop")
              return { ready: true, files: [{ relative: "plugins/ReShadePreset.ini" }] };
            if (r.action === "preview_import" && mode === "ambiguous-png")
              return { candidates: [{ name: "player.png", rule: { kind: "Image PNG" } }] };
            if (r.action === "preview_import" && mode === "shader-drop")
              return { candidates: [{ name: "ReShadePreset.ini", rule: { kind: "Pack ReShade" } }],
                excluded: 1088, warnings: ["Aucun remplacement graphique Citizen. Le pack Citizen en place restera actif.", "QuantV.fx ignoré (module externe)."] };
            if (r.action === "recognize_import" && ["auto", "add-only", "audio-drop", "ambiguous-png", "switch"].includes(mode))
              return { ready: true, files: [] };
            if (r.action === "folder_base") {
              state.installations.push({
                id: "game2",
                game: "legacy",
                root: "C:\\Games\\GTA V",
              });
              state.profiles.push({
                id: "base2",
                kind: "base",
                folder: "C:\\Games\\GTA V",
                name: "GTA V · Vanilla",
              });
              return { base: "base2", state };
            }
            if (r.action === "profile_details")
              return {
                files: [file("tracers.rpf"), file("weapons.rpf")],
                can_restore: true,
                scope: "Fichiers enregistrés",
              };
            if (r.action === "preview_import")
              return {
                candidates: r.sources.map((s, i) => ({
                  name: s.split(/[\\/]/).pop(),
                  bytes: 100,
                  rule: {
                    game: mode === "locate" ? null : "five_m",
                    kind: mode === "locate" ? "Archive RPF" : "Textures FiveM",
                  },
                })),
              };
            if (r.action === "package_sources")
              return ["C:\\saved\\tracers.rpf", "C:\\saved\\weapons.rpf"];
            if (r.action === "save_package") {
              if (mode === "save-error")
                throw new Error("Destination non déterminable pour weapon.ytd");
              const id = r.id || "new";
              state.profiles = state.profiles.filter((p) => p.id !== id);
              state.profiles.push({
                id,
                name: r.name,
                kind: "package",
                folder: "C:\\FiveM.app",
              });
              state.selected = id;
              state.profile_sizes[id] = 2;
              return { id, state };
            }
            if (r.action === "preview_package" && mode === "switch")
              return { token: "switch", changes: [
                {path:"citizen/common/data/visualsettings.dat", action:"replace", managed:true},
                {path:"mods/old.rpf", action:"remove", managed:true},
              ] };
            if (r.action === "preview_package" && mode === "audio-drop")
              return { token: "audio", changes: [
                { game: "GTA V Legacy", root: "D:\\Games\\GTAV", path: "x64/audio/sfx/WEAPONS_PLAYER.rpf", action: "replace" },
                { game: "FiveM", root: "C:\\FiveM.app", path: "mods/tracers.rpf", action: "add" },
              ] };
            if (r.action === "preview_package" && mode === "citizen-swap")
              return {
                token: "citizen-token", citizen_backup: "Citizen · Sauvegarde 1", citizen_only: true,
                changes: [
                  {path: "citizen/common/data/timecycle/old.xml", action: "remove"},
                  {path: "citizen/common/data/visualsettings.dat", action: "replace"},
                ],
              };
            if (r.action === "preview_package")
              return {
                token: "bound-preview",
                changes: [
                  { path: "mods/tracers.rpf", action: "add" },
                  { path: "mods/weapons.rpf", action: ["add-only", "citizen-drop", "ambiguous-png"].includes(mode) ? "add" : "replace" },
                ],
              };
            if (r.action === "apply_package") {
              if (mode === "citizen-swap") {
                state.profiles.push({id:"old", name:"Citizen · Sauvegarde 1", kind:"package", folder:"C:\\FiveM.app"});
                state.profile_sizes.old = 2;
              }
              state.applied_profile = state.selected;
              state.can_undo = true;
            }
            if (r.action === "select_profile") state.selected = r.id;
            if (r.action === "delete_profile")
              state.profiles = state.profiles.filter((p) => p.id !== r.id);
            if (r.action === "undo_direct") {
              state.applied_profile = null;
              state.can_undo = false;
            }
            if (r.action === "recover") state.pending = false;
            if (r.action === "capture_installation") {
              state.profiles.push({
                id: "backup",
                name: r.name,
                kind: "saved",
                folder: "C:\\FiveM.app",
              });
              return { id: "backup", state };
            }
            return state;
          },
        },
        dialog: {
          open: async (options) => {
            window.nativeOptions.push(options);
            return options.directory
              ? "C:\\FiveM.app"
              : ["C:\\Downloads\\tracers.rpf", "D:\\Packs\\weapons.rpf"];
          },
        },
        webview: {
          getCurrentWebview: () => ({
            onDragDropEvent: async (cb) => {
              window.testDrop = cb;
            },
          }),
        },
      };
    },
    { mode },
  );
  await page.goto("http://127.0.0.1:3000");
  await page.waitForFunction(() => window.testDrop);
}
async function newFiles(page) {
  await page.locator("#browse").click();
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
}
async function create(page) {
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await page.locator("#profile-name").fill("Mon pack");
  await page.locator("#save-profile").click();
  await expect(page.locator("#panel-title")).toHaveText("Mon pack");
}
for (const scheme of ["light", "dark"])
  test(`captures ${scheme} and file-first creation`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await boot(page, "empty");
    await page.screenshot({ path: `artifacts/${scheme}-install.png` });
    await newFiles(page);
    await page.waitForTimeout(380);
    await page.screenshot({ path: `artifacts/${scheme}-files.png` });
    expect(await page.evaluate(() => window.nativeOptions[0])).toEqual({
      mixed: true,
    });
    await expect(page.locator("#profile-name")).toBeHidden();
    await page.locator("#continue-files").click();
    await page.locator("#continue-target").click();
    await page.locator("#profile-name").fill("Pack Réaliste");
    await page.screenshot({ path: `artifacts/${scheme}-name.png` });
    await page.locator("#save-profile").click();
    await expect(page.locator("#apply-profile")).toBeVisible();
    await page.screenshot({ path: `artifacts/${scheme}-details.png` });
    expect(
      await page.evaluate(() =>
        window.requests.some((r) => r.action === "apply_package"),
      ),
    ).toBe(false);
  });
test("base profiles are hidden and real profiles have three clear actions", async ({
  page,
}) => {
  await boot(page);
  await page.locator("#profile-toggle").click();
  await expect(
    page.getByRole("button", { name: "GTA V Legacy · Vanilla", exact: true }),
  ).toHaveCount(0);
  await page
    .getByRole("button", { name: "Détails de Pack Réaliste", exact: true })
    .click();
  for (const name of ["Appliquer", "Modifier", "Supprimer"])
    await expect(page.getByRole("button", { name, exact: true })).toBeVisible();
});
test("application requires explicit preview and confirmation and offers undo", async ({
  page,
}) => {
  await boot(page);
  await create(page);
  await page.locator("#apply-profile").click();
  await expect(page.locator("#restore-summary")).toContainText("2 fichiers");
  expect(
    await page.evaluate(() =>
      window.requests.some((r) => r.action === "apply_package"),
    ),
  ).toBe(false);
  await page.screenshot({ path: "artifacts/apply-preview.png" });
  await page.locator("#confirm-apply").click();
  await expect(page.locator("#undo")).toBeVisible();
  await page.locator("#undo").click();
  await expect(page.locator("#status")).toHaveText("État précédent restauré");
});
test("back preserves selected files and name, extra drops add sources", async ({
  page,
}) => {
  await boot(page);
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await page.locator("#profile-name").fill("Mon nom");
  await page.locator("#back-files").click();
  await page.locator("#back-sources").click();
  await page.evaluate(() =>
    window.testDrop({ payload: { type: "drop", paths: ["E:\\extra.rpf"] } }),
  );
  await expect(page.locator("#source-count")).toHaveText("3 fichiers");
  while (
    !(await page
      .getByRole("button", { name: "Retirer extra.rpf", exact: true })
      .isVisible())
  )
    await page
      .getByRole("button", { name: "Page suivante", exact: true })
      .filter({ visible: true })
      .click();
  await page
    .getByRole("button", { name: "Retirer extra.rpf", exact: true })
    .click();
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await expect(page.locator("#profile-name")).toHaveValue("Mon nom");
});
test("editing changes stored files without applying", async ({ page }) => {
  await boot(page);
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "Détails de Pack Réaliste", exact: true })
    .click();
  await page.locator("#edit-profile").click();
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await expect(page.locator("#save-profile")).toHaveText("Enregistrer");
  await page.locator("#profile-name").fill("Pack modifié");
  await page.locator("#save-profile").click();
  expect(
    await page.evaluate(() =>
      window.requests.some((r) => r.action === "apply_package"),
    ),
  ).toBe(false);
});
test("deletion explains preservation and requires confirmation", async ({
  page,
}) => {
  await boot(page);
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "Détails de Pack Réaliste", exact: true })
    .click();
  await page.locator("#delete-profile").click();
  await expect(page.locator("#delete-confirm")).toContainText("conservés");
  await page.screenshot({ path: "artifacts/delete-profile.png" });
  await page.locator("#confirm-delete").click();
  await expect(page.locator("#profile-list")).not.toContainText(
    "Pack Réaliste",
  );
});
test("current game backup is optional and available during file collection", async ({
  page,
}) => {
  await boot(page);
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#show-backup").click();
  await page.locator("#backup-current").click();
  await expect(page.locator("#status")).toHaveText(
    "Configuration actuelle sauvegardée",
  );
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
  await page.screenshot({ path: "artifacts/current-backup.png" });
});
test("inventory shows paths without predicted effects", async ({ page }) => {
  await boot(page);
  await page.locator("#profile-toggle").click();
  await page
    .getByRole("button", { name: "Détails de Pack Réaliste", exact: true })
    .click();
  await page.locator(".file-row").first().click();
  while (
    (await page.locator("#inspector-label").textContent()) !== "Destination"
  )
    await page.locator("#inspect-next").click();
  await expect(page.locator("#inspector-value")).toContainText("C:\\FiveM.app");
  await expect(page.locator(".file-row").first()).not.toContainText("probables");
  const labels = [];
  for (let n = 0; n < 6; n++) {
    labels.push(await page.locator("#inspector-label").textContent());
    if ((await page.locator("#inspect-next").getAttribute("data-unavailable")) === "true") break;
    await page.locator("#inspect-next").click();
  }
  expect(labels).not.toContain("Rôle");
  expect(labels).not.toContain("Certitude");
  await page.screenshot({ path: "artifacts/file-evidence.png" });
});
test("unresolved errors persist without empty created profile", async ({
  page,
}) => {
  await boot(page, "save-error");
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await page.locator("#profile-name").fill("Ambigu");
  await page.locator("#save-profile").click();
  await expect(page.locator("#inspector-value")).toContainText(
    "Destination non déterminable",
  );
  await page.screenshot({ path: "artifacts/profile-error.png" });
});
test("two panels morph simultaneously and remain usable at minimum size", async ({
  page,
}) => {
  await boot(page);
  const before = await page.locator("#profiles-panel").boundingBox();
  await page.locator("#profile-toggle").click();
  await page.waitForTimeout(170);
  const { top, bottom } = await page.evaluate(() => ({
    top: document
      .querySelector("#profiles-panel")
      .getBoundingClientRect()
      .toJSON(),
    bottom: document
      .querySelector("#install-panel")
      .getBoundingClientRect()
      .toJSON(),
  }));
  expect(top.height).toBeGreaterThan(before.height + 10);
  expect(Math.abs(bottom.y - top.y - top.height - 12)).toBeLessThan(2);
  await page
    .getByRole("button", { name: "Détails de Pack Réaliste", exact: true })
    .click();
  await page.setViewportSize({ width: 390, height: 350 });
  await expect(page.locator("#apply-profile")).toBeInViewport();
  await page.screenshot({ path: "artifacts/compact-profiles.png" });
});
test("untrusted profile names are text", async ({ page }) => {
  await boot(page, "xss");
  await page.locator("#profile-toggle").click();
  await expect(page.locator("#profile-list")).toContainText("<img");
  expect(await page.evaluate(() => window.injected)).toBeUndefined();
});
test("pending recovery blocks new work", async ({ page }) => {
  await boot(page, "pending");
  await expect(page.locator("#browse")).toBeHidden();
  await page.locator("#recover").click();
  await expect(page.locator("#browse")).toBeVisible();
});
test("release update installs only on click; commits open GitHub", async ({
  page,
}) => {
  await boot(page, "update");
  await expect(page.locator("#app-update")).toBeVisible();
  expect(await page.evaluate(() => window.updateInvoked)).toBe(false);
  await page.locator("#app-update").click();
  await expect.poll(() => page.evaluate(() => window.updateInvoked)).toBe(true);
});
test("unpublished code is never installed", async ({ page }) => {
  await boot(page, "code");
  await page.locator("#app-update").click();
  await expect
    .poll(() => page.evaluate(() => window.openedOfficial))
    .toBe("repository");
  expect(await page.evaluate(() => window.updateInvoked)).toBe(false);
});
test("reduced motion is respected and idle status is absent", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await boot(page);
  await expect(page.locator("footer")).toBeHidden();
  await page.locator("#profile-toggle").click();
  expect(
    await page
      .locator("#profiles-panel")
      .evaluate((e) => getComputedStyle(e).transitionDuration),
  ).toBe("0s");
});

async function assertNoScroll(page) {
  const problems = await page.evaluate(() =>
    Array.from(
      document.querySelectorAll(
        ".profile-content,#profile-tools,#file-step,#target-step,#profile-form,#file-inspector,#restore-preview,#cache-panel,#cache-target-panel,.page-items",
      ),
    )
      .filter(
        (e) =>
          e.getBoundingClientRect().height > 0 &&
          getComputedStyle(e).visibility !== "hidden" &&
          e.scrollHeight > e.clientHeight + 2,
      )
      .map((e) => ({
        id: e.id || e.className,
        height: e.clientHeight,
        content: e.scrollHeight,
      })),
  );
  expect(problems).toEqual([]);
}
test("all creation steps and details fit without scroll at supported sizes", async ({
  page,
}) => {
  await boot(page);
  for (const [width, height] of [
    [540, 460],
    [390, 350],
    [800, 600],
  ]) {
    await page.setViewportSize({ width, height });
    await newFiles(page);
    await page.waitForTimeout(400);
    await assertNoScroll(page);
    await expect(page.locator("#continue-files")).toBeInViewport();
    await page.screenshot({ path: `artifacts/no-scroll-files-${width}.png` });
    await page.locator("#continue-files").click();
    await assertNoScroll(page);
    await expect(page.locator("#continue-target")).toBeInViewport();
    await page.locator("#continue-target").click();
    await page.locator("#profile-name").fill("Profil " + width);
    await assertNoScroll(page);
    await page.locator("#save-profile").click();
    await assertNoScroll(page);
    await page.locator(".file-row").first().click();
    await assertNoScroll(page);
    await page.locator("#install-toggle").click();
  }
});
test("long file collections use pages instead of hidden content", async ({
  page,
}) => {
  await boot(page);
  await page.setViewportSize({ width: 390, height: 350 });
  await page.evaluate(() =>
    window.testDrop({
      payload: {
        type: "drop",
        paths: Array.from({ length: 18 }, (_, i) => `C:\\packs\\file${i}.rpf`),
      },
    }),
  );
  await expect(page.locator("#source-count")).toHaveText("18 fichiers");
  await page.waitForTimeout(400);
  await assertNoScroll(page);
  while (
    await page
      .getByRole("button", { name: "Page suivante", exact: true })
      .filter({ visible: true })
      .isEnabled()
  )
    await page
      .getByRole("button", { name: "Page suivante", exact: true })
      .filter({ visible: true })
      .click();
  await expect(
    page.getByRole("button", { name: "Retirer file17.rpf", exact: true }),
  ).toBeVisible();
  await assertNoScroll(page);
});

test("appearance tiles show only skeletons and preferences persist", async ({
  page,
}) => {
  await boot(page);
  await page.locator("body > header #settings").click();
  await page.locator("#appearance-choice").click();
  await expect(page.locator(".palette-tile")).toHaveCount(6);
  expect(
    await page
      .locator(".palette-tile")
      .evaluateAll((tiles) => tiles.every((t) => t.textContent.trim() === "")),
  ).toBe(true);
  await page.screenshot({ path: "artifacts/appearance-palettes-1.png" });
  await page.locator("#palette-next").click();
  await page.getByRole("button", { name: "Violet", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-palette", "violet");
  await page.screenshot({ path: "artifacts/appearance-palettes-2.png" });
  await page.reload();
  await page.waitForFunction(() => window.testDrop);
  await expect(page.locator("html")).toHaveAttribute("data-palette", "violet");
  await page.screenshot({ path: "artifacts/palette-violet.png" });
});
test("all palettes fit small settings and produce previews", async ({
  page,
}) => {
  await boot(page);
  await page.setViewportSize({ width: 390, height: 350 });
  const names = [
    "Système",
    "Ivoire",
    "Blanc",
    "Noir",
    "Ardoise",
    "Bleu",
    "Sauge",
    "Rouge",
    "Violet",
    "Rose",
    "Ambre",
    "Brume",
  ];
  for (let i = 0; i < names.length; i++) {
    await page.locator("body > header #settings").click();
    await page.locator("#appearance-choice").click();
    const group = i < 6 ? 0 : 1;
    if (group === 1 && (await page.locator("#palette-next").isEnabled()))
      await page.locator("#palette-next").click();
    if (group === 0 && (await page.locator("#palette-prev").isEnabled()))
      await page.locator("#palette-prev").click();
    await page.getByRole("button", { name: names[i], exact: true }).click();
    await expect(
      page.getByRole("button", { name: names[i], exact: true }),
    ).toHaveAttribute("aria-pressed", "true");
    const bounds = await page
      .locator("#palette-panel")
      .evaluate((e) => ({ content: e.scrollHeight, height: e.clientHeight }));
    expect(bounds.content).toBeLessThanOrEqual(bounds.height + 2);
    await page.locator("body > header #settings").click();
    await page.waitForTimeout(360);
    await page.screenshot({ path: `artifacts/palette-${i}.png` });
  }
});
test("settings preserve a draft and reduced motion preference", async ({
  page,
}) => {
  await boot(page);
  await newFiles(page);
  await page.locator("body > header #settings").click();
  await page.locator("#motion-choice").click();
  await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
  await page.locator("body > header #settings").click();
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
  await page.reload();
  await page.waitForFunction(() => window.testDrop);
  await expect(page.locator("html")).toHaveAttribute("data-motion", "reduced");
});
test("brand artwork has no background and controls use vector icons", async ({
  page,
}) => {
  await boot(page);
  await expect(page.locator("#settings svg use")).toHaveAttribute(
    "href",
    "assets/settings.svg#settings",
  );
  const svg = await page.request.get(
    "http://127.0.0.1:3000/assets/modshift.svg",
  );
  const xml = await svg.text();
  expect(xml).not.toContain('fill="#e9eaec"');
  await expect(page.locator("#browse svg use")).toHaveAttribute(
    "href",
    "assets/icons.svg#upload",
  );
});
test("small applied and error views stay inside the window", async ({
  page,
}) => {
  await boot(page);
  await create(page);
  await page.locator("#apply-profile").click();
  await page.locator("#confirm-apply").click();
  await page.setViewportSize({ width: 390, height: 350 });
  await page.waitForTimeout(370);
  const rects = await page.locator(".install-content").evaluate((el) => ({
    box: el.getBoundingClientRect().toJSON(),
    children: Array.from(el.children)
      .filter((e) => e.getBoundingClientRect().height > 0)
      .map((e) => ({
        id: e.id,
        y: e.getBoundingClientRect().y,
        bottom: e.getBoundingClientRect().bottom,
      })),
  }));
  for (const item of rects.children) {
    expect(item.y).toBeGreaterThanOrEqual(rects.box.y);
    expect(item.bottom).toBeLessThanOrEqual(rects.box.bottom + 1);
  }
});

test("small creation errors use a dedicated page and preserve draft on return", async ({
  page,
}) => {
  await boot(page, "save-error");
  await page.setViewportSize({ width: 390, height: 350 });
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#continue-target").click();
  await page.locator("#profile-name").fill("Mon profil");
  await page.locator("#save-profile").click();
  await expect(page.locator("#file-inspector")).toBeVisible();
  await assertNoScroll(page);
  await page.screenshot({ path: "artifacts/small-error.png" });
  await page.locator("#tools-back").click();
  await expect(page.locator("#profile-name")).toHaveValue("Mon profil");
  await assertNoScroll(page);
});

test("another game can be located even when FiveM is already detected", async ({
  page,
}) => {
  await boot(page, "locate");
  await newFiles(page);
  await page.locator("#continue-files").click();
  await page.locator("#locate-game").click();
  await expect(page.locator("#target-game")).toHaveValue("game2");
  await page.setViewportSize({ width: 390, height: 350 });
  await assertNoScroll(page);
  await expect(page.locator("#continue-target")).toBeInViewport();
  await page.screenshot({ path: "artifacts/locate-game.png" });
});

test("one picker accepts files and folders together", async ({ page }) => {
  await boot(page, "mixed");
  await page.locator("#browse").click();
  await expect(page.locator("#source-count")).toHaveText("2 fichiers");
  expect(await page.evaluate(() => window.nativeOptions[0])).toEqual({ mixed: true });
  await expect(page.locator("#browse-folder")).toHaveCount(0);
  await expect(page.locator("#add-folders")).toHaveCount(0);
  await expect(page.locator("#source-list")).toContainText("citizen");
});

test("recognized inputs skip the generic game selection", async ({ page }) => {
  await boot(page, "auto");
  await newFiles(page);
  await page.locator("#continue-files").click();
  await expect(page.locator("#profile-form")).toBeVisible();
  await expect(page.locator("#target-step")).toBeHidden();
  await page.screenshot({ path: "artifacts/automatic-routing.png" });
});

test("missing ReShade is explicit without a game question or fake installation", async ({
  page,
}) => {
  await boot(page, "reshade-error");
  await page.setViewportSize({ width: 390, height: 350 });
  await newFiles(page);
  await page.locator("#continue-files").click();
  await expect(page.locator("#file-inspector")).toBeVisible();
  await expect(page.locator("#target-step")).toBeHidden();
  await expect(page.locator("#reshade-help")).toBeVisible();
  await assertNoScroll(page);
  await page.screenshot({ path: "artifacts/reshade-required.png" });
});

test("adding new files applies in one click and keeps undo", async ({ page }) => {
  await boot(page, "add-only");
  await page.locator("#profile-toggle").click();
  await page.getByRole("button", { name: "Pack Réaliste", exact: true }).click();
  await expect(page.locator("#status")).toHaveText("Profil appliqué");
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "apply_package").length)).toBe(1);
});

test("empty profiles center the action and populated profiles keep it beside the list", async ({ page }) => {
  await boot(page, "empty");
  await page.setViewportSize({ width: 1720, height: 1080 });
  await page.locator("#profile-toggle").click();
  await page.waitForTimeout(380);
  const button = await page.locator("#new-profile").boundingBox();
  const panel = await page.locator(".profile-content").boundingBox();
  expect(Math.abs(button.x + button.width / 2 - (panel.x + panel.width / 2))).toBeLessThan(3);
  expect(Math.abs(button.y + button.height / 2 - (panel.y + panel.height / 2))).toBeLessThan(50);
  await page.screenshot({ path: "artifacts/empty-profiles-large.png" });
  await boot(page);
  await page.locator("#profile-toggle").click();
  await page.waitForTimeout(380);
  expect((await page.locator("#new-profile").boundingBox()).y).toBeLessThan((await page.locator("#profile-list").boundingBox()).y);
});

test("palette skeletons fill their cards and adapt the real layout", async ({ page }) => {
  await boot(page);
  await page.setViewportSize({ width: 1720, height: 1080 });
  await page.locator("body > header #settings").click();
  await page.locator("#appearance-choice").click();
  for (const [width, height] of [[900, 350], [800, 600], [1720, 1080]]) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(400);
    const boxes = await page.locator(".palette-skeleton").evaluateAll(nodes => nodes.map(node => {
      const tile = node.parentElement;
      const stage = node.shadowRoot.querySelector(".preview-stage");
      return { width: node.clientWidth, height: node.clientHeight, cardWidth: tile.clientWidth, cardHeight: tile.clientHeight, stageHeight: stage.clientHeight };
    }));
    for (const box of boxes) {
      expect(Math.abs(box.width - box.cardWidth)).toBeLessThan(2);
      expect(Math.abs(box.height - box.cardHeight)).toBeLessThan(2);
      expect(box.stageHeight).toBeGreaterThanOrEqual(350);
    }
    await assertNoScroll(page);
  }
  await page.screenshot({ path: "artifacts/palettes-large.png" });
});

test("palette previews reuse actual application components without visible text", async ({ page }) => {
  await boot(page);
  await page.locator("body > header #settings").click();
  await page.locator("#appearance-choice").click();
  const previews = await page.locator(".palette-skeleton").evaluateAll(nodes => nodes.map(node => {
    const root = node.shadowRoot;
    return {
      stage: !!root.querySelector(".preview-stage"),
      panels: root.querySelectorAll("#app > .glass").length,
      importButton: !!root.querySelector(".import-choices button"),
      icon: !!root.querySelector(".hero-icon svg"),
      text: root.querySelector(".preview-stage").textContent.trim(),
      styles: [...root.querySelectorAll("link")].map(link => link.getAttribute("href")),
    };
  }));
  expect(previews).toHaveLength(6);
  for (const preview of previews) {
    expect(preview.panels).toBe(2);
    expect(preview.importButton).toBe(true);
    expect(preview.icon).toBe(true);
    expect(preview.text).toBe("");
    expect(preview.styles).toContain("style.css");
  }
  await page.locator("body > header #settings").click();
  await expect(page.locator(".palette-skeleton")).toHaveCount(0);
});

async function openCacheSettings(page, mode = "normal") {
  await boot(page, mode);
  await page.locator("body > header #settings").click();
  await page.locator("#cache-choice").click();
}

test("cache clearing explains rebuilding and requires confirmation", async ({ page }) => {
  await boot(page);
  await page.locator("body > header #settings").click();
  await page.waitForTimeout(380);
  await page.screenshot({ path: "artifacts/cache-settings.png" });
  await page.locator("#cache-choice").click();
  await expect(page.locator("#cache-warning")).toContainText("textures tardives");
  await expect(page.locator("#cache-warning")).toContainText("n’est pas garantie");
  expect(await page.evaluate(() => window.requests.some(r => r.action === "clear_caches"))).toBe(false);
  for (const [width, height] of [[800, 600], [390, 350]]) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(380);
    await assertNoScroll(page);
    await expect(page.locator("#cache-confirm")).toBeInViewport();
    await page.screenshot({ path: `artifacts/cache-warning-${width}.png` });
  }
  await page.locator("#cache-confirm").click();
  await expect(page.locator("#status")).toContainText("3 fichiers supprimés");
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "clear_caches").length)).toBe(1);
});

test("cache clearing can be cancelled and empty caches cannot be cleared", async ({ page }) => {
  await openCacheSettings(page);
  await page.locator("#cache-cancel").click();
  expect(await page.evaluate(() => window.requests.some(r => r.action === "clear_caches"))).toBe(false);
  await openCacheSettings(page, "cache-empty");
  await expect(page.locator("#cache-confirm")).toBeDisabled();
  await expect(page.locator("#cache-size")).toContainText("déjà vides");
});

test("cache clearing errors remain visible and allow a fresh preview", async ({ page }) => {
  await openCacheSettings(page, "cache-error");
  await page.locator("#cache-confirm").click();
  await expect(page.locator("#inspector-value")).toContainText("verrouillé");
  await page.waitForTimeout(1100);
  await expect(page.locator("#inspector-value")).toBeVisible();
  await page.locator("#tools-back").click();
  await expect(page.locator("#cache-confirm")).toBeDisabled();
  await page.locator("#cache-refresh").click();
  await expect(page.locator("#cache-confirm")).toBeEnabled();
});

test("cache settings require a destination when several FiveM clients exist", async ({ page }) => {
  await openCacheSettings(page, "cache-multi");
  await page.setViewportSize({ width: 390, height: 350 });
  await page.waitForTimeout(380);
  await assertNoScroll(page);
  await expect(page.locator("#cache-target-panel")).toBeVisible();
  expect(await page.evaluate(() => window.requests.some(r => r.action === "preview_caches"))).toBe(false);
  await page.locator("#cache-target").selectOption("two");
  await page.locator("#cache-preview").click();
  expect(await page.evaluate(() => window.requests.find(r => r.action === "preview_caches").installation)).toBe("two");
});

test("cache settings can locate FiveM without creating a profile", async ({ page }) => {
  await openCacheSettings(page, "no-game");
  await expect(page.locator("#cache-preview")).toBeDisabled();
  await page.locator("#cache-locate").click();
  await expect(page.locator("#cache-panel")).toBeVisible();
  expect(await page.evaluate(() => window.requests.some(r => r.action === "save_package"))).toBe(false);
});

test("action icons stay centered and motion controls follow the preference", async ({ page }) => {
  await boot(page);
  for (const [width, height] of [[390, 350], [800, 600]]) {
    await page.setViewportSize({ width, height });
    for (const id of ["browse", "settings", "profile-toggle"]) {
      const button = page.locator("#" + id);
      await button.hover();
      const offset = await button.evaluate((el) => {
        const box = el.getBoundingClientRect();
        const icon = el.querySelector("svg").getBoundingClientRect();
        return Math.abs(icon.y + icon.height / 2 - box.y - box.height / 2);
      });
      expect(offset).toBeLessThanOrEqual(0.5);
    }
  }
  await page.locator("#settings").click();
  await expect(page.locator(".setting-row > svg")).toHaveCount(3);
  await page.locator("#motion-choice").click();
  await expect(page.locator("#motion-choice")).toHaveAttribute("aria-pressed", "true");
  expect(await page.locator("#motion-state").evaluate(el =>
    getComputedStyle(el, "::after").transitionDuration)).toBe("0s");
});

test("dropping a Citizen pack at home applies additions without a naming wizard", async ({ page }) => {
  await boot(page, "citizen-drop");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["C:\\packs\\citizen"]}}));
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.find(r => r.action === "save_package").name)).toBe("citizen");
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "apply_package").length)).toBe(1);
});

test("drop reports a missing Citizen override before applying ReShade", async ({ page }) => {
  await page.setViewportSize({width:390,height:350});
  await boot(page, "shader-drop");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["C:\\packs\\daily.zip"]}}));
  await expect(page.locator("#restore-summary")).toContainText("ReShade seul");
  await expect(page.locator("#restore-summary")).toContainText("QuantV.fx ignoré");
  await page.waitForTimeout(380);
  await assertNoScroll(page);
  expect(await page.evaluate(() => window.requests.some(r => r.action === "apply_package"))).toBe(false);
  await page.screenshot({path:"artifacts/drop-summary.png"});
  await page.locator("#confirm-apply").click();
  await expect(page.locator("#undo")).toBeVisible();
});

test("dropping a replacement Citizen shows the previous pack in My profiles", async ({page}) => {
  await boot(page, "citizen-swap");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["C:\\mods\\citizen"]}}));
  await expect(page.locator("#restore-summary")).toContainText("Citizen · Sauvegarde 1");
  expect(await page.evaluate(() => window.requests.some(r => r.action === "apply_package"))).toBe(false);
  await page.locator("#confirm-apply").click();
  await expect(page.locator("#status")).toContainText("Citizen · Sauvegarde 1");
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.find(r=>r.action==="apply_package").token)).toBe("citizen-token");
  await page.locator("#profile-toggle").click();
  await expect(page.getByRole("button", {name:"Citizen · Sauvegarde 1", exact:true})).toBeVisible();
});

test("home drop creates a separate profile for client mods and applies additions", async ({page}) => {
  await page.setViewportSize({width:800,height:600});
  await boot(page, "add-only");
  await page.waitForTimeout(400);
  await page.screenshot({path:"artifacts/drop-home.png"});
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["C:\\mods\\Pack Réaliste.zip"]}}));
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.find(r => r.action === "save_package").name)).toBe("Pack Réaliste (2)");
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "apply_package"))).toHaveLength(1);
});

test("mixed drop identifies both games and allows cancellation before replacement", async ({page}) => {
  await page.setViewportSize({width:800,height:600});
  await boot(page, "audio-drop");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["D:\\mods\\Audio.zip","C:\\mods\\tracers.rpf"]}}));
  await expect(page.locator("#restore-files")).toContainText("Remplacer · GTA V Legacy · x64/audio/sfx/WEAPONS_PLAYER.rpf");
  await expect(page.locator("#restore-files")).toContainText("Ajouter · FiveM");
  await page.waitForTimeout(500);
  await page.screenshot({path:"artifacts/drop-games.png"});
  await page.locator("#cancel-apply").click();
  await expect(page.locator("#apply-profile")).toBeVisible();
  expect(await page.evaluate(() => window.requests.some(r => r.action === "apply_package"))).toBe(false);
});

test("an ambiguous image cannot silently install a ReShade layer", async ({page}) => {
  await boot(page, "ambiguous-png");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["D:\\mods\\player.png"]}}));
  await expect(page.locator("#restore-summary")).toContainText("calque ReShade");
  expect(await page.evaluate(() => window.requests.some(r => r.action === "apply_package"))).toBe(false);
});

test("incompatible drop explains the blocked file without saving a partial profile", async ({page}) => {
  await boot(page, "reshade-error");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["D:\\Layer.png","D:\\mods\\tracers.rpf"]}}));
  await expect(page.locator("#panel-title")).toHaveText("Installation en attente");
  expect(await page.evaluate(() => window.requests.some(r => ["save_package","apply_package"].includes(r.action)))).toBe(false);
});

test("clicking a profile switches managed files without another confirmation", async ({page}) => {
  await page.setViewportSize({width:800,height:600});
  await boot(page, "switch");
  await expect(page.locator("#active-name")).toHaveText("Nuit");
  await page.locator("#profile-toggle").click();
  await page.waitForTimeout(500);
  await page.screenshot({path:"artifacts/switch.png"});
  await page.getByRole("button", {name:"Pack Réaliste", exact:true}).click();
  await expect(page.locator("#active-name")).toHaveText("Pack Réaliste");
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "apply_package"))).toEqual([{action:"apply_package",token:"switch"}]);
});

test("profile shortcut still previews an unmanaged replacement", async ({page}) => {
  await boot(page);
  await page.locator("#profile-toggle").click();
  await page.getByRole("button", {name:"Pack Réaliste", exact:true}).click();
  await expect(page.locator("#confirm-apply")).toBeVisible();
  expect(await page.evaluate(() => window.requests.some(r => r.action === "apply_package"))).toBe(false);
});

test("a second drop can switch files already managed by ModShift", async ({page}) => {
  await boot(page, "switch");
  await page.evaluate(() => window.testDrop({payload:{type:"drop", paths:["D:\\Packs\\Jour.zip"]}}));
  await expect(page.locator("#active-name")).toHaveText("Jour");
  await expect(page.locator("#undo")).toBeVisible();
  expect(await page.evaluate(() => window.requests.filter(r => r.action === "apply_package"))).toHaveLength(1);
});
