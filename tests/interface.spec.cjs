const {test, expect} = require('@playwright/test');
// A deterministic IPC adapter tests presentation only. Rust tests exercise real disk writes.
async function boot(page, empty = false) {
  await page.addInitScript(({empty}) => {
    const state = {profiles:empty ? [] : [{id:'one',name:'FiveM',folder:'C:\\Games\\FiveM\\mods'},{id:'two',name:'GTA V',folder:'C:\\Games\\GTA V\\mods'}],selected:'one',can_undo:false,pending:false};
    window.__TAURI__ = {core:{invoke:async (_, {request:r}) => {
      if(r.action === 'select_profile') state.selected = r.id;
      if(r.action === 'edit_profile') { state.profiles.push({id:'new',name:r.name,folder:r.folder}); state.selected = 'new'; }
      if(r.action === 'install_direct') {state.can_undo = true; return {result:{installed:2,duplicates:0,conflicts:[]},state};}
      if(r.action === 'undo_direct') state.can_undo = false;
      return state;
    }},dialog:{open:async ({directory}) => directory ? 'C:\\Games\\Skyrim\\mods' : ['C:\\Downloads\\pack.zip']},webview:{getCurrentWebview:() => ({onDragDropEvent:async callback => {window.testDrop = callback;}})}};
  }, {empty});
  await page.goto('http://127.0.0.1:3000');
}
test('panels share space during a reversible transition; profile selects immediately', async ({page}) => {
  await boot(page); await expect(page.locator('#active-name')).toHaveText('FiveM');
  const before = await page.locator('#profiles-panel').boundingBox();
  await page.locator('#profile-toggle').click(); await page.waitForTimeout(170);
  const {middle,bottom} = await page.evaluate(() => ({middle:document.querySelector('#profiles-panel').getBoundingClientRect().toJSON(),bottom:document.querySelector('#install-panel').getBoundingClientRect().toJSON()}));
  expect(middle.height).toBeGreaterThan(before.height+10);
  expect(Math.abs(bottom.y - middle.y - middle.height - 12)).toBeLessThan(2);
  await page.getByRole('button',{name:'GTA V',exact:true}).click();
  await expect(page.locator('#app')).not.toHaveClass(/manage/);
  await expect(page.locator('#active-name')).toHaveText('GTA V');
});
test('first launch creates a profile with a native-folder suggested name', async ({page}) => {
  await boot(page,true); await page.getByRole('button',{name:'Choisir un dossier',exact:true}).click();
  await expect(page.locator('#profile-name')).toHaveValue('Skyrim');
  await page.locator('#profile-name').fill('Skyrim'); await page.getByRole('button',{name:'Créer le profil',exact:true}).click();
  await expect(page.locator('#active-name')).toHaveText('Skyrim');
  await expect(page.locator('#app')).not.toHaveClass(/manage/);
});
test('native drop installs and exposes undo', async ({page}) => {
  await boot(page); await page.evaluate(() => window.testDrop({payload:{type:'drop',paths:['C:\\Downloads\\pack.zip']}}));
  await expect(page.locator('#drop-title')).toHaveText('2 fichier(s) installé(s)');
  await page.locator('#undo').click(); await expect(page.locator('#status')).toContainText('restaurés');
});
for(const colorScheme of ['light','dark']) test(`capture ${colorScheme} installation and profiles`, async ({page}) => {
  await page.emulateMedia({colorScheme}); await boot(page);
  await expect(page.locator('#active-name')).toHaveText('FiveM');
  await page.screenshot({path:`artifacts/${colorScheme}-install.png`});
  await page.locator('#profile-toggle').click(); await page.waitForTimeout(400);
  await page.screenshot({path:`artifacts/${colorScheme}-profiles.png`});
  await page.setViewportSize({width:390,height:306});
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
});
