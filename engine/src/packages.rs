use crate::transaction::Step;
use crate::*;
use serde_json::{json, Value};
use std::io::Write;

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct ActivationContext {
    pub managed: BTreeMap<String, Managed>,
    pub active: Option<String>,
}

pub(crate) struct PackagePlan {
    token: String,
    profile: String,
    steps: Vec<Step>,
    citizen_files: BTreeMap<String, String>,
}

impl Engine {
    pub fn save_package(
        &mut self,
        id: Option<&str>,
        name: &str,
        installation: &str,
    ) -> Result<String> {
        self.ready()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control),
            "Saisissez un nom de profil de 1 à 64 caractères."
        );
        ensure!(
            !self
                .state
                .profiles
                .iter()
                .any(|p| Some(p.id.as_str()) != id && p.name.eq_ignore_ascii_case(name)),
            "Ce nom existe déjà."
        );
        if let Some(id) = id {
            ensure!(
                self.state.profiles.iter().any(|p| p.id == id
                    && matches!(p.kind, ProfileKind::Package | ProfileKind::Destination)),
                "Ce profil ne peut pas être modifié comme un pack."
            );
        }
        let draft = self
            .draft
            .as_ref()
            .context("Ajoutez les fichiers du profil.")?;
        let mut entries = Vec::new();
        let mut destinations = BTreeSet::new();
        let mut claims = BTreeSet::new();
        for file in &draft.candidates {
            if crate::compat::documentation(&file.name) {
                entries.push(Entry {
                    id: Uuid::new_v4().to_string(),
                    source: file.source.clone(),
                    name: file.name.clone(),
                    kind: "Documentation non installée".into(),
                    bytes: file.bytes,
                    destination: None,
                    blob: self.store_file(&file.path)?,
                    expected_original: None,
                    claims: vec![],
                });
                continue;
            }
            let route = self.route_file(file, installation)?;
            let target = self.installation(&route.installation)?;
            detect::supports_client_mods(target)?;
            let relative = route.relative;
            let relative = paths::relative(&relative)?;
            ensure!(
                destinations.insert(format!(
                    "{}:{}",
                    route.installation,
                    relative.to_lowercase()
                )),
                "Plusieurs fichiers ciblent {relative}."
            );
            for claim in &file.rule.claims {
                ensure!(
                    claims.insert(claim.clone()),
                    "Plusieurs packs modifient une même ressource."
                );
            }
            let destination = Destination {
                installation: route.installation.clone(),
                relative,
            };
            let path = self.resolve(&destination)?;
            let current = paths::hash(&path)?;
            let original = self
                .state
                .managed
                .get(&destination.key())
                .map(|m| m.original.clone())
                .unwrap_or(current);
            if file.rule.kind == "Archive RPF" {
                ensure!(
                    original.is_some(),
                    "RPF original introuvable : {}",
                    path.display()
                );
            }
            entries.push(Entry {
                id: Uuid::new_v4().to_string(),
                source: file.source.clone(),
                name: file.name.clone(),
                kind: if file.rule.kind == "Image PNG" {
                    "Calque ReShade".into()
                } else {
                    file.rule.kind.into()
                },
                bytes: file.bytes,
                destination: Some(destination),
                blob: self.store_file(&file.path)?,
                expected_original: original,
                claims: file.rule.claims.clone(),
            });
            for (relative, bytes) in route.extra {
                let dest = Destination {
                    installation: route.installation.clone(),
                    relative,
                };
                ensure!(
                    destinations.insert(dest.key()),
                    "Plusieurs calques ciblent le même préréglage."
                );
                let mut temp = NamedTempFile::new_in(self.data.join("drafts"))?;
                temp.write_all(&bytes)?;
                let before = paths::hash(&self.resolve(&dest)?)?;
                entries.push(Entry {
                    id: Uuid::new_v4().to_string(),
                    source: "modshift:generated".into(),
                    name: dest.relative.clone(),
                    kind: "Composant ReShade".into(),
                    bytes: bytes.len() as u64,
                    blob: self.store_file(temp.path())?,
                    expected_original: self
                        .state
                        .managed
                        .get(&dest.key())
                        .map(|m| m.original.clone())
                        .unwrap_or(before),
                    destination: Some(dest),
                    claims: vec![],
                });
            }
        }
        ensure!(
            entries.iter().any(|e| e.destination.is_some()),
            "Aucun fichier installable dans cette sélection."
        );
        let id = id
            .map(str::to_owned)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let root = self
            .installation(
                &entries
                    .iter()
                    .find_map(|e| e.destination.as_ref())
                    .unwrap()
                    .installation,
            )?
            .root
            .clone();
        let mut next = self.state.clone();
        next.profiles.retain(|p| p.id != id);
        next.profiles.push(Profile {
            id: id.clone(),
            name: name.into(),
            entries,
            kind: ProfileKind::Package,
            base_id: None,
            folder: Some(root),
        });
        next.selected = Some(id.clone());
        self.save(next)?;
        self.cancel_import();
        Ok(id)
    }

    pub fn package_sources(&mut self, id: &str) -> Result<Vec<PathBuf>> {
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| {
                p.id == id && matches!(p.kind, ProfileKind::Package | ProfileKind::Destination)
            })
            .context("Pack introuvable.")?;
        let temp = tempfile::tempdir_in(paths::target(&self.data, "drafts")?)?;
        let root = temp.path();
        let export = paths::target(root, "Fichiers enregistrés")?;
        fs::create_dir(&export)?;
        for entry in &profile.entries {
            if entry.source == "modshift:generated" {
                continue;
            }
            let Some(dest) = entry.destination.as_ref() else {
                let basename = entry.name.rsplit('/').next().unwrap_or(&entry.name);
                let path =
                    paths::target(&export, &format!("Documentation/{}/{basename}", entry.id))?;
                fs::create_dir_all(path.parent().unwrap())?;
                fs::copy(self.verified_blob(&entry.blob)?, path)?;
                continue;
            };
            let game = format!("{:?}", self.installation(&dest.installation)?.game);
            let path = paths::target(&export, &format!("{game}/{}", dest.relative))?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(self.verified_blob(&entry.blob)?, &path)?;
        }
        let files = vec![export];
        self.editing_sources = Some(temp);
        Ok(files)
    }

    fn check_package_neighbors(&self, id: &str) -> Result<()> {
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        let paths: BTreeSet<_> = profile
            .entries
            .iter()
            .filter_map(|e| e.destination.as_ref())
            .map(|d| self.resolve(d))
            .collect::<Result<_>>()?;
        let managed: BTreeSet<_> = self
            .state
            .managed
            .values()
            .map(|m| self.resolve(&m.destination))
            .collect::<Result<_>>()?;
        let claims: BTreeSet<_> = profile
            .entries
            .iter()
            .flat_map(|e| e.claims.iter())
            .collect();
        if claims.is_empty() {
            return Ok(());
        }
        let parents: BTreeSet<_> = paths
            .iter()
            .filter_map(|p| p.parent().map(Path::to_owned))
            .collect();
        for parent in parents {
            if !parent.exists() {
                continue;
            }
            for (index, entry) in fs::read_dir(&parent)?.enumerate() {
                ensure!(index < 6000, "Trop de fichiers voisins à analyser.");
                let file = entry?.path();
                if paths
                    .iter()
                    .chain(managed.iter())
                    .any(|p| paths::equivalent(p, &file))
                {
                    continue;
                }
                let metadata = fs::symlink_metadata(&file)?;
                ensure!(
                    !paths::is_link(&metadata),
                    "Lien refusé parmi les packs voisins."
                );
                if !metadata.is_file()
                    || !file
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("rpf"))
                {
                    continue;
                }
                let rule = catalog::inspect(&file.file_name().unwrap().to_string_lossy(), &file)?;
                ensure!(
                    !rule.claims.iter().any(|c| claims.contains(c)),
                    "Un pack extérieur au profil modifie déjà ces ressources : {}",
                    file.display()
                );
            }
        }
        Ok(())
    }

    pub fn preview_package(&mut self, id: &str) -> Result<Value> {
        self.ready()?;
        detect::ensure_closed()?;
        self.package_plan = None;
        ensure!(
            self.state
                .profiles
                .iter()
                .any(|p| p.id == id
                    && matches!(p.kind, ProfileKind::Package | ProfileKind::Destination)),
            "Pack introuvable."
        );
        self.check_package_neighbors(id)?;
        let citizen = self.current_citizen(id)?;
        let (steps, _) = self.plan_with_citizen(Some(id), &citizen)?;
        let backup = citizen.backup(self)?.map(|p| p.name);
        let citizen_only = !citizen.targets.is_empty()
            && steps.iter().all(|s| {
                citizen.targets.contains(&s.destination.installation)
                    && import::citizen_asset(&s.destination.relative.to_ascii_lowercase())
            });
        let token = Uuid::new_v4().to_string();
        let mut changes = Vec::new();
        for step in &steps {
            let installation = self.installation(&step.destination.installation)?;
            let game = match installation.game {
                Game::FiveM => "FiveM",
                Game::Legacy => "GTA V Legacy",
                Game::Enhanced => "GTA V Enhanced",
            };
            let action = if step.after.is_none() {
                "remove"
            } else if step.before.is_some() {
                "replace"
            } else {
                "add"
            };
            changes.push(json!({
                "game": game, "root": installation.root,
                "path": step.destination.relative, "action": action,
                "managed": self.state.managed.contains_key(&step.destination.key())
            }));
        }
        self.package_plan = Some(PackagePlan {
            token: token.clone(),
            profile: id.into(),
            citizen_files: citizen.fingerprint(),
            steps,
        });
        Ok(
            json!({"token":token,"changes":changes,"citizen_backup":backup,"citizen_only":citizen_only}),
        )
    }

    pub fn apply_package(&mut self, token: &str) -> Result<()> {
        self.ready()?;
        let plan = self
            .package_plan
            .take()
            .filter(|p| p.token == token)
            .context("L’aperçu a expiré.")?;
        self.check_package_neighbors(&plan.profile)?;
        detect::ensure_closed()?;
        let citizen = self.current_citizen(&plan.profile)?;
        ensure!(
            plan.citizen_files == citizen.fingerprint(),
            "Le contenu de Citizen a changé depuis l’aperçu."
        );
        let (steps, managed) = self.plan_with_citizen(Some(&plan.profile), &citizen)?;
        ensure!(
            serde_json::to_value(&steps)? == serde_json::to_value(&plan.steps)?,
            "Les fichiers ont changé depuis l’aperçu."
        );
        // Persist the restore point before the journal or any game writes.
        if let Some(backup) = citizen.backup(self)? {
            if !self.state.profiles.iter().any(|p| p.id == backup.id) {
                let mut saved = self.state.clone();
                saved.profiles.insert(0, backup);
                self.save(saved)?;
            }
        }
        let mut next = self.state.clone();
        if !steps.is_empty() {
            next.undo_context = Some(ActivationContext {
                managed: next.managed.clone(),
                active: next.active.clone(),
            });
            next.undo = steps.clone();
        }
        next.managed = managed;
        next.active = Some(plan.profile.clone());
        next.selected = Some(plan.profile);
        self.execute(steps, next)
    }
}
