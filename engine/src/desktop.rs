use crate::*;
use transaction::Step;

impl Engine {
    pub(crate) fn validate_catalog(&self) -> Result<()> {
        let mut ids = BTreeSet::new();
        for installation in &self.state.installations {
            ensure!(
                ids.insert(&installation.id),
                "Identifiants de destination dupliqués dans le catalogue."
            );
            ensure!(
                installation.root.is_absolute() && !paths::overlap(&installation.root, &self.data),
                "Destination du catalogue invalide."
            );
        }
        let mut profiles = BTreeSet::new();
        for profile in &self.state.profiles {
            ensure!(
                profiles.insert(&profile.id),
                "Identifiants de profil dupliqués dans le catalogue."
            );
        }
        if let Some(journal) = &self.state.journal {
            ensure!(
                journal.attempted <= journal.steps.len() && journal.steps.len() <= 40_000,
                "Journal de récupération incohérent. Sauvegardes conservées."
            );
            ensure!(
                !journal.id.is_empty()
                    && journal.id.len() <= 128
                    && journal
                        .id
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
                "Identifiant du journal invalide."
            );
        }
        for step in self
            .state
            .undo
            .iter()
            .chain(self.state.journal.iter().flat_map(|j| &j.steps))
        {
            paths::relative(&step.destination.relative)?;
            self.installation(&step.destination.installation)?;
            for digest in [&step.before, &step.after].into_iter().flatten() {
                self.blob(digest)?;
            }
        }
        for (id, base) in &self.state.bases {
            ensure!(
                self.state
                    .profiles
                    .iter()
                    .any(|p| &p.id == id && p.kind == ProfileKind::Base),
                "Profil Vanilla incohérent."
            );
            self.installation(&base.installation)?;
            if let Some(reference) = &base.reference {
                ensure!(
                    reference.root.is_absolute() && !paths::overlap(&reference.root, &self.data),
                    "Référence invalide."
                );
                for (relative, hash) in &reference.files {
                    paths::relative(relative)?;
                    self.blob(hash)?;
                }
            }
        }
        for image in self.state.saved.values() {
            ensure!(
                self.state.bases.contains_key(&image.base),
                "Sauvegarde sans installation associée."
            );
            for (relative, hash) in &image.files {
                paths::relative(relative)?;
                self.blob(hash)?;
            }
            for relative in &image.removed {
                paths::relative(relative)?;
            }
        }
        Ok(())
    }

