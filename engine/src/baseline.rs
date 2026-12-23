use crate::transaction::Step;
use crate::*;

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Reference {
    #[serde(default)]
    marker: Option<String>,
    pub(crate) root: PathBuf,
    pub(crate) files: BTreeMap<String, String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct BaseRecord {
    pub(crate) installation: String,
    pub(crate) game: Game,
    pub(crate) reference: Option<Reference>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Captured {
    #[serde(default)]
    pub(crate) marker: Option<String>,
    pub(crate) base: String,
    pub(crate) files: BTreeMap<String, String>,
    pub(crate) removed: BTreeSet<String>,
    pub(crate) partial: bool,
    #[serde(default)]
    pub(crate) complete: bool,
}

pub(crate) struct RestorePlan {
    token: String,
    target: String,
    steps: Vec<Step>,
    current: Captured,
    update_image: Option<Captured>,
    fingerprint: BTreeMap<String, String>,
    watched: BTreeSet<String>,
    watch_all: bool,
}

#[derive(Serialize)]
pub struct BaseView {
    pub base: String,
    pub ready: bool,
    pub detected: usize,
    pub modified: usize,
    pub partial: bool,
    pub reference: Option<PathBuf>,
    pub game: Game,
    pub complete: bool,
}

#[derive(Serialize)]
pub struct RestorePreview {
    pub token: String,
    pub changes: Vec<String>,
    pub partial: bool,
}

fn personal(relative: &str) -> bool {
    let lower = relative.to_lowercase();
    let filename = lower.rsplit('/').next().unwrap_or(&lower);
    if matches!(filename, "reshade.ini" | "enbseries.ini" | "enblocal.ini") {
        return false;
    }
    if [
        "mods/",
        "addons/",
        "plugins/",
        "scripts/",
        "reshade-shaders/",
    ]
    .iter()
    .any(|p| lower.starts_with(p))
        && matches!(filename.rsplit('.').next(), Some("ini" | "cfg"))
    {
        return false;
    }
    clean::protected(&lower)
}

pub(crate) fn mod_candidate(game: Game, relative: &str) -> bool {
    let lower = relative.to_lowercase();
    if personal(relative) {
        return false;
    }
    clean::safe_candidate(game, &lower)
        || [
            "mods/",
            "addons/",
            "plugins/",
            "scripts/",
            "reshade-shaders/",
        ]
        .iter()
        .any(|p| lower.starts_with(p))
        || matches!(
            lower.as_str(),
            "dxgi.dll"
                | "d3d11.dll"
                | "d3d12.dll"
                | "dinput8.dll"
                | "scripthookv.dll"
                | "reshade.ini"
                | "enbseries.ini"
                | "enblocal.ini"
        )
}

impl Engine {
    pub fn refresh_base_profiles(&mut self) -> Result<()> {
        if self.state.journal.is_some() {
            return Ok(());
        }
        self.detect()?;
        self.refresh_known_bases()
    }

    pub(crate) fn refresh_known_bases(&mut self) -> Result<()> {
        let roots: Vec<_> = self
            .state
            .installations
            .iter()
            .map(|i| i.root.clone())
            .chain(self.state.profiles.iter().filter_map(|p| p.folder.clone()))
            .collect();
        for path in roots {
            if let Ok((game, root)) = detect::validate(&path) {
                if paths::overlap(&root, &self.data) {
                    continue;
                }
                self.ensure_base(game, &root)?;
            }
        }
        Ok(())
    }

    pub fn discover_folder_base(&mut self, folder: &Path) -> Result<Option<String>> {
        self.ready()?;
        let detected = detect::validate(folder).or_else(|e| {
            if folder
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("mods"))
            {
                detect::validate(folder.parent().context("Dossier parent absent.")?)
            } else {
                Err(e)
            }
        });
        match detected {
            Ok((game, root)) => self.ensure_base(game, &root).map(Some),
            Err(_) => Ok(None),
        }
    }

    fn ensure_base(&mut self, game: Game, root: &Path) -> Result<String> {
        use sha2::{Digest, Sha256};
        ensure!(
            !paths::overlap(root, &self.data),
            "Destination Vanilla invalide."
        );
        let id = format!(
            "base-{:x}",
            Sha256::digest(root.to_string_lossy().to_lowercase().as_bytes())
        );
        if self.state.bases.contains_key(&id) {
            return Ok(id);
        }
        let mut next = self.state.clone();
        let installation = format!("game-{}", Uuid::new_v4().simple());
        next.installations.push(Installation {
            id: installation.clone(),
            game,
            root: root.to_owned(),
        });
        let game_name = match game {
            Game::FiveM => "FiveM",
            Game::Legacy => "GTA V Legacy",
            Game::Enhanced => "GTA V Enhanced",
        };
        next.profiles.push(Profile {
            id: id.clone(),
            name: format!("{game_name} · Vanilla"),
            entries: vec![],
            kind: ProfileKind::Base,
            base_id: Some(id.clone()),
            folder: Some(root.to_owned()),
        });
        next.bases.insert(
            id.clone(),
            BaseRecord {
                installation,
                game,
                reference: None,
            },
        );
        self.save(next)?;
        Ok(id)
    }

    fn base_for_profile(&self, id: &str) -> Result<String> {
        self.state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.base_id.clone())
            .context("Aucune installation Vanilla associée.")
    }

    fn root_files(&self, root: &Path, only_mods: Option<Game>) -> Result<BTreeMap<String, String>> {
        let root = paths::root(root)?;
        ensure!(
            !paths::overlap(&root, &self.data),
            "Ce dossier chevauche les données ModShift."
        );
        let mut files = BTreeMap::new();
        for (_, file) in clean::scan(&root)? {
            if personal(&file.relative)
                || only_mods.is_some_and(|game| !mod_candidate(game, &file.relative))
            {
                continue;
            }
            ensure!(
                !file.link,
                "Un lien empêche l’inventaire : {}",
                file.relative
            );
            let hash = paths::hash(&file.path)?.context("Fichier disparu pendant l’inventaire.")?;
            files.insert(
                if cfg!(windows) {
                    file.relative.to_lowercase()
                } else {
                    file.relative
                },
                hash,
            );
        }
        Ok(files)
    }

    pub fn set_base_reference(&mut self, id: &str, reference: &Path) -> Result<()> {
        self.ready()?;
        detect::ensure_closed()?;
        let base_id = self.base_for_profile(id)?;
        let base = self
            .state
            .bases
            .get(&base_id)
            .context("Profil Vanilla absent.")?;
        let (game, reference) = detect::validate(reference)?;
        let target = &self.installation(&base.installation)?.root;
        ensure!(
            game == base.game
                && !paths::overlap(&reference, target)
                && !paths::overlap(&reference, &self.data),
            "Choisissez une copie propre distincte de la même édition."
        );
        let marker = match game {
            Game::Legacy => Some("GTA5.exe"),
            Game::Enhanced => Some("GTA5_Enhanced.exe"),
            Game::FiveM => None,
        };
        if let Some(marker) = marker {
            ensure!(
                paths::hash(&paths::target(target, marker)?)?
                    == paths::hash(&paths::target(&reference, marker)?)?,
                "La référence doit correspondre à la même version du jeu."
            );
        }
        let marker_hash = self.current_marker(base)?;
        let files = self.root_files(&reference, None)?;
        ensure!(
            !files.is_empty(),
            "La référence ne contient aucun fichier de jeu exploitable."
        );
        ensure!(!self.state.saved.values().any(|s|s.base==base_id && !s.partial) || base.reference.as_ref().is_some_and(|r|r.files==files), "Une référence différente invaliderait les profils enregistrés. Conservez la référence de cette version.");
        ensure!(
            self.current_marker(base)? == marker_hash,
            "Le jeu a changé pendant l’analyse de la référence."
        );
        if let Some(marker_name) = marker {
            ensure!(
                paths::hash(&paths::target(&reference, marker_name)?)? == marker_hash,
                "La référence a changé de version pendant son analyse."
            );
        }
        let marker = marker_hash;
        let mut next = self.state.clone();
        next.bases.get_mut(&base_id).unwrap().reference = Some(Reference {
            marker,
            root: reference,
            files,
        });
        self.base_plan = None;
        self.save(next)
    }

    pub(crate) fn current_marker(&self, base: &BaseRecord) -> Result<Option<String>> {
        let marker = match base.game {
            Game::Legacy => Some("GTA5.exe"),
            Game::Enhanced => Some("GTA5_Enhanced.exe"),
            Game::FiveM => None,
        };
        marker
            .map(|name| {
                paths::hash(&paths::target(
                    &self.installation(&base.installation)?.root,
                    name,
                )?)
            })
            .transpose()
            .map(Option::flatten)
    }

    pub(crate) fn check_base_version(&self, base: &BaseRecord) -> Result<()> {
        let reference = base
            .reference
            .as_ref()
            .context("Les originaux Vanilla ne sont pas encore disponibles.")?;
        let marker = match base.game {
            Game::Legacy => Some("GTA5.exe"),
            Game::Enhanced => Some("GTA5_Enhanced.exe"),
            Game::FiveM => None,
        };
        if let Some(marker) = marker {
            let expected = reference
                .marker
                .clone()
                .or_else(|| {
                    paths::target(&reference.root, marker)
                        .ok()
                        .and_then(|p| paths::hash(&p).ok().flatten())
                })
                .context("Version de référence indisponible.")?;
            let current = paths::hash(&paths::target(
                &self.installation(&base.installation)?.root,
                marker,
            )?)?;
            ensure!(current.as_ref()==Some(&expected),"La version du jeu a changé. Fournissez les originaux de cette version avant de restaurer un profil.");
        }
        Ok(())
    }

    fn tracked_files(&self, base_id: &str) -> BTreeSet<String> {
        self.state
            .saved
            .values()
            .filter(|s| s.base == base_id && !s.complete)
            .flat_map(|s| s.files.keys().cloned())
            .collect()
    }

    fn capture_image(&self, base_id: &str) -> Result<Captured> {
        let base = self
            .state
            .bases
            .get(base_id)
            .context("Profil Vanilla absent.")?;
        if base.reference.is_some() {
            self.check_base_version(base)?;
        }
        let root = &self.installation(&base.installation)?.root;
        let current = self.root_files(
            root,
            if base.reference.is_none() {
                Some(base.game)
            } else {
                None
            },
        )?;
        let mut image = Captured {
            base: base_id.into(),
            files: BTreeMap::new(),
            removed: BTreeSet::new(),
            partial: base.reference.is_none(),
            complete: false,
            marker: self.current_marker(base)?,
        };
        let tracked = self.tracked_files(base_id);
        for (relative, hash) in &current {
            let expected = base.reference.as_ref().and_then(|r| r.files.get(relative));
            if expected == Some(hash) {
                continue;
            }
            if expected.is_some()
                || mod_candidate(base.game, relative)
                || tracked.contains(relative)
            {
                ensure!(
                    &self.backup_known(&paths::target(root, relative)?, hash)? == hash,
                    "Un fichier a changé pendant sa sauvegarde : {relative}"
                );
                image.files.insert(relative.clone(), hash.clone());
            }
        }
        if let Some(reference) = &base.reference {
            image.removed.extend(
                reference
                    .files
                    .keys()
                    .filter(|name| !current.contains_key(*name))
                    .cloned(),
            );
        }
        Ok(image)
    }

    pub fn base_view(&self, id: &str) -> Result<BaseView> {
        let base_id = self.base_for_profile(id)?;
        let base = self
            .state
            .bases
            .get(&base_id)
            .context("Profil Vanilla absent.")?;
        let ready = self.check_base_version(base).is_ok();
        let root = &self.installation(&base.installation)?.root;
        let current = self.root_files(root, if !ready { Some(base.game) } else { None })?;
        let detected = current
            .keys()
            .filter(|name| mod_candidate(base.game, name))
            .count();
        let modified = if let Some(r) = base.reference.as_ref().filter(|_| ready) {
            current
                .iter()
                .filter(|(name, hash)| r.files.get(*name).is_some_and(|old| old != *hash))
                .count()
                + r.files
                    .keys()
                    .filter(|name| !current.contains_key(*name))
                    .count()
        } else {
            0
        };
        Ok(BaseView {
            base: base_id,
            ready,
            detected,
            modified,
            partial: self.state.saved.get(id).is_some_and(|s| s.partial) || !ready,
            reference: base.reference.as_ref().map(|r| r.root.clone()),
            game: base.game,
            complete: self.state.saved.get(id).is_some_and(|s| s.complete),
        })
    }

    pub fn capture_installation(&mut self, id: &str, name: &str) -> Result<String> {
        self.ready()?;
        detect::ensure_closed()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 48 && !name.chars().any(char::is_control),
            "Nom de sauvegarde invalide."
        );
        let base_id = self.base_for_profile(id)?;
        let image = self.complete_image(&base_id)?;
        let root = self
            .installation(&self.state.bases[&base_id].installation)?
            .root
            .clone();
        let mut next = self.state.clone();
        let id = Self::add_capture(&mut next, image, root, name);
        next.selected = Some(id.clone());
        self.save(next)?;
        Ok(id)
    }

    fn complete_image(&self, base_id: &str) -> Result<Captured> {
        let base = self
            .state
            .bases
            .get(base_id)
            .context("Installation inconnue.")?;
        let root = &self.installation(&base.installation)?.root;
        let files = self.root_files(root, None)?;
        let mut required = 0u64;
        for (relative, hash) in &files {
            if self.verified_blob(hash).is_err() {
                required = required
                    .checked_add(fs::metadata(paths::target(root, relative)?)?.len())
                    .context("Sauvegarde trop volumineuse.")?;
            }
        }
        ensure!(fs2::available_space(&self.data)?.saturating_sub(64*1024*1024)>=required,"Espace insuffisant pour la configuration complète ({:.1} Gio nécessaires). Fournissez une référence propre pour ne sauvegarder que les différences.",required as f64/1_073_741_824.0);
        for (relative, hash) in &files {
            self.backup_known(&paths::target(root, relative)?, hash)?;
        }
        for (relative, hash) in &files {
            ensure!(
                paths::hash(&paths::target(root, relative)?)?.as_ref() == Some(hash),
                "Un fichier a changé pendant la sauvegarde : {relative}"
            );
        }
        detect::ensure_closed()?;
        Ok(Captured {
            base: base_id.into(),
            files,
            removed: BTreeSet::new(),
            partial: true,
            complete: true,
            marker: self.current_marker(base)?,
        })
    }

    fn add_capture(next: &mut State, image: Captured, root: PathBuf, name: &str) -> String {
        let mut name = name.to_owned();
        let base_name = name.clone();
        let mut count = 2;
        while next
            .profiles
            .iter()
            .any(|p| p.name.to_lowercase() == name.to_lowercase())
        {
            name = format!("{base_name} {count}");
            count += 1;
        }
        let id = Uuid::new_v4().to_string();
        next.profiles.push(Profile {
            id: id.clone(),
            name,
            entries: vec![],
            kind: ProfileKind::Saved,
            base_id: Some(image.base.clone()),
            folder: Some(root),
        });
        next.saved.insert(id.clone(), image);
        id
    }

    pub fn capture_current(&mut self, id: &str, name: &str) -> Result<String> {
        self.ready()?;
        detect::ensure_closed()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 48 && !name.chars().any(char::is_control),
            "Nom de sauvegarde invalide (48 caractères maximum)."
        );
        let base_id = self.base_for_profile(id)?;
        let image = self.capture_image(&base_id)?;
        ensure!(
            !image.files.is_empty() || !image.removed.is_empty(),
            "Aucune modification détectée à sauvegarder."
        );
        let root = self
            .installation(&self.state.bases[&base_id].installation)?
            .root
            .clone();
        let mut next = self.state.clone();
        let id = Self::add_capture(&mut next, image, root, name);
        next.selected = Some(id.clone());
        self.save(next)?;
        Ok(id)
    }

    fn backup_known(&self, path: &Path, expected: &str) -> Result<String> {
        if self.verified_blob(expected).is_ok() {
            return Ok(expected.into());
        }
        let size = fs::metadata(path)?.len();
        ensure!(
            fs2::available_space(&self.data)?.saturating_sub(64 * 1024 * 1024) >= size,
            "Espace insuffisant pour sauvegarder {}. Aucun fichier du jeu n’a été modifié.",
            path.display()
        );
        let hash = self.store_file(path)?;
        ensure!(
            hash == expected,
            "Un fichier a changé pendant sa sauvegarde : {}",
            path.display()
        );
        Ok(hash)
    }

    fn reference_blob(&self, reference: &Reference, relative: &str, hash: &str) -> Result<()> {
        if self.verified_blob(hash).is_ok() {
            return Ok(());
        }
        let path = paths::target(&reference.root, relative)?;
        ensure!(
            self.backup_known(&path, hash)? == hash,
            "La référence a changé : {relative}. Restauration annulée."
        );
        Ok(())
    }

    pub fn preview_configuration(&mut self, id: &str) -> Result<RestorePreview> {
        self.preview_configuration_image(id, None)
    }

    fn preview_configuration_image(
        &mut self,
        id: &str,
        update_image: Option<Captured>,
    ) -> Result<RestorePreview> {
        self.ready()?;
        detect::ensure_closed()?;
        self.base_plan = None;
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        let base_id = self.base_for_profile(id)?;
        let base = self
            .state
            .bases
            .get(&base_id)
            .context("Profil Vanilla absent.")?;
        let root = &self.installation(&base.installation)?.root;
        let captured = if let Some(image) = &update_image {
            Some(image)
        } else if profile.kind == ProfileKind::Base {
            None
        } else {
            Some(
                self.state
                    .saved
                    .get(id)
                    .context("Aucune configuration sauvegardée pour ce profil.")?,
            )
        };
        if let Some(marker) = captured.and_then(|image| image.marker.as_ref()) {
            ensure!(
                self.current_marker(base)?.as_ref() == Some(marker),
                "La sauvegarde appartient à une autre version du jeu."
            );
        }
        let partial = captured.is_some_and(|c| c.partial);
        let complete = captured.is_some_and(|c| c.complete);
        if !partial {
            self.check_base_version(base)?;
        }
        let mut desired = if partial {
            BTreeMap::new()
        } else {
            base.reference.as_ref().context("Originaux non disponibles. Choisissez une copie propre de la même version ; une installation déjà moddée n’est jamais enregistrée comme Vanilla.")?.files.clone()
        };
        if let Some(image) = captured {
            for name in &image.removed {
                desired.remove(name);
            }
            desired.extend(image.files.clone());
        }
        let current = self.root_files(
            root,
            if partial && !complete {
                Some(base.game)
            } else {
                None
            },
        )?;
        let tracked = self.tracked_files(&base_id);
        let keys: BTreeSet<_> = desired
            .keys()
            .chain(current.keys().filter(|name| {
                complete
                    || tracked.contains(*name)
                    || mod_candidate(base.game, name)
                    || (!partial
                        && base
                            .reference
                            .as_ref()
                            .is_some_and(|r| r.files.contains_key(*name)))
            }))
            .cloned()
            .collect();
        let watched = keys.clone();
        let fingerprint = current
            .iter()
            .filter(|(name, _)| watched.contains(*name))
            .map(|(name, hash)| (name.clone(), hash.clone()))
            .collect();
        let mut steps = Vec::new();
        for relative in keys {
            let before = current.get(&relative).cloned();
            let after = desired.get(&relative).cloned();
            if before == after {
                continue;
            }
            if let Some(hash) = &before {
                ensure!(
                    &self.store_file(&paths::target(root, &relative)?)? == hash,
                    "Un fichier a changé : {relative}"
                );
            }
            if let Some(hash) = &after {
                if captured.is_some_and(|image| image.files.get(&relative) == Some(hash)) {
                    self.verified_blob(hash)?;
                } else {
                    self.reference_blob(
                        base.reference.as_ref().context("Référence indisponible.")?,
                        &relative,
                        hash,
                    )?;
                }
            }
            steps.push(Step {
                destination: Destination {
                    installation: base.installation.clone(),
                    relative,
                },
                before,
                after,
            });
        }
        let token = Uuid::new_v4().to_string();
        let changes = steps
            .iter()
            .map(|s| s.destination.relative.clone())
            .collect();
        let current = if complete {
            self.complete_image(&base_id)?
        } else {
            self.capture_image(&base_id)?
        };
        self.base_plan = Some(RestorePlan {
            token: token.clone(),
            target: id.into(),
            steps,
            current,
            update_image,
            fingerprint,
            watched,
            watch_all: complete,
        });
        Ok(RestorePreview {
            token,
            changes,
            partial,
        })
    }

    pub fn commit_configuration(&mut self, token: &str) -> Result<()> {
        self.ready()?;
        let plan = self
            .base_plan
            .take()
            .filter(|p| p.token == token)
            .context("L’aperçu a expiré. Recommencez.")?;
        ensure!(
            self.state
                .profiles
                .iter()
                .any(|p| p.id == plan.target && p.base_id.as_deref() == Some(&plan.current.base)),
            "Le profil de l’aperçu n’existe plus."
        );
        let base = &self.state.bases[&plan.current.base];
        detect::ensure_closed()?;
        ensure!(
            self.current_marker(base)? == plan.current.marker,
            "La version du jeu a changé depuis l’aperçu."
        );
        let root = &self.installation(&base.installation)?.root;
        let now = self.root_files(root, None)?;
        let fingerprint: BTreeMap<_, _> = now
            .into_iter()
            .filter(|(name, _)| {
                plan.watch_all || plan.watched.contains(name) || mod_candidate(base.game, name)
            })
            .collect();
        ensure!(
            fingerprint == plan.fingerprint,
            "L’installation a changé depuis l’aperçu. Recommencez avant de restaurer."
        );
        let mut next = self.state.clone();
        if !plan.steps.is_empty() {
            let base = &next.bases[&plan.current.base];
            let root = self.installation(&base.installation)?.root.clone();
            Self::add_capture(&mut next, plan.current, root, "Avant restauration");
        }
        let changed: BTreeSet<_> = plan
            .steps
            .iter()
            .filter_map(|step| self.resolve(&step.destination).ok())
            .collect();
        next.managed.retain(|_, entry| {
            self.resolve(&entry.destination)
                .is_ok_and(|path| !changed.iter().any(|p| paths::equivalent(p, &path)))
        });
        if next.managed.is_empty() {
            next.active = None;
        }
        if let Some(image) = plan.update_image {
            next.saved.insert(plan.target.clone(), image);
            next.profiles
                .iter_mut()
                .find(|p| p.id == plan.target)
                .context("Profil introuvable.")?
                .kind = ProfileKind::Destination;
        }
        next.selected = Some(plan.target);
        if !plan.steps.is_empty() {
            next.undo_context = None;
            next.undo = plan.steps.clone();
        }
        self.execute(plan.steps, next)
    }
}

