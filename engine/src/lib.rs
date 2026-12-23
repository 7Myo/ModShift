mod baseline;
mod cache;
mod catalog;
mod citizen;
mod clean;
mod compat;
mod desktop;
mod detect;
mod import;
mod packages;
mod paths;
mod profiles;
mod transaction;
pub mod updates;

use anyhow::{bail, ensure, Context, Result};
use catalog::manual_destination;
use import::{Candidate, Draft};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

pub use cache::{CachePreview, CacheResult};
pub use clean::{CleanPreview, Finding};
use transaction::{Journal, Managed};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Game {
    FiveM,
    Legacy,
    Enhanced,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Installation {
    pub id: String,
    pub game: Game,
    pub root: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Destination {
    pub installation: String,
    pub relative: String,
}

impl Destination {
    fn key(&self) -> String {
        format!("{}:{}", self.installation, self.relative.to_lowercase())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub source: String,
    pub name: String,
    pub kind: String,
    pub bytes: u64,
    pub destination: Option<Destination>,
    blob: String,
    expected_original: Option<String>,
    claims: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind {
    #[default]
    Destination,
    Package,
    Base,
    Saved,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub kind: ProfileKind,
    #[serde(default)]
    pub base_id: Option<String>,
    #[serde(default)]
    pub folder: Option<PathBuf>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Quarantined {
    pub id: String,
    pub destination: Destination,
    pub(crate) previous: String,
    pub(crate) replacement: Option<String>,
    pub(crate) operation: String,
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct State {
    #[serde(default)]
    undo_context: Option<packages::ActivationContext>,
    #[serde(default)]
    selected: Option<String>,
    #[serde(default)]
    bases: BTreeMap<String, baseline::BaseRecord>,
    #[serde(default)]
    saved: BTreeMap<String, baseline::Captured>,
    #[serde(default)]
    undo: Vec<transaction::Step>,
    initialized: bool,
    installations: Vec<Installation>,
    profiles: Vec<Profile>,
    managed: BTreeMap<String, Managed>,
    active: Option<String>,
    journal: Option<Journal>,
    quarantine: Vec<Quarantined>,
    last_operation: Option<String>,
}

#[derive(Serialize)]
pub struct Snapshot {
    applied_profile: Option<String>,
    profile_sizes: BTreeMap<String, usize>,
    selected: Option<String>,
    can_undo: bool,
    installations: Vec<Installation>,
    profiles: Vec<Profile>,
    active: Option<String>,
    pending: bool,
    quarantine: Vec<Quarantined>,
    last_operation: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "snake_case", tag = "mode")]
enum ImportAction {
    Keep,
    Deploy {
        installation: String,
        relative: String,
    },
}

#[derive(Clone, Deserialize)]
pub struct Selection {
    id: usize,
    #[serde(flatten)]
    action: ImportAction,
}

#[derive(Serialize)]
pub struct ImportPreview {
    warnings: Vec<String>,
    excluded: usize,
    candidates: Vec<Candidate>,
}

#[derive(Serialize)]
pub struct ImportResult {
    conflicts: Vec<String>,
    added: usize,
}

pub struct Engine {
    data: PathBuf,
    state: State,
    _lock: File,
    draft: Option<Draft>,
    direct_approval: Option<Vec<(PathBuf, Option<String>)>>,
    clean: Option<clean::CleanPlan>,
    cache_plan: Option<cache::CachePlan>,
    base_plan: Option<baseline::RestorePlan>,
    package_plan: Option<packages::PackagePlan>,
    editing_sources: Option<tempfile::TempDir>,
}

impl Engine {
    pub fn open(data: &Path) -> Result<Self> {
        fs::create_dir_all(data)?;
        let data = paths::root(data)?;
        let lock_path = paths::target(&data, "engine.lock")?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)?;
        fs2::FileExt::try_lock_exclusive(&lock)
            .context("ModShift utilise déjà ce dossier de données.")?;
        let state_file = paths::target(&data, "state.json")?;
        let mut state: State = match File::open(state_file) {
            Ok(file) => {
                let mut bytes = Vec::new();
                file.take(64 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
                ensure!(
                    bytes.len() <= 64 * 1024 * 1024,
                    "Catalogue trop volumineux. Conservez les données et contactez le support."
                );
                serde_json::from_slice(&bytes).context(
                    "Le catalogue ModShift est illisible. Conservez son dossier de données.",
                )?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => State::default(),
            Err(e) => return Err(e.into()),
        };
        if cfg!(windows) {
            for base in state.bases.values_mut() {
                if let Some(reference) = &mut base.reference {
                    reference.files = normalize_manifest(std::mem::take(&mut reference.files))?;
                }
            }
            for image in state.saved.values_mut() {
                image.files = normalize_manifest(std::mem::take(&mut image.files))?;
                image.removed = std::mem::take(&mut image.removed)
                    .into_iter()
                    .map(|name| name.to_lowercase())
                    .collect();
            }
        }
        let mut engine = Self {
            data,
            state,
            _lock: lock,
            draft: None,
            direct_approval: None,
            clean: None,
            cache_plan: None,
            base_plan: None,
            package_plan: None,
            editing_sources: None,
        };
        engine.validate_catalog()?;
        fs::create_dir_all(paths::target(&engine.data, "blobs")?)?;
        let drafts = paths::target(&engine.data, "drafts")?;
        fs::create_dir_all(&drafts)?;
        for entry in fs::read_dir(drafts)? {
            let entry = entry?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if !paths::is_link(&metadata) && metadata.is_dir() {
                fs::remove_dir_all(entry.path())?;
            }
        }
        if !engine.state.initialized {
            engine.detect()?;
        }
        Ok(engine)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            applied_profile: self
                .state
                .active
                .as_ref()
                .and_then(|id| self.state.profiles.iter().find(|p| &p.id == id))
                .filter(|p| {
                    let scoped = p.entries.iter().any(|e| e.kind == citizen::KIND)
                        && p.entries
                            .iter()
                            .filter(|e| e.destination.is_some())
                            .all(|e| e.kind == citizen::KIND);
                    let count = if scoped {
                        self.state
                            .managed
                            .values()
                            .filter(|m| {
                                import::citizen_asset(&m.destination.relative.to_ascii_lowercase())
                            })
                            .count()
                    } else {
                        self.state.managed.len()
                    };
                    p.entries.iter().filter(|e| e.destination.is_some()).count() == count
                        && p.entries
                            .iter()
                            .filter(|e| e.destination.is_some())
                            .all(|e| {
                                e.destination
                                    .as_ref()
                                    .and_then(|d| self.state.managed.get(&d.key()))
                                    .is_some_and(|m| m.current == e.blob)
                            })
                })
                .map(|p| p.id.clone()),
            profile_sizes: self
                .state
                .profiles
                .iter()
                .map(|p| {
                    (
                        p.id.clone(),
                        self.state
                            .saved
                            .get(&p.id)
                            .map(|s| s.files.len() + s.removed.len())
                            .unwrap_or(p.entries.len()),
                    )
                })
                .collect(),
            selected: self.state.selected.clone(),
            can_undo: !self.state.undo.is_empty(),
            installations: self.state.installations.clone(),
            profiles: self.state.profiles.clone(),
            active: if self.state.journal.is_none() {
                self.state.active.clone()
            } else {
                None
            },
            pending: self.state.journal.is_some(),
            quarantine: self.state.quarantine.clone(),
            last_operation: self.state.last_operation.clone(),
        }
    }

    fn save(&mut self, state: State) -> Result<()> {
        let path = paths::target(&self.data, "state.json")?;
        let mut file = NamedTempFile::new_in(&self.data)?;
        serde_json::to_writer(&mut file, &state)?;
        ensure!(file.as_file().metadata()?.len()<=64*1024*1024,"Catalogue trop volumineux. Supprimez des profils inutiles avant d’enregistrer d’autres configurations.");
        file.as_file().sync_all()?;
        file.persist(path).map_err(|e| e.error)?;
        self.state = state;
        Ok(())
    }

    fn ready(&self) -> Result<()> {
        ensure!(
            self.state.journal.is_none(),
            "Une opération doit être récupérée avant de continuer."
        );
        Ok(())
    }

    pub fn detect(&mut self) -> Result<()> {
        self.ready()?;
        let mut next = self.state.clone();
        next.initialized = true;
        for found in detect::discover() {
            if !paths::overlap(&self.data, &found.root)
                && !next
                    .installations
                    .iter()
                    .any(|i| paths::overlap(&i.root, &found.root))
            {
                next.installations.push(found);
            }
        }
        self.save(next)
    }

    pub fn set_installation(&mut self, id: Option<&str>, path: &Path) -> Result<()> {
        self.ready()?;
        let (game, root) = detect::validate(path)?;
        ensure!(
            !paths::overlap(&self.data, &root),
            "Choisissez un dossier distinct des données ModShift."
        );
        if self
            .state
            .installations
            .iter()
            .any(|i| id == Some(&i.id) && paths::equivalent(&i.root, &root))
        {
            return Ok(());
        }
        ensure!(
            !self
                .state
                .installations
                .iter()
                .any(|i| paths::overlap(&i.root, &root)),
            "Ce dossier chevauche une installation déjà déclarée."
        );
        let mut next = self.state.clone();
        if let Some(id) = id {
            ensure!(
                !next
                    .undo
                    .iter()
                    .any(|step| step.destination.installation == id),
                "Ce chemin est nécessaire à l’annulation de la dernière installation."
            );
            ensure!(
                !next
                    .managed
                    .values()
                    .any(|m| m.destination.installation == id),
                "Restaurez Vanilla avant de modifier ce chemin."
            );
            ensure!(!next.quarantine.iter().any(|q| q.destination.installation == id),
                "Restaurez la quarantaine de cette installation, ou ajoutez le nouveau chemin séparément.");
            let existing = next
                .installations
                .iter_mut()
                .find(|i| i.id == id)
                .context("Installation inconnue.")?;
            ensure!(
                existing.game == game,
                "Le nouveau dossier doit correspondre au même jeu et à la même édition."
            );
            existing.root = root;
        } else {
            next.installations.push(Installation {
                id: Uuid::new_v4().to_string(),
                game,
                root,
            });
        }
        self.clean = None;
        self.save(next)
    }

    pub fn create_profile(&mut self, name: &str) -> Result<String> {
        self.ready()?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control),
            "Saisissez un nom de profil de 1 à 64 caractères."
        );
        ensure!(
            !name.eq_ignore_ascii_case("Vanilla")
                && !self
                    .state
                    .profiles
                    .iter()
                    .any(|p| p.name.to_lowercase() == name.to_lowercase()),
            "Ce nom de profil est déjà utilisé."
        );
        let mut next = self.state.clone();
        let id = Uuid::new_v4().to_string();
        next.profiles.push(Profile {
            id: id.clone(),
            name: name.into(),
            entries: Vec::new(),
            kind: ProfileKind::Destination,
            base_id: None,
            folder: None,
        });
        self.save(next)?;
        Ok(id)
    }

    fn profile_editable(&self, id: &str) -> Result<()> {
        self.ready()?;
        ensure!(
            self.state.active.as_deref() != Some(id),
            "Activez Vanilla ou un autre profil avant de modifier ce profil."
        );
        ensure!(
            self.state.profiles.iter().any(|p| p.id == id),
            "Profil introuvable."
        );
        Ok(())
    }

    pub fn remove_entry(&mut self, profile: &str, entry: &str) -> Result<()> {
        self.profile_editable(profile)?;
        let mut next = self.state.clone();
        let profile = next
            .profiles
            .iter_mut()
            .find(|p| p.id == profile)
            .context("Profil introuvable.")?;
        profile.entries.retain(|e| e.id != entry);
        self.save(next)
    }

    pub fn preview_import(&mut self, sources: &[PathBuf]) -> Result<ImportPreview> {
        self.ready()?;
        self.base_plan = None;
        self.package_plan = None;
        self.draft = None;
        self.direct_approval = None;
        ensure!(
            !sources.iter().any(|source| {
                paths::root(source).is_ok_and(|source| {
                    paths::overlap(&self.data, &source)
                        && !self
                            .editing_sources
                            .as_ref()
                            .is_some_and(|temp| source.starts_with(temp.path()))
                })
            }),
            "Sélectionnez un fichier ou un dossier hors des données ModShift."
        );
        let mut draft = Draft::read(&self.data.join("drafts"), sources)?;
        // A missing local ReShade runtime must not block usable Citizen data.
        if draft.candidates.iter().any(|f| {
            f.rule.kind != "Pack ReShade"
                && self
                    .route_file(f, "")
                    .is_ok_and(|r| r.relative.to_lowercase().starts_with("citizen/"))
        }) {
            if let Some(error) = draft
                .candidates
                .iter()
                .find(|f| f.rule.kind == "Pack ReShade")
                .and_then(|f| self.route_file(f, "").err())
            {
                let n = draft.candidates.len();
                draft.candidates.retain(|f| f.rule.kind != "Pack ReShade");
                draft.excluded += n - draft.candidates.len();
                draft.warnings.push(format!("ReShade ignoré. {error}"));
                for (id, file) in draft.candidates.iter_mut().enumerate() {
                    file.id = id;
                }
            }
        }
        let preview = ImportPreview {
            warnings: draft.warnings.clone(),
            excluded: draft.excluded,
            candidates: draft.candidates.clone(),
        };
        self.draft = Some(draft);
        Ok(preview)
    }

    pub fn cancel_import(&mut self) {
        self.editing_sources = None;
        self.base_plan = None;
        self.package_plan = None;
        self.draft = None;
        self.direct_approval = None;
    }

    pub fn commit_import(
        &mut self,
        id: &str,
        selections: &[Selection],
        replace: bool,
    ) -> Result<ImportResult> {
        self.profile_editable(id)?;
        let draft = self.draft.as_ref().context("Relancez l’aperçu d’import.")?;
        import::unique_ids(selections.iter().map(|s| s.id))?;
        ensure!(!selections.is_empty(), "Sélectionnez au moins un fichier.");
        let mut entries = Vec::new();
        for selection in selections {
            let candidate = draft
                .candidates
                .get(selection.id)
                .context("Fichier inconnu dans l’aperçu.")?;
            let mut expected_original = None;
            let destination = match &selection.action {
                ImportAction::Keep => None,
                ImportAction::Deploy {
                    installation,
                    relative,
                } => {
                    let i = self.installation(installation)?;
                    detect::supports_client_mods(i)?;
                    let relative = if let Some(game) = candidate.rule.game {
                        ensure!(i.game == game, "Le jeu choisi ne correspond pas au pack.");
                        candidate
                            .rule
                            .destination
                            .clone()
                            .context("Destination du pack absente.")?
                    } else {
                        manual_destination(&candidate.rule, i.game, relative, &candidate.name)?
                    };
                    let dest = Destination {
                        installation: installation.clone(),
                        relative,
                    };
                    let path = self.resolve(&dest)?;
                    if candidate.rule.kind == "Archive RPF" {
                        expected_original =
                            if let Some(managed) = self.state.managed.get(&dest.key()) {
                                managed.original.clone()
                            } else {
                                paths::hash(&path)?
                            };
                        ensure!(
                            expected_original.is_some(),
                            "RPF cible introuvable : {}",
                            path.display()
                        );
                    }
                    Some(dest)
                }
            };
            entries.push((
                Entry {
                    id: Uuid::new_v4().to_string(),
                    source: candidate.source.clone(),
                    name: candidate.name.clone(),
                    kind: candidate.rule.kind.into(),
                    bytes: candidate.bytes,
                    destination,
                    blob: String::new(),
                    expected_original,
                    claims: candidate.rule.claims.clone(),
                },
                candidate.path.clone(),
            ));
        }
        let mut conflicts = Vec::new();
        for (index, (a, _)) in entries.iter().enumerate() {
            for (b, _) in &entries[..index] {
                if entries_conflict(a, b) {
                    conflicts.push(format!("{} ↔ {}", a.name, b.name));
                }
            }
        }
        if !conflicts.is_empty() {
            bail!("Plusieurs nouveaux fichiers se chevauchent. Ignorez l’un des fichiers dans l’aperçu : {}", conflicts.join(", "));
        }
        let mut next = self.state.clone();
        let profile = next
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        let mut replaced = BTreeSet::new();
        for existing in &profile.entries {
            for (incoming, _) in &entries {
                if entries_conflict(existing, incoming) {
                    replaced.insert(existing.id.clone());
                    conflicts.push(format!("{} ↔ {}", existing.name, incoming.name));
                }
            }
        }
        if !replace && !conflicts.is_empty() {
            return Ok(ImportResult {
                conflicts,
                added: 0,
            });
        }
        profile.entries.retain(|e| !replaced.contains(&e.id));
        let added = entries.len();
        for (mut entry, path) in entries {
            entry.blob = self.store_file(&path)?;
            profile.entries.push(entry);
        }
        self.save(next)?;
        self.draft = None;
        self.direct_approval = None;
        Ok(ImportResult {
            conflicts: Vec::new(),
            added,
        })
    }

    fn installation(&self, id: &str) -> Result<&Installation> {
        self.state
            .installations
            .iter()
            .find(|i| i.id == id)
            .context("Installation inconnue.")
    }

    fn resolve(&self, destination: &Destination) -> Result<PathBuf> {
        let installation = self.installation(&destination.installation)?;
        ensure!(
            !paths::overlap(&installation.root, &self.data),
            "La destination chevauche les données ModShift."
        );
        paths::target(&installation.root, &destination.relative)
    }

    fn blob(&self, digest: &str) -> Result<PathBuf> {
        ensure!(
            digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()),
            "Identifiant de sauvegarde invalide."
        );
        paths::target(&self.data, &format!("blobs/{digest}"))
    }

    fn verified_blob(&self, digest: &str) -> Result<PathBuf> {
        let path = self.blob(digest)?;
        ensure!(paths::hash(&path)?.as_deref() == Some(digest),
            "Original ou copie locale manquante ou altérée ({digest}). Consultez la récupération ou la vérification officielle du launcher.");
        Ok(path)
    }

    fn store_file(&self, original: &Path) -> Result<String> {
        use sha2::{Digest, Sha256};
        let mut source =
            File::open(original).with_context(|| format!("Lecture de {}", original.display()))?;
        let mut temp = NamedTempFile::new_in(self.data.join("blobs"))?;
        io::copy(&mut source, &mut temp)?;
        temp.as_file().sync_all()?;
        let mut hash = Sha256::new();
        io::copy(&mut File::open(temp.path())?, &mut hash)?;
        let digest = format!("{:x}", hash.finalize());
        let target = self.blob(&digest)?;
        if paths::hash(&target)?.as_deref() != Some(&digest) {
            temp.persist(target).map_err(|e| e.error)?;
        }
        Ok(digest)
    }
}

fn entries_conflict(a: &Entry, b: &Entry) -> bool {
    let (Some(a_dest), Some(b_dest)) = (&a.destination, &b.destination) else {
        return false;
    };
    a_dest.key() == b_dest.key()
        || (a_dest.installation == b_dest.installation
            && a.claims.iter().any(|claim| b.claims.contains(claim)))
}

#[cfg(test)]
mod tests;

fn normalize_manifest(files: BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    let mut normalized = BTreeMap::new();
    for (name, hash) in files {
        let previous = normalized.insert(name.to_lowercase(), hash.clone());
        ensure!(
            previous.is_none_or(|old| old == hash),
            "Chemins en collision dans un profil Windows. Catalogue conservé."
        );
    }
    Ok(normalized)
}