    pub fn edit_profile(
        &mut self,
        id: Option<&str>,
        name: &str,
        folder: Option<&Path>,
        duplicate: bool,
    ) -> Result<()> {
        self.ready()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control),
            "Nom de profil invalide."
        );
        let folder = folder
            .map(|p| -> Result<PathBuf> {
                let root = paths::root(p)?;
                ensure!(
                    root.is_dir() && !paths::overlap(&root, &self.data),
                    "Dossier de destination invalide."
                );
                Ok(root)
            })
            .transpose()?;
        let mut next = self.state.clone();
        let mut profile = if let Some(id) = id {
            next.profiles
                .iter()
                .find(|p| p.id == id)
                .context("Profil introuvable.")?
                .clone()
        } else {
            Profile {
                id: Uuid::new_v4().to_string(),
                name: name.into(),
                entries: vec![],
                kind: ProfileKind::Destination,
                base_id: None,
                folder: None,
            }
        };
        ensure!(
            profile.kind != ProfileKind::Base,
            "Le profil Vanilla est protégé."
        );
        if profile.kind == ProfileKind::Saved || profile.base_id.is_some() {
            ensure!(
                folder.as_ref().is_none_or(|f| profile
                    .folder
                    .as_ref()
                    .is_some_and(|p| paths::equivalent(f, p))),
                "Une sauvegarde conserve son dossier d’origine."
            );
        }
        if duplicate {
            if let Some(image) = next.saved.get(&profile.id).cloned() {
                let new_id = Uuid::new_v4().to_string();
                next.saved.insert(new_id.clone(), image);
                profile.id = new_id;
            } else {
                profile.id = Uuid::new_v4().to_string();
            }
        }
        ensure!(
            !next
                .profiles
                .iter()
                .any(|p| p.id != profile.id && p.name.to_lowercase() == name.to_lowercase()),
            "Ce nom existe déjà."
        );
        profile.name = name.into();
        if folder.is_some() {
            profile.folder = folder;
        }
        ensure!(
            profile.folder.is_some(),
            "Choisissez le dossier de destination de ce profil."
        );
        next.profiles.retain(|p| p.id != profile.id);
        next.selected = Some(profile.id.clone());
        next.profiles.push(profile);
        self.save(next)
    }

    pub fn select_profile(&mut self, id: &str) -> Result<()> {
        self.ready()?;
        ensure!(
            self.state.profiles.iter().any(|p| p.id == id),
            "Profil introuvable."
        );
        let mut next = self.state.clone();
        next.selected = Some(id.into());
        self.save(next)
    }

    pub fn delete_profile(&mut self, id: &str) -> Result<()> {
        self.ready()?;
        ensure!(
            !self
                .state
                .profiles
                .iter()
                .any(|p| p.id == id && p.kind == ProfileKind::Base),
            "Le profil Vanilla est protégé."
        );
        let mut next = self.state.clone();
        next.saved.remove(id);
        next.profiles.retain(|p| p.id != id);
        if next.selected.as_deref() == Some(id) {
            next.selected = next.profiles.first().map(|p| p.id.clone());
        }
        self.save(next)
    }

    pub fn profile_folder(&self, id: &str) -> Result<PathBuf> {
        let folder = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.folder.as_ref())
            .context("Choisissez un dossier pour ce profil.")?;
        let root = paths::root(folder)?;
        ensure!(
            root.is_dir() && !paths::overlap(&root, &self.data),
            "Le dossier du profil n’est plus un dossier accessible."
        );
        Ok(root)
    }

    pub fn install_direct(&mut self, id: &str, replace: bool) -> Result<ValueResult> {
        self.ready()?;
        ensure!(
            self.state
                .profiles
                .iter()
                .find(|p| p.id == id)
                .is_some_and(|p| p.kind == ProfileKind::Destination),
            "Créez un profil de mods pour importer des fichiers."
        );
        let folder = self.profile_folder(id)?;
        let draft = self
            .draft
            .as_ref()
            .context("Déposez à nouveau vos fichiers.")?;
        for file in &draft.candidates {
            let extension = file
                .name
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            ensure!(!matches!(extension.as_str(), "rar" | "7z" | "oiv"), "Format non pris en charge : {}. Décompressez le pack ou utilisez son outil dédié avant l’import.", file.name);
        }
        let detected = detect::validate(&folder)
            .or_else(|error| {
                if folder
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("mods"))
                {
                    detect::validate(folder.parent().context("Dossier parent absent.")?)
                } else {
                    Err(error)
                }
            })
            .ok()
            .map(|(game, root)| Installation {
                id: String::new(),
                game,
                root,
            });
        let client = detected.as_ref().filter(|i| i.game == Game::FiveM);
        if let Some(client) = client {
            detect::supports_client_mods(client)?;
        }
        let mut claimed = BTreeMap::new();
        for file in &draft.candidates {
            if let Some(game) = file.rule.game {
                ensure!(
                    detected.as_ref().is_none_or(|i| i.game == game),
                    "Ce pack client FiveM ne correspond pas au dossier de jeu choisi."
                );
            }
            for claim in &file.rule.claims {
                ensure!(claimed.insert(claim.clone(), file.name.clone()).is_none(), "Deux packs de cet import déclarent la même ressource : {}. Installez un seul pack à la fois.", file.name);
            }
        }
        let direct_relative = |file: &crate::import::Candidate| -> Result<String> {
            if client.is_some_and(|i| paths::equivalent(&i.root, &folder))
                && file.rule.game == Some(Game::FiveM)
            {
                paths::relative(
                    file.rule
                        .destination
                        .as_deref()
                        .context("Destination du pack client absente.")?,
                )
            } else {
                paths::relative(&file.name)
            }
        };
        let incoming_paths: BTreeSet<_> = draft
            .candidates
            .iter()
            .map(|file| paths::target(&folder, &direct_relative(file)?))
            .collect::<Result<_>>()?;
        let parents: BTreeSet<_> = draft
            .candidates
            .iter()
            .filter(|file| !file.rule.claims.is_empty())
            .map(|file| -> Result<PathBuf> {
                Ok(paths::target(&folder, &direct_relative(file)?)?
                    .parent()
                    .context("Dossier parent absent.")?
                    .to_owned())
            })
            .collect::<Result<_>>()?;
        for parent in parents {
            if !parent.exists() {
                continue;
            }
            let mut scanned = 0;
            for entry in fs::read_dir(parent)? {
                let entry = entry?;
                scanned += 1;
                ensure!(
                    scanned <= 6000,
                    "Trop de fichiers pour vérifier les conflits de packs."
                );
                let path = entry.path();
                if incoming_paths
                    .iter()
                    .any(|incoming| paths::equivalent(incoming, &path))
                    || !path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("rpf"))
                {
                    continue;
                }
                let metadata = fs::symlink_metadata(&path)?;
                paths::require_plain(&metadata, &path)?;
                if metadata.is_dir() {
                    continue;
                }
                ensure!(
                    metadata.is_file(),
                    "Type de fichier refusé pour un pack : {}",
                    path.display()
                );
                let existing = crate::catalog::inspect(
                    entry
                        .file_name()
                        .to_str()
                        .context("Nom de pack invalide.")?,
                    &path,
                )?;
                ensure!(!existing.claims.iter().any(|claim| claimed.contains_key(claim)), "Un pack installé déclare déjà cette ressource : {}. Retirez le pack en conflit ou annulez sa dernière installation.", path.display());
            }
        }
        let prefix = format!("folder-{id}");
        let installation = self
            .state
            .installations
            .iter()
            .find(|i| {
                (i.id == prefix || i.id.starts_with(&format!("{prefix}-")))
                    && paths::equivalent(&i.root, &folder)
            })
            .map(|i| i.id.clone())
            .unwrap_or_else(|| format!("{prefix}-{}", Uuid::new_v4().simple()));
        let mut seen = BTreeSet::new();
        let mut conflicts = vec![];
        let mut steps = vec![];
        let mut duplicates = 0;
        let mut fingerprint = Vec::new();
        let mut imported_entries = Vec::new();
        for file in &draft.candidates {
            let relative = direct_relative(file)?;
            ensure!(
                seen.insert(relative.to_lowercase()),
                "Plusieurs fichiers ciblent {relative}."
            );
            let path = paths::target(&folder, &relative)?;
            ensure!(!self.state.managed.values().any(|m| self.resolve(&m.destination).is_ok_and(|p| paths::equivalent(&p, &path))), "Ce fichier est géré par un ancien profil : restaurez d’abord les anciens fichiers depuis ModShift.");
            let before = paths::hash(&path)?;
            fingerprint.push((path.clone(), before.clone()));
            let after = self.store_file(&file.path)?;
            imported_entries.push(Entry {
                id: Uuid::new_v4().to_string(),
                source: file.source.clone(),
                name: file.name.clone(),
                kind: file.rule.kind.into(),
                bytes: file.bytes,
                destination: Some(Destination {
                    installation: installation.clone(),
                    relative: relative.clone(),
                }),
                blob: after.clone(),
                expected_original: before.clone(),
                claims: file.rule.claims.clone(),
            });
            if before.as_ref() == Some(&after) {
                duplicates += 1;
                continue;
            }
            if before.is_some() {
                conflicts.push(relative.clone());
            }
            if let Some(expected) = &before {
                ensure!(&self.store_file(&path)? == expected,
                    "Le fichier a changé pendant sa sauvegarde : {}. Déposez à nouveau vos fichiers.", path.display());
            }
            steps.push(Step {
                destination: Destination {
                    installation: installation.clone(),
                    relative,
                },
                before,
                after: Some(after),
            });
        }
        if replace {
            ensure!(self.direct_approval.as_ref() == Some(&fingerprint), "Les fichiers ont changé depuis la confirmation. Annulez puis déposez-les à nouveau.");
        }
        if !replace && !conflicts.is_empty() {
            self.direct_approval = Some(fingerprint);
            return Ok(ValueResult {
                conflicts,
                installed: 0,
                duplicates,
            });
        }
        if steps.is_empty() {
            let mut next = self.state.clone();
            if !next.installations.iter().any(|i| i.id == installation) {
                next.installations.push(Installation {
                    id: installation.clone(),
                    game: Game::Legacy,
                    root: folder.clone(),
                });
            }
            let profile = next
                .profiles
                .iter_mut()
                .find(|p| p.id == id)
                .context("Profil introuvable.")?;
            for entry in imported_entries {
                profile.entries.retain(|old| {
                    old.destination.as_ref().map(Destination::key)
                        != entry.destination.as_ref().map(Destination::key)
                });
                profile.entries.push(entry);
            }
            self.save(next)?;
            self.cancel_import();
            return Ok(ValueResult {
                conflicts: vec![],
                installed: 0,
                duplicates,
            });
        }
        let mut next = self.state.clone();
        if !next.installations.iter().any(|i| i.id == installation) {
            next.installations.push(Installation {
                id: installation.clone(),
                game: Game::Legacy,
                root: folder.clone(),
            });
        }
        self.save(next.clone())?;
        let profile = next
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        for entry in imported_entries {
            profile.entries.retain(|old| {
                old.destination.as_ref().map(Destination::key)
                    != entry.destination.as_ref().map(Destination::key)
            });
            profile.entries.push(entry);
        }
        next.undo_context = None;
        next.undo = steps.clone();
        let installed = steps.len();
        self.execute(steps, next)?;
        self.draft = None;
        Ok(ValueResult {
            conflicts: vec![],
            installed,
            duplicates,
        })
    }

    pub fn undo_direct(&mut self) -> Result<()> {
        self.ready()?;
        ensure!(
            !self.state.undo.is_empty(),
            "Aucune installation à annuler."
        );
        let steps = self
            .state
            .undo
            .iter()
            .rev()
            .map(|s| Step {
                destination: s.destination.clone(),
                before: s.after.clone(),
                after: s.before.clone(),
            })
            .collect();
        let mut next = self.state.clone();
        next.undo.clear();
        if let Some(context) = next.undo_context.take() {
            next.managed = context.managed;
            next.active = context.active;
        }
        self.execute(steps, next)
    }
}

#[derive(Serialize)]
pub struct ValueResult {
    pub(crate) conflicts: Vec<String>,
    pub(crate) installed: usize,
    pub(crate) duplicates: usize,
}
