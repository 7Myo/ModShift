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
                folder: None,
            }
        };
        if duplicate {
            profile.id = Uuid::new_v4().to_string();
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
        let mut next = self.state.clone();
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
        let folder = self.profile_folder(id)?;
        let draft = self
            .draft
            .as_ref()
            .context("Déposez à nouveau vos fichiers.")?;
        let installation = format!("folder-{id}");
        let mut seen = BTreeSet::new();
        let mut conflicts = vec![];
        let mut steps = vec![];
        let mut duplicates = 0;
        let mut fingerprint = Vec::new();
        for file in &draft.candidates {
            let relative = paths::relative(&file.name)?;
            ensure!(
                seen.insert(relative.to_lowercase()),
                "Plusieurs fichiers ciblent {relative}."
            );
            let path = paths::target(&folder, &relative)?;
            ensure!(!self.state.managed.values().any(|m| self.resolve(&m.destination).is_ok_and(|p| paths::equivalent(&p, &path))), "Ce fichier est géré par un ancien profil : restaurez Vanilla avec la version précédente avant de le remplacer.");
            let before = paths::hash(&path)?;
            fingerprint.push((path.clone(), before.clone()));
            let after = self.store_file(&file.path)?;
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
        let existing = next
            .installations
            .iter_mut()
            .find(|i| i.id == installation)
            .unwrap();
        if !paths::equivalent(&existing.root, &folder) {
            ensure!(
                next.undo.is_empty(),
                "Annulez la dernière installation avant de changer de destination."
            );
            existing.root = folder;
        }
        self.save(next.clone())?;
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
        self.execute(steps, next)
    }
}

#[derive(Serialize)]
pub struct ValueResult {
    conflicts: Vec<String>,
    installed: usize,
    duplicates: usize,
}
