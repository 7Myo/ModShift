use crate::*;
use walkdir::WalkDir;

pub(crate) const KIND: &str = "Pack Citizen";

// Only discover known overrides in an unmanaged installation. In particular,
// a client update must never turn arbitrary new XML or DAT files into mods.
fn known_override(path: &str) -> bool {
    if path.starts_with("citizen/common/shaders/db/") {
        return path.ends_with(".sps");
    }
    let Some(name) = path.strip_prefix("citizen/common/data/") else {
        return false;
    };
    (name.starts_with("timecycle/") && name.ends_with(".xml"))
        || (name.starts_with("effects/") && (name.ends_with(".dat") || name.ends_with(".xml")))
        || matches!(
            name,
            "visualsettings.dat"
                | "levels/gta5/weather.xml"
                | "clouds.xml"
                | "cloudkeyframes.xml"
                | "watertune.xml"
                | "tcinstbox_types.meta"
                | "grasslodsettings.xml"
                | "grassshadowlodsettings.xml"
                | "materials/procedural.meta"
                | "terraintessellation.xml"
                | "hbaosettings.xml"
                | "hdao2settings.xml"
                | "cpqsmix_ssaosettings.xml"
                | "branchbend_maxshadersetting.xml"
                | "branchbend_windsettings.xml"
        )
}

#[derive(Default)]
pub(crate) struct Citizen {
    pub files: BTreeMap<String, Entry>,
    pub targets: BTreeSet<String>,
}

impl Citizen {
    pub fn fingerprint(&self) -> BTreeMap<String, String> {
        self.files
            .iter()
            .map(|(key, e)| (key.clone(), e.blob.clone()))
            .collect()
    }

    pub fn backup(&self, engine: &Engine) -> Result<Option<Profile>> {
        if self.files.is_empty() {
            return Ok(None);
        }
        let target = self
            .targets
            .first()
            .context("Installation Citizen absente.")?;
        let root = &engine.installation(target)?.root;
        for p in &engine.state.profiles {
            if p.kind == ProfileKind::Package
                && p.entries.len() == self.files.len()
                && p.entries.iter().all(|e| {
                    e.kind == KIND
                        && e.destination
                            .as_ref()
                            .and_then(|d| self.files.get(&d.key()))
                            .is_some_and(|old| old.blob == e.blob)
                })
            {
                return Ok(Some(p.clone()));
            }
        }
        let mut name = "Citizen · Sauvegarde 1".to_owned();
        for i in 2.. {
            if !engine
                .state
                .profiles
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&name))
            {
                break;
            }
            name = format!("Citizen · Sauvegarde {i}");
        }
        Ok(Some(Profile {
            id: Uuid::new_v4().to_string(),
            name,
            kind: ProfileKind::Package,
            folder: Some(root.clone()),
            base_id: None,
            entries: self.files.values().cloned().collect(),
        }))
    }
}

impl Engine {
    pub(crate) fn current_citizen(&self, id: &str) -> Result<Citizen> {
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        let mut snapshot = Citizen::default();
        for entry in &profile.entries {
            if entry.kind != KIND {
                continue;
            }
            let d = entry
                .destination
                .as_ref()
                .context("Destination Citizen absente.")?;
            ensure!(
                import::citizen_asset(&d.relative.to_ascii_lowercase()),
                "Destination Citizen invalide."
            );
            snapshot.targets.insert(d.installation.clone());
        }
        let Some(target) = snapshot.targets.first() else {
            return Ok(snapshot);
        };
        ensure!(
            snapshot.targets.len() == 1,
            "Plusieurs installations Citizen dans le même profil."
        );
        let client = self.installation(target)?;
        ensure!(client.game == Game::FiveM, "Client FiveM requis.");
        detect::supports_client_mods(client)?;
        let mut included = BTreeSet::new();
        for dest in profile
            .entries
            .iter()
            .filter_map(|e| e.destination.as_ref())
            .chain(self.state.managed.values().map(|m| &m.destination))
        {
            if dest.installation == *target {
                included.insert(dest.key());
            } else if dest.relative.to_ascii_lowercase().starts_with("citizen/") {
                ensure!(
                    !paths::equivalent(&self.installation(&dest.installation)?.root, &client.root),
                    "Deux identifiants ciblent le même dossier Citizen."
                );
            }
        }
        let mut bytes = 0u64;
        for folder in [
            "citizen/common/data",
            "citizen/common/shaders/db",
            "citizen/platform/data",
            "citizen/platform/textures",
        ] {
            let path = paths::target(&client.root, folder)?;
            if !path.try_exists()? {
                continue;
            }
            for item in WalkDir::new(path).follow_links(false) {
                let item = item?;
                let meta = fs::symlink_metadata(item.path())?;
                paths::require_plain(&meta, item.path())?;
                if meta.is_dir() {
                    continue;
                }
                let relative = paths::relative(
                    item.path()
                        .strip_prefix(&client.root)?
                        .to_str()
                        .context("Chemin Citizen non Unicode.")?,
                )?;
                let lower = relative.to_ascii_lowercase();
                let dest = Destination {
                    installation: target.clone(),
                    relative,
                };
                if !import::citizen_asset(&lower)
                    || !(included.contains(&dest.key()) || known_override(&lower))
                {
                    continue;
                }
                bytes = bytes
                    .checked_add(meta.len())
                    .context("Taille Citizen invalide.")?;
                ensure!(
                    meta.is_file() && bytes <= import::MAX_BYTES && snapshot.files.len() < 6000,
                    "Sauvegarde Citizen trop volumineuse."
                );
                let file = self.resolve(&dest)?;
                let blob = paths::hash(&file)?.context("Fichier Citizen disparu.")?;
                if !self.blob(&blob)?.try_exists()? {
                    ensure!(
                        self.store_file(&file)? == blob,
                        "Le fichier Citizen a changé pendant sa copie."
                    );
                }
                self.verified_blob(&blob)?;
                let entry = Entry {
                    id: Uuid::new_v4().to_string(),
                    source: "Citizen".into(),
                    name: dest.relative.clone(),
                    kind: KIND.into(),
                    bytes: meta.len(),
                    destination: Some(dest.clone()),
                    blob,
                    expected_original: None,
                    claims: vec![],
                };
                ensure!(
                    snapshot.files.insert(dest.key(), entry).is_none(),
                    "Deux chemins Citizen identiques."
                );
            }
        }
        Ok(snapshot)
    }
}
