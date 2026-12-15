use crate::*;
use serde::Serialize;
use std::time::SystemTime;

const ROOTS: [&str; 3] = ["data/cache", "data/server-cache", "data/server-cache-priv"];

#[derive(Clone, Debug, PartialEq)]
struct Item {
    relative: String,
    directory: bool,
    bytes: u64,
    modified: Option<SystemTime>,
}

pub(crate) struct CachePlan {
    token: String,
    installation: String,
    root: PathBuf,
    items: Vec<Item>,
}

#[derive(Serialize)]
pub struct CachePreview {
    token: String,
    root: PathBuf,
    files: usize,
    bytes: u64,
}

#[derive(Serialize)]
pub struct CacheResult {
    files: usize,
    bytes: u64,
}

impl Engine {
    pub fn locate_cache_installation(&mut self, folder: &Path) -> Result<String> {
        self.ready()?;
        let (game, root) = detect::validate(folder)?;
        ensure!(
            game == Game::FiveM,
            "Ce dossier n’est pas une installation FiveM."
        );
        if let Some(i) = self
            .state
            .installations
            .iter()
            .find(|i| paths::equivalent(&i.root, &root))
        {
            return Ok(i.id.clone());
        }
        self.set_installation(None, &root)?;
        Ok(self
            .state
            .installations
            .iter()
            .find(|i| paths::equivalent(&i.root, &root))
            .context("Installation FiveM introuvable.")?
            .id
            .clone())
    }

    fn cache_root(&self, id: &str) -> Result<PathBuf> {
        let installation = self.installation(id)?;
        let (game, root) = detect::validate(&installation.root)?;
        ensure!(
            installation.game == Game::FiveM
                && game == Game::FiveM
                && paths::equivalent(&root, &installation.root),
            "Choisissez une installation FiveM valide."
        );
        for relative in ROOTS {
            let cache = paths::target(&root, relative)?;
            ensure!(
                !paths::overlap(&cache, &self.data),
                "Le dossier de données ModShift doit être conservé."
            );
            for managed in self.state.managed.values() {
                let other = self.installation(&managed.destination.installation)?;
                if !paths::overlap(&cache, &other.root) {
                    continue;
                }
                ensure!(
                    !paths::overlap(&cache, &self.resolve(&managed.destination)?),
                    "Ce cache contient un fichier géré par un profil. Nettoyage refusé."
                );
            }
            for profile in &self.state.profiles {
                ensure!(
                    !profile.folder.as_ref().is_some_and(|p| {
                        Path::new(&p.to_string_lossy().to_lowercase())
                            .starts_with(Path::new(&cache.to_string_lossy().to_lowercase()))
                    }),
                    "Un profil utilise ce cache comme dossier de destination. Nettoyage refusé."
                );
            }
        }
        Ok(root)
    }

    pub fn preview_caches(&mut self, installation: &str) -> Result<CachePreview> {
        self.cache_plan = None;
        self.ready()?;
        detect::ensure_closed()?;
        let root = self.cache_root(installation)?;
        let items = inventory(&root)?;
        let files = items.iter().filter(|i| !i.directory).count();
        let bytes = items.iter().filter(|i| !i.directory).map(|i| i.bytes).sum();
        let token = Uuid::new_v4().to_string();
        self.cache_plan = Some(CachePlan {
            token: token.clone(),
            installation: installation.into(),
            root: root.clone(),
            items,
        });
        Ok(CachePreview {
            token,
            root,
            files,
            bytes,
        })
    }

    pub fn clear_caches(&mut self, token: &str) -> Result<CacheResult> {
        self.ready()?;
        detect::ensure_closed()?;
        let plan = self
            .cache_plan
            .take()
            .filter(|p| p.token == token)
            .context("Actualisez l’aperçu des caches avant de confirmer.")?;
        let root = self.cache_root(&plan.installation)?;
        ensure!(
            paths::equivalent(&root, &plan.root) && inventory(&root)? == plan.items,
            "Les caches ont changé. Actualisez l’aperçu avant de confirmer."
        );
        let mut result = CacheResult { files: 0, bytes: 0 };
        let mut items = plan.items;
        items.sort_by_key(|i| {
            (
                i.directory,
                std::cmp::Reverse(i.relative.matches('/').count()),
            )
        });
        for item in items {
            if item.directory && ROOTS.contains(&item.relative.as_str()) {
                continue;
            }
            let removed = (|| -> Result<()> {
                let target = paths::target(&root, &item.relative)?;
                if item.directory {
                    fs::remove_dir(target)?;
                } else {
                    let meta = fs::symlink_metadata(&target)?;
                    paths::require_plain(&meta, &target)?;
                    ensure!(
                        meta.is_file()
                            && meta.len() == item.bytes
                            && meta.modified().ok() == item.modified,
                        "Le fichier a changé depuis la confirmation."
                    );
                    fs::remove_file(target)?;
                    result.files += 1;
                    result.bytes += item.bytes;
                }
                Ok(())
            })();
            if let Err(error) = removed {
                bail!("Nettoyage interrompu après {} fichiers supprimés. {} : {error:#}. Fermez FiveM et actualisez l’aperçu pour réessayer.", result.files, item.relative);
            }
        }
        Ok(result)
    }
}

fn inventory(root: &Path) -> Result<Vec<Item>> {
    let mut items = BTreeMap::new();
    let mut visited = 0;
    for relative in ROOTS {
        let folder = paths::target(root, relative)?;
        match fs::symlink_metadata(&folder) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
            Ok(meta) => {
                paths::require_plain(&meta, &folder)?;
                ensure!(meta.is_dir(), "Dossier de cache attendu : {relative}.");
            }
        }
        let mut walker = walkdir::WalkDir::new(&folder)
            .follow_links(false)
            .into_iter();
        while let Some(entry) = walker.next() {
            let entry = entry?;
            visited += 1;
            ensure!(
                visited <= 250_000 && entry.depth() <= 64,
                "Cache trop volumineux pour un nettoyage sécurisé."
            );
            let path = entry.path();
            let name = path
                .strip_prefix(root)?
                .to_str()
                .context("Chemin de cache non Unicode.")?
                .replace('\\', "/");
            if name.eq_ignore_ascii_case("data/cache/game") {
                walker.skip_current_dir();
                continue;
            }
            let name = paths::relative(&name)?;
            let meta = fs::symlink_metadata(path)?;
            paths::require_plain(&meta, path)?;
            ensure!(
                meta.is_dir() || meta.is_file(),
                "Élément de cache non pris en charge : {name}."
            );
            let item = Item {
                relative: name.clone(),
                directory: meta.is_dir(),
                bytes: if meta.is_file() { meta.len() } else { 0 },
                modified: meta.modified().ok(),
            };
            ensure!(
                items.insert(name.to_lowercase(), item).is_none(),
                "Chemins de cache en collision."
            );
        }
    }
    Ok(items.into_values().collect())
}
