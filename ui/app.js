const $ = (selector, root = document) => root.querySelector(selector);
const content = $('#content');
const dialog = $('#dialog');
const modal = $('#modal');
const tauri = window.__TAURI__;
const games = {five_m: 'FiveM', legacy: 'GTA V Legacy', enhanced: 'GTA V Enhanced'};
let state;
let view = 'welcome';
let busy = false;
let reference = null;
let clean = null;
let importDraft = null;

const escape = value => String(value ?? '').replace(/[&<>"']/g, char =>
  ({'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;'})[char]);
const icon = name => '<svg aria-hidden="true"><use href="icons.svg#' + name + '"/></svg>';
const api = (action, payload = {}) => tauri.core.invoke('modshift', {request: {action, ...payload}});
const external = link => tauri.core.invoke('open_official', {link});
const profile = () => state.profiles.find(item => item.id === view);
const install = id => state.installations.find(item => item.id === id);
const label = i => games[i.game] + ' · ' + i.root;
const selectInstalls = entries => entries.map(i =>
  '<option value="' + escape(i.id) + '">' + escape(label(i)) + '</option>').join('');
const actionButton = (action, title, symbol = '', css = '') =>
  '<button type="button" class="' + css + '" data-action="' + action + '">' + (symbol ? icon(symbol) : '') + title + '</button>';

function message(text, error = false) {
  const box = $('#notice');
  box.textContent = text;
  box.classList.toggle('error', error);
  box.hidden = !text;
}

async function work(task, {refresh = true, inDialog = false, progress = 'Opération en cours…'} = {}) {
  if (busy) return;
  busy = true;
  content.setAttribute('aria-busy', 'true');
  document.body.style.cursor = 'progress';
  const modalError = inDialog ? $('.error-text', modal) : null;
  if (modalError) modalError.textContent = '';
  message(progress);
  const controls = [...document.querySelectorAll('button:not(:disabled), select:not(:disabled), input:not(:disabled)')];
  for (const control of controls) control.disabled = true;
  try {
    await task();
    if ($('#notice').textContent === progress) message('');
  } catch (error) {
    if (modalError && dialog.open) {
      modalError.textContent = String(error);
      message('');
    } else {
      message(String(error), true);
    }
    if (refresh) {
      try { state = await api('snapshot'); } catch { /* Preserve original error. */ }
    }
  } finally {
    busy = false;
    content.setAttribute('aria-busy', 'false');
    document.body.style.cursor = '';
    for (const control of controls) control.disabled = false;
    if (state) render();
  }
}

function heading(title, description = '', action = '') {
  return '<div class="heading"><div><h1>' + escape(title) + '</h1>' +
    (description ? '<p>' + escape(description) + '</p>' : '') + '</div>' + action + '</div>';
}

function setView(next) {
  view = next;
  message('');
  render();
  content.focus();
}

function render() {
  const current = profile();
  const active = state.profiles.find(p => p.id === state.active);
  $('#active').textContent = state.pending ? 'Récupération requise' : active ? 'Actif · ' + active.name :
    state.last_operation ? 'Vanilla · fichiers gérés' : 'Aucun profil actif';
  $('#location').textContent = current ? 'Profils' : ({
    welcome: 'Profils', vanilla: 'Profils', installations: 'Outils', clean: 'Outils', reshade: 'Outils'
  })[view] ?? 'Profils';
  const entries = [{id:'vanilla', name:'Vanilla · sans mods'}, ...state.profiles];
  $('#profiles').innerHTML = entries.map(p => '<button data-view="' + escape(p.id) + '"' +
    (view === p.id ? ' aria-current="page"' : '') + '>' + icon(p.id === 'vanilla' ? 'layers' : 'folder') +
    '<span>' + escape(p.name) + '</span></button>').join('');
  for (const button of $('#tools').querySelectorAll('button')) {
    if (button.dataset.view === view) button.setAttribute('aria-current', 'page');
    else button.removeAttribute('aria-current');
  }
  $('#recovery').hidden = !state.pending;
  $('#recovery').innerHTML = state.pending
    ? '<div class="row"><div><strong>Opération interrompue</strong><p>Fermez FiveM et GTA V pour restaurer les fichiers à leur état précédent.</p></div>' +
      actionButton('recover', 'Restaurer') + '</div>' : '';
  if (current) renderProfile(current);
  else if (view === 'vanilla') renderVanilla();
  else if (view === 'installations') renderInstallations();
  else if (view === 'clean') {
    renderClean();
    const selector = $('#clean-game');
    if (selector && cleanGame && install(cleanGame)) selector.value = cleanGame;
    if (reference && $('#reference')) $('#reference').textContent = reference;
  }
  else if (view === 'reshade') renderReshade();
  else renderWelcome();
  if (state.pending) {
    $('#new-profile').disabled = true;
    for (const button of content.querySelectorAll('button')) button.disabled = true;
  } else {
    $('#new-profile').disabled = false;
  }
}

function renderWelcome() {
  content.innerHTML = heading('Bienvenue dans ModShift') +
    '<div class="empty">' + icon('layers') + '<h2>Créez votre premier profil</h2>' +
    '<p>Créez un profil, déposez vos packs et activez-le avant de jouer.</p>' +
    '<div class="actions">' + actionButton('new', 'Créer un profil', 'plus', 'primary') + '</div></div>' +
    (state.installations.length ? '' : '<div class="line-note">Aucune installation détectée. ' +
      actionButton('add-install', 'Choisir un dossier', 'folder') + '</div>');
}

function renderProfile(p) {
  const applied = state.active === p.id;
  const deployable = p.entries.filter(e => e.destination).length;
  content.innerHTML = heading(p.name, deployable + ' fichier' + (deployable === 1 ? '' : 's') + ' prêt(s) à appliquer. Fermez le jeu avant de changer de profil.',
    '<button class="primary" data-action="activate"' + (!deployable || applied || !state.installations.length ? ' disabled' : '') + '>' +
    icon('play') + (applied ? 'Profil actif' : 'Activer le profil') + '</button>') +
    (!applied
      ? '<section id="drop" class="drop" aria-labelledby="drop-title">' + icon('upload') +
        '<h2 id="drop-title">Glissez vos packs ici</h2><p>Fichiers, dossiers ou ZIP. ModShift prépare leur emplacement.</p><div class="actions">' +
        actionButton('files', 'Ajouter des fichiers', 'plus') + actionButton('folders', 'Choisir un dossier', 'folder') + '</div></section>'
      : '<p class="line-note">Pour modifier ce profil, activez Vanilla ou un autre profil.</p>') +
    (!state.installations.length ? '<div class="line-note">Choisissez votre dossier de jeu pour appliquer vos packs. ' + actionButton('add-install', 'Choisir mon jeu', 'folder') + '</div>' : '') +
    '<div class="section-title"><h2>Contenu du profil</h2><span>' + p.entries.length + '</span></div>' +
    (p.entries.length ? '<div class="list">' + p.entries.map(e => {
      const i = e.destination ? install(e.destination.installation) : null;
      const detail = i ? games[i.game] + ' · ' + e.destination.relative : 'Conservé dans le profil';
      return '<div class="row"><div><strong>' + escape(e.name) + '</strong><p>' + escape(e.kind + ' · ' + detail) +
        '</p></div>' + (applied ? '' : '<button class="icon" data-remove="' + escape(e.id) + '" aria-label="' +
        escape('Retirer ' + e.name) + '">' + icon('remove') + '</button>') + '</div>';
    }).join('') + '</div>' : '<p>Les fichiers importés apparaîtront ici.</p>');
}

function renderVanilla() {
  content.innerHTML = heading('Vanilla', 'Restaure les originaux sauvegardés et retire les fichiers ajoutés par ModShift.',
    actionButton('vanilla', 'Revenir sans mods', 'layers', 'primary')) +
    '<p>Pour examiner aussi les modifications faites à la main, ouvrez Nettoyage.</p>';
}

function renderInstallations() {
  content.innerHTML = heading('Installations', 'Sélectionnez le dossier du jeu ou le dossier FiveM.app.',
    '<div class="actions">' + actionButton('detect', 'Détecter') +
    actionButton('add-install', 'Ajouter un chemin', 'plus', 'primary') + '</div>') +
    (state.installations.length ? '<div class="list">' + state.installations.map(i =>
      '<div class="row"><div><strong>' + escape(games[i.game]) + '</strong><p class="mono">' + escape(i.root) +
      '</p></div><button data-edit="' + escape(i.id) + '">Modifier le chemin</button></div>').join('') + '</div>' :
      '<p>Aucune installation détectée.</p>');
}

function renderClean() {
  content.innerHTML = heading('Nettoyage', 'Clean All restaure Vanilla et permet de mettre des fichiers choisis en quarantaine.') +
    (state.installations.length ? '<label class="field"><span>Installation à examiner</span><select id="clean-game">' +
      selectInstalls(state.installations) + '</select></label><div class="row"><div><strong>Copie de référence GTA V</strong>' +
      '<p id="reference">Facultative. Choisissez une copie propre de la même version, vérifiée avec le launcher.</p></div>' +
      actionButton('reference', 'Choisir', 'folder') + '</div><div class="actions">' +
      actionButton('preview-clean', 'Prévisualiser Clean All', '', 'primary') + '</div>' : '<p>Ajoutez une installation pour lancer l’inventaire.</p>') +
    '<p class="line-note">Sans copie fiable, l’inventaire signale les originaux incertains. Les sauvegardes, réglages et raccourcis sont protégés.</p>' +
    actionButton('verify', 'Vérifier GTA V avec le launcher', 'arrow') +
    '<div class="section-title"><h2>Quarantaine</h2><span>' + state.quarantine.length + '</span></div>' +
    (state.quarantine.length ? '<div class="list">' + state.quarantine.map(q =>
      '<div class="row"><div><strong>' + escape(q.destination.relative) + '</strong><p>' +
      escape(install(q.destination.installation)?.root ?? '') + '</p></div><button data-restore="' + escape(q.id) +
      '">Restaurer</button></div>').join('') + '</div>' : '<p>La quarantaine est vide.</p>');
}

function renderReshade() {
  content.innerHTML = heading('ReShade', 'Distribution officielle et presets associés aux profils.') +
    '<div class="list"><div class="row"><div><strong>Installateur officiel</strong>' +
    '<p>La configuration interactive se fait dans l’assistant ReShade. Aucune installation automatique n’est validée dans cette version.</p></div>' +
    actionButton('reshade', 'Voir la distribution', 'arrow') + '</div>' +
    '<div class="row"><div><strong>Presets importés</strong><p>Un preset déployé utilise ModShift/ReShadePreset.ini. ' +
    'Dans votre installation ReShade compatible, sélectionnez ce fichier comme preset de démarrage.</p></div></div>' +
    '<div class="row"><div><strong>Layer PNG</strong><p>Avec l’effet SweetFX Layer.fx configuré pour Layer.png, ajoutez le dossier ' +
    'ModShift/Textures de votre installation aux chemins de textures de ReShade.</p></div></div>' +
    '<div class="row"><div><strong>Règles des serveurs FiveM</strong><p>Le serveur décide des modifications client autorisées.</p></div>' +
    actionButton('fivem', 'Consulter les règles', 'arrow') + '</div></div>';
}

function showModal(title, body, buttons) {
  modal.innerHTML = '<h2 id="dialog-title">' + escape(title) + '</h2>' + body +
    '<div class="error-text" role="alert"></div><div class="actions">' + buttons + '</div>';
  if (!dialog.open) dialog.showModal();
  modal.querySelector('[autofocus]')?.focus();
}
const cancel = () => actionButton('close-modal', 'Annuler');

function newProfile() {
  showModal('Créer un profil',
    '<label class="field"><span>Nom du profil</span><input id="profile-name" type="text" maxlength="64" autofocus></label>',
    cancel() + actionButton('create', 'Créer le profil', 'plus', 'primary'));
}

async function chooseFolder() {
  return tauri.dialog.open({directory: true, multiple: false});
}

async function chooseInstallation(id = null) {
  const path = await chooseFolder();
  if (!path) return;
  await work(async () => {
    state = await api('set_installation', {id, path});
    view = 'installations';
    message('Chemin enregistré.');
  });
}

async function startImport(sources) {
  const p = profile();
  if (!p || state.active === p.id || dialog.open || state.pending || busy || !sources?.length) return;
  await work(async () => {
    importDraft = {profile:p.id, preview:await api('preview_import', {sources})};
    renderImport();
  }, {progress:'Lecture et copie des fichiers…'});
}

function renderImport() {
  const presets = 'Preset ReShade';
  const archives = 'Archive RPF';
  const layer = 'Image PNG';
  const rows = importDraft.preview.candidates.map(c => {
    const rule = c.rule;
    const automatic = state.installations.filter(i => i.game === rule.game);
    const selectable = rule.game ? automatic : [presets, layer].includes(rule.kind) ? state.installations :
      rule.kind === archives ? state.installations.filter(i => i.game !== 'five_m') : [];
    const size = c.bytes >= 1048576 ? (c.bytes / 1048576).toFixed(1) + ' Mio' : c.bytes + ' o';
    const defaultInstall = automatic.length === 1 ? automatic[0].id : '';
    const automaticReady = Boolean(defaultInstall);
    return '<details class="import-item" data-file="' + c.id + '"' + (automaticReady ? '' : ' open') + '><summary><strong>' + escape(c.name) + '</strong><span>' + (automaticReady ? escape(games[rule.game]) + ' · emplacement trouvé' : 'Choix nécessaire') + '</span></summary>' +
      '<p>' + escape(c.source + ' · ' + rule.kind + ' · ' + size) + '</p><p>' + escape(rule.message) + '</p>' +
      (rule.game && !automatic.length ? '<p>Ajoutez une installation ' + escape(games[rule.game]) + ' pour le déployer.</p>' : '') +
      '<div class="fields"><select aria-label="' + escape('Destination de ' + c.name) + '" class="file-mode">' +
      (selectable.length ? '<option value="deploy"' + (defaultInstall ? ' selected' : '') + '>' + (rule.kind === layer ? 'Utiliser comme layer' : 'Déployer avec ce profil') + '</option>' : '') +
      '<option value="keep"' + (!defaultInstall ? ' selected' : '') + '>Conserver dans le profil</option><option value="ignore">Ignorer</option></select>' +
      (selectable.length ? '<select class="file-game" aria-label="Installation" ' + (!defaultInstall ? 'hidden' : '') +
        '><option value="">Choisir une installation</option>' + selectInstalls(selectable) + '</select>' : '') + '</div>' +
      (rule.kind === archives ? '<label class="field manual-path" hidden><span>Chemin du RPF existant dans GTA V</span>' +
        '<input type="text" placeholder="x64/audio/sfx/RESIDENT.rpf"></label>' : '') +
      (rule.kind === presets ? '<p class="preset-path" hidden>Destination · ModShift/ReShadePreset.ini</p>' : '') +
      (rule.kind === layer ? '<p class="preset-path" hidden>Destination · ModShift/Textures/Layer.png</p>' : '') +
      (rule.destination ? '<p class="rule-path">Destination · ' + escape(rule.destination) + '</p>' : '') + '</details>';
  }).join('');
  showModal('Aperçu de l’import', '<p>' + importDraft.preview.candidates.length +
    ' fichiers. Confirmez les destinations avant l’import.</p>' + rows,
    cancel() + actionButton('commit-import', 'Ajouter au profil', 'plus', 'primary'));
  for (const row of modal.querySelectorAll('.import-item')) {
    const c = importDraft.preview.candidates[Number(row.dataset.file)];
    const game = $('.file-game', row);
    if (game && c.rule.game) {
      const matches = state.installations.filter(i => i.game === c.rule.game);
      if (matches.length === 1) game.value = matches[0].id;
    }
  }
}

function readChoices() {
  return [...modal.querySelectorAll('.import-item')].flatMap(row => {
    const mode = $('.file-mode', row).value;
    const id = Number(row.dataset.file);
    if (mode === 'ignore') return [];
    if (mode === 'keep') return [{id, mode}];
    const c = importDraft.preview.candidates[id];
    const installation = $('.file-game', row)?.value;
    if (!installation) throw new Error('Choisissez l’installation pour ' + c.name + '.');
    const relative = c.rule.destination ?? (c.rule.kind === 'Preset ReShade'
      ? 'ModShift/ReShadePreset.ini' : c.rule.kind === 'Image PNG'
      ? 'ModShift/Textures/Layer.png' : $('.manual-path input', row)?.value.trim());
    if (!relative) throw new Error('Indiquez le RPF que ' + c.name + ' doit remplacer.');
    return [{id, mode, installation, relative}];
  });
}

async function finishImport(replace = false) {
  await work(async () => {
    if (!replace) importDraft.selections = readChoices();
    const response = await api('commit_import', {
      profile:importDraft.profile, selections:importDraft.selections, replace
    });
    if (response.result.conflicts.length) {
      showModal('Conflits dans le profil',
        '<p>Le remplacement s’applique aux fichiers de profil listés ci-dessous.</p><ul>' +
        response.result.conflicts.map(c => '<li>' + escape(c) + '</li>').join('') + '</ul>',
        actionButton('back-import', 'Revoir les choix') + actionButton('replace', 'Remplacer dans le profil', '', 'primary'));
      return;
    }
    state = response.state;
    importDraft = null;
    dialog.close();
    message(response.result.added + ' fichier(s) importé(s).');
  }, {inDialog:true, progress:'Enregistrement des copies locales…'});
}

function renderCleanPreview() {
  const rows = clean.findings.map(item =>
    '<div class="row"><div><strong>' + escape(item.destination.relative) +
    '</strong><p>' + escape(item.description) + '</p></div>' +
    (item.selectable ? '<label class="choice"><input type="checkbox" value="' + escape(item.id) +
     '"><span>Sélectionner</span></label>' : '') + '</div>').join('');
  showModal('Aperçu Clean All',
    '<p>' + clean.managed_changes + ' changement(s) Vanilla sur les profils gérés. ' +
    (clean.verified_reference ? 'Copie de référence comparée.' :
      'Référence absente. La vérification officielle reste nécessaire pour les originaux incertains.') + '</p>' +
    (rows ? '<div class="list">' + rows + '</div>' : '<p>Aucune modification manuelle recensée dans le périmètre analysé.</p>'),
    cancel() + actionButton('confirm-clean', 'Confirmer Clean All', '', 'primary'));
}

let cleanGame = null;
async function handle(action, button) {
  switch (action) {
    case 'new': newProfile(); break;
    case 'create': {
      const name = $('#profile-name').value;
      await work(async () => {
        const response = await api('create_profile', {name});
        state = response.state;
        view = response.profile;
        dialog.close();
        message('Profil créé.');
      }, {inDialog:true});
      break;
    }
    case 'detect':
      await work(async () => { state = await api('detect'); message('Détection terminée.'); });
      break;
    case 'add-install': await chooseInstallation(); break;
    case 'files': {
      const files = await tauri.dialog.open({multiple:true, directory:false});
      if (files) await startImport(Array.isArray(files) ? files : [files]);
      break;
    }
    case 'folders': {
      const path = await chooseFolder();
      if (path) await startImport([path]);
      break;
    }
    case 'activate':
    case 'vanilla':
      await work(async () => {
        state = await api('activate', {profile: action === 'activate' ? view : null});
        clean = null;
        message(action === 'activate' ? 'Profil appliqué et fichiers vérifiés.' : 'Vanilla appliqué aux fichiers gérés.');
      }, {progress:'Sauvegarde, application et vérification des fichiers…'});
      break;
    case 'recover':
      await work(async () => { state = await api('recover'); message('État précédent restauré.'); });
      break;
    case 'commit-import': await finishImport(); break;
    case 'replace': await finishImport(true); break;
    case 'back-import': renderImport(); break;
    case 'close-modal': dialog.close(); break;
    case 'reference': {
      if ($('#clean-game').selectedOptions[0] && install($('#clean-game').value).game === 'five_m') {
        message('Les copies de référence sont disponibles pour GTA V.', true);
        break;
      }
      const path = await chooseFolder();
      if (path) {
        reference = path;
        $('#reference').textContent = path;
      }
      break;
    }
    case 'preview-clean':
      cleanGame = $('#clean-game').value;
      await work(async () => {
        clean = await api('preview_clean', {installation:cleanGame, reference});
        renderCleanPreview();
      }, {progress:'Inventaire et comparaison des fichiers…'});
      break;
    case 'confirm-clean':
      await work(async () => {
        const selection = [...modal.querySelectorAll('input:checked')].map(input => input.value);
        state = await api('commit_clean', {token:clean.token, selection});
        clean = null;
        dialog.close();
        message('Nettoyage terminé. Les fichiers mis en quarantaine restent récupérables.');
      }, {inDialog:true, progress:'Application du nettoyage…'});
      break;
    case 'reshade':
      showModal('Ouvrir la distribution officielle ReShade',
        '<p>Le bouton ouvre reshade.me dans le navigateur. Vous pourrez télécharger l’assistant standard et examiner les configurations qu’il propose.</p>',
        cancel() + actionButton('open-reshade', 'Ouvrir reshade.me', 'arrow', 'primary'));
      break;
    case 'open-reshade': await external('reshade'); dialog.close(); break;
    case 'verify':
      showModal('Vérifier GTA V', '<p>Ouvrez les instructions officielles de votre launcher.</p>',
        actionButton('close-modal', 'Fermer') + actionButton('rockstar', 'Rockstar', 'arrow') +
        actionButton('steam', 'Steam', 'arrow') + actionButton('epic', 'Epic Games', 'arrow'));
      break;
    case 'github': await external('github'); break;
    case 'rockstar':
    case 'steam':
    case 'epic':
    case 'fivem': await external(action); break;
    case 'confirm-restore':
      await work(async () => {
        state = await api('restore_quarantine', {id:button.dataset.id});
        dialog.close();
        message('Fichier restauré.');
      }, {inDialog:true});
      break;
  }
}

document.addEventListener('change', event => {
  const target = event.target;
  if (target.id === 'clean-game') {
    cleanGame = target.value;
    reference = null;
    $('#reference').textContent = 'Facultative. Choisissez une copie propre de la même version, vérifiée avec le launcher.';
  }
  if (!target.matches('.file-mode')) return;
  const row = target.closest('.import-item');
  for (const field of row.querySelectorAll('.file-game,.manual-path,.preset-path')) field.hidden = target.value !== 'deploy';
});

document.addEventListener('keydown', event => {
  if (event.key === 'Enter' && event.target.id === 'profile-name' && !busy) {
    event.preventDefault();
    void handle('create');
  }
});
dialog.addEventListener('cancel', event => { if (busy) event.preventDefault(); });
dialog.addEventListener('close', () => {
  if (importDraft) {
    importDraft = null;
    void api('cancel_import').catch(error => message(String(error), true));
  }
});

document.addEventListener('click', async event => {
  const button = event.target.closest('button');
  if (!button || busy || !state) return;
  try {
    if (button.id === 'new-profile') newProfile();
    else if (button.dataset.view) setView(button.dataset.view);
    else if (button.dataset.edit) await chooseInstallation(button.dataset.edit);
    else if (button.dataset.remove) await work(async () => {
      state = await api('remove_entry', {profile:view, entry:button.dataset.remove});
      message('Fichier retiré du profil.');
    });
    else if (button.dataset.restore) {
      const item = state.quarantine.find(q => q.id === button.dataset.restore);
      showModal('Restaurer un fichier', '<p>' + escape(item.destination.relative) + '</p>',
        cancel() + '<button class="primary" data-action="confirm-restore" data-id="' + escape(item.id) + '">Restaurer</button>');
    } else if (button.dataset.action) await handle(button.dataset.action, button);
  } catch (error) {
    message(String(error), true);
  }
});

if (tauri) {
  await work(async () => {
    state = await api('snapshot');
    view = state.active ?? state.profiles[0]?.id ?? 'welcome';
  }, {refresh:false, progress:'Recherche des installations…'});
  await tauri.webview.getCurrentWebview().onDragDropEvent(event => {
    $('#drop')?.classList.toggle('over', event.payload.type === 'over' || event.payload.type === 'enter');
    if (event.payload.type === 'drop') {
      const area = $('#drop');
      if (area) void startImport(event.payload.paths);
    }
  });
} else {
  content.setAttribute('aria-busy','false');
  message('Ouvrez ModShift depuis l’application Windows.', true);
}