impl Engine {
    pub fn create_desktop_profile(&mut self, name: &str, folder: &Path) -> Result<()> {
        if let Some(base) = self.discover_folder_base(folder)? {
            self.create_mod_profile(name, &base)?;
        } else {
            self.edit_profile(None, name, Some(folder), false)?;
        }
        Ok(())
    }

    pub fn create_mod_profile(&mut self, name: &str, base_id: &str) -> Result<String> {
        self.ready()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control),
            "Nom de profil invalide."
        );
        ensure!(
            !self
                .state
                .profiles
                .iter()
                .any(|p| p.name.to_lowercase() == name.to_lowercase()),
            "Ce nom existe déjà."
        );
        let base = self
            .state
            .bases
            .get(base_id)
            .context("Installation Vanilla inconnue.")?;
        self.check_base_version(base)?;
        let root = self.installation(&base.installation)?.root.clone();
        let id = Uuid::new_v4().to_string();
        let mut next = self.state.clone();
        next.profiles.push(Profile {
            id: id.clone(),
            name: name.into(),
            entries: vec![],
            kind: ProfileKind::Destination,
            base_id: Some(base_id.into()),
            folder: Some(root),
        });
        next.saved.insert(
            id.clone(),
            Captured {
                base: base_id.into(),
                files: BTreeMap::new(),
                removed: BTreeSet::new(),
                partial: false,
                complete: false,
                marker: self.current_marker(base)?,
            },
        );
        next.selected = Some(id.clone());
        self.save(next)?;
        Ok(id)
    }

    pub fn install_desktop(
        &mut self,
        id: &str,
        replace: bool,
        updating: bool,
    ) -> Result<crate::desktop::ValueResult> {
        self.ready()?;
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        if profile.base_id.is_none() {
            return self.install_direct(id, replace);
        }
        ensure!(
            profile.kind != ProfileKind::Base,
            "Vanilla est protégée. Créez un profil de mods."
        );
        let existing = self
            .state
            .saved
            .get(id)
            .context("Configuration du profil absente.")?;
        ensure!(
            updating || (existing.files.is_empty() && existing.removed.is_empty()),
            "Choisissez Mettre à jour dans ce profil pour modifier sa configuration."
        );
        if replace {
            let plan = self
                .base_plan
                .as_ref()
                .filter(|p| p.target == id && p.update_image.is_some())
                .context("L’aperçu d’installation a expiré.")?;
            let token = plan.token.clone();
            let installed = plan.steps.iter().filter(|s| s.after.is_some()).count();
            self.commit_configuration(&token)?;
            self.cancel_import();
            return Ok(crate::desktop::ValueResult {
                conflicts: vec![],
                installed,
                duplicates: 0,
            });
        }
        let base_id = self.base_for_profile(id)?;
        let base = self
            .state
            .bases
            .get(&base_id)
            .context("Vanilla inconnue.")?;
        self.check_base_version(base)?;
        let reference = base.reference.as_ref().unwrap();
        if let Some(marker) = &existing.marker {
            ensure!(
                self.current_marker(base)?.as_ref() == Some(marker),
                "Ce profil a été sauvegardé pour une autre version du jeu."
            );
        }
        let mut image = existing.clone();
        if image.complete {
            image.removed = reference
                .files
                .keys()
                .filter(|name| !image.files.contains_key(*name))
                .cloned()
                .collect();
            image
                .files
                .retain(|name, hash| reference.files.get(name) != Some(hash));
            image.partial = false;
            image.complete = false;
        }
        ensure!(!image.partial,"Cette ancienne sauvegarde partielle doit être reprise depuis l’état actuel après préparation de Vanilla.");
        let draft = self
            .draft
            .as_ref()
            .context("Déposez vos fichiers à nouveau.")?;
        let mut seen = BTreeSet::new();
        let mut claims = BTreeSet::new();
        let mut duplicates = 0;
        for file in &draft.candidates {
            let extension = file.name.rsplit('.').next().unwrap_or("").to_lowercase();
            ensure!(
                !matches!(extension.as_str(), "rar" | "7z" | "oiv"),
                "Format non pris en charge : {}",
                file.name
            );
            if let Some(game) = file.rule.game {
                ensure!(
                    game == base.game,
                    "Ce pack ne correspond pas au jeu choisi."
                );
            }
            if base.game == Game::FiveM {
                detect::supports_client_mods(self.installation(&base.installation)?)?;
            }
            for claim in &file.rule.claims {
                ensure!(
                    claims.insert(claim.clone()),
                    "Deux fichiers déclarent la même ressource dans cet import."
                );
            }
            let relative = if base.game == Game::FiveM && file.rule.game == Some(Game::FiveM) {
                paths::relative(
                    file.rule
                        .destination
                        .as_deref()
                        .context("Destination client inconnue.")?,
                )?
            } else {
                paths::relative(&file.name)?
            };
            #[cfg(windows)]
            let relative = relative.to_lowercase();
            ensure!(!personal(&relative),"Ce fichier personnel ou exécutable protégé ne peut pas faire partie d’un profil : {relative}");
            ensure!(
                seen.insert(relative.to_lowercase()),
                "Plusieurs fichiers ciblent {relative}."
            );
            let hash = self.store_file(&file.path)?;
            if image.files.get(&relative) == Some(&hash)
                || (image.files.get(&relative).is_none()
                    && reference.files.get(&relative) == Some(&hash))
            {
                duplicates += 1;
            }
            if reference.files.get(&relative) == Some(&hash) {
                image.files.remove(&relative);
            } else {
                image.files.insert(relative.clone(), hash);
            }
            image.removed.remove(&relative);
        }
        let mut owned = BTreeMap::new();
        for (relative, hash) in &image.files {
            if !relative.to_lowercase().ends_with(".rpf") {
                continue;
            }
            let rule = crate::catalog::inspect(relative, &self.verified_blob(hash)?)?;
            for claim in rule.claims {
                ensure!(
                    owned.insert(claim, relative).is_none(),
                    "Deux packs de ce profil déclarent une même ressource."
                );
            }
        }
        let preview = self.preview_configuration_image(id, Some(image))?;
        let plan = self.base_plan.as_ref().unwrap();
        let conflicts: Vec<_> = plan
            .steps
            .iter()
            .filter(|step| step.before.is_some())
            .map(|step| step.destination.relative.clone())
            .collect();
        if !conflicts.is_empty() {
            return Ok(crate::desktop::ValueResult {
                conflicts,
                installed: 0,
                duplicates,
            });
        }
        let installed = plan.steps.iter().filter(|s| s.after.is_some()).count();
        self.commit_configuration(&preview.token)?;
        self.cancel_import();
        Ok(crate::desktop::ValueResult {
            conflicts: vec![],
            installed,
            duplicates,
        })
    }
}
