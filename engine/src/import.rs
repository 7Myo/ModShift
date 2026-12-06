use crate::{
    catalog::{self, Rule},
    paths,
};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::TempDir;
use walkdir::WalkDir;
use zip::ZipArchive;

const MAX_FILES: usize = 6_000;
pub(crate) const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_FILE: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Candidate {
    pub id: usize,
    pub source: String,
    pub name: String,
    pub bytes: u64,
    pub rule: Rule,
    #[serde(skip)]
    pub path: PathBuf,
}

pub(crate) struct Draft {
    pub candidates: Vec<Candidate>,
    _storage: TempDir,
}

impl Draft {
    pub fn read(storage: &Path, sources: &[PathBuf]) -> Result<Self> {
        ensure!(
            !sources.is_empty() && sources.len() <= 100,
            "Sélectionnez entre 1 et 100 éléments."
        );
        let temp = tempfile::tempdir_in(storage)?;
        let mut builder = DraftBuilder {
            root: temp.path(),
            files: Vec::new(),
            bytes: 0,
        };
        for source in sources {
            builder.add_source(&paths::root(source)?)?;
        }
        ensure!(!builder.files.is_empty(), "Aucun fichier à importer.");
        Ok(Self {
            candidates: builder.files,
            _storage: temp,
        })
    }
}

struct DraftBuilder<'a> {
    root: &'a Path,
    files: Vec<Candidate>,
    bytes: u64,
}

impl DraftBuilder<'_> {
    fn add_source(&mut self, source: &Path) -> Result<()> {
        let start = self.files.len();
        let name = source
            .file_name()
            .and_then(|n| n.to_str())
            .context("Nom de pack invalide.")?;
        let meta = fs::symlink_metadata(source)?;
        paths::require_plain(&meta, source)?;
        if meta.is_dir() {
            let mut seen = BTreeMap::new();
            for entry in WalkDir::new(source)
                .min_depth(1)
                .max_depth(34)
                .follow_links(false)
            {
                let entry = entry?;
                ensure!(entry.depth() <= 32, "Le dossier contient trop de niveaux.");
                let path = entry.path();
                let meta = fs::symlink_metadata(path)?;
                paths::require_plain(&meta, path)?;
                let relative = path
                    .strip_prefix(source)?
                    .to_str()
                    .context("Nom non Unicode.")?;
                let clean = paths::relative(relative)?;
                register(&mut seen, &clean, meta.is_dir())?;
                if !meta.is_dir() {
                    ensure!(meta.is_file(), "Type de fichier refusé : {clean}");
                    self.add_file(name, &clean, meta.len(), File::open(path)?)?;
                }
            }
        } else if name.to_ascii_lowercase().ends_with(".zip") {
            ensure!(
                meta.is_file() && meta.len() <= MAX_BYTES,
                "Archive ZIP trop volumineuse."
            );
            self.add_zip(name, File::open(source)?)?;
        } else {
            ensure!(meta.is_file(), "Type de fichier refusé.");
            self.add_file(
                name,
                &paths::relative(name)?,
                meta.len(),
                File::open(source)?,
            )?;
        }
        let manifests: Vec<_> = self.files[start..]
            .iter()
            .filter(|file| file.rule.kind == "Ressource serveur")
            .map(|file| {
                file.name
                    .rsplit_once('/')
                    .map_or(String::new(), |(parent, _)| format!("{parent}/"))
                    .to_lowercase()
            })
            .collect();
        for file in &mut self.files[start..] {
            if manifests
                .iter()
                .any(|parent| file.name.to_lowercase().starts_with(parent))
            {
                file.rule = Rule {
                    kind: "Ressource serveur",
                    message: "Fichier d’une ressource avec manifeste Cfx. Déploiement dans le client indisponible.",
                    game: None, destination: None, claims: Vec::new(),
                };
            }
        }
        Ok(())
    }

    fn add_zip(&mut self, name: &str, file: File) -> Result<()> {
        let mut zip = ZipArchive::new(file).context("ZIP illisible.")?;
        ensure!(zip.len() <= MAX_FILES, "Trop d’entrées dans le ZIP.");
        let mut seen = BTreeMap::new();
        for index in 0..zip.len() {
            let entry = zip
                .by_index(index)
                .context("Entrée ZIP chiffrée ou format de compression non pris en charge.")?;
            let dir = entry.is_dir();
            let raw = if dir {
                entry.name().trim_end_matches(['/', '\\'])
            } else {
                entry.name()
            };
            let clean = paths::relative(raw)?;
            ensure!(
                clean.split('/').count() <= 32,
                "Le ZIP contient trop de niveaux."
            );
            if let Some(mode) = entry.unix_mode() {
                let mode = mode & 0o170000;
                ensure!(
                    mode == 0 || (dir && mode == 0o040000) || (!dir && mode == 0o100000),
                    "Lien ou entrée spéciale dans le ZIP : {clean}"
                );
            }
            ensure!(
                !entry.is_symlink() && entry.enclosed_name().is_some(),
                "Chemin ZIP refusé : {clean}"
            );
            register(&mut seen, &clean, dir)?;
            if !dir {
                let size = entry.size();
                ensure!(
                    size <= entry
                        .compressed_size()
                        .saturating_mul(250)
                        .saturating_add(1024 * 1024),
                    "Taux de compression excessif : {clean}"
                );
                self.add_file(name, &clean, size, entry)?;
            }
        }
        Ok(())
    }

    fn add_file(&mut self, source: &str, name: &str, bytes: u64, read: impl Read) -> Result<()> {
        ensure!(
            self.files.len() < MAX_FILES && bytes <= MAX_FILE && self.bytes + bytes <= MAX_BYTES,
            "Import trop volumineux (4 Gio, 6 000 fichiers et 2 Gio par fichier au maximum)."
        );
        let id = self.files.len();
        let path = self.root.join(id.to_string());
        let mut file = File::create(&path)?;
        let written = io::copy(&mut read.take(bytes + 1), &mut file)?;
        ensure!(
            written == bytes,
            "Taille différente de la taille annoncée : {name}"
        );
        file.flush()?;
        drop(file);
        let rule = catalog::inspect(name, &path)?;
        self.files.push(Candidate {
            id,
            source: source.into(),
            name: name.into(),
            bytes,
            rule,
            path,
        });
        self.bytes += bytes;
        Ok(())
    }
}

fn register(seen: &mut BTreeMap<String, bool>, clean: &str, dir: bool) -> Result<()> {
    let key = clean.to_lowercase();
    ensure!(
        seen.insert(key.clone(), dir).is_none(),
        "Chemin dupliqué : {clean}"
    );
    ensure!(seen.len() <= MAX_FILES, "Trop d’entrées.");
    let mut parts = key.split('/').collect::<Vec<_>>();
    parts.pop();
    while !parts.is_empty() {
        let parent = parts.join("/");
        ensure!(
            seen.get(&parent) != Some(&false),
            "Un fichier masque un dossier : {clean}"
        );
        parts.pop();
    }
    if !dir {
        let prefix = format!("{key}/");
        ensure!(
            !seen
                .range(prefix.clone()..)
                .next()
                .is_some_and(|(path, _)| path.starts_with(&prefix)),
            "Un fichier masque un dossier : {clean}"
        );
    }
    Ok(())
}

pub(crate) fn unique_ids(ids: impl Iterator<Item = usize>) -> Result<BTreeSet<usize>> {
    let mut seen = BTreeSet::new();
    for id in ids {
        ensure!(
            seen.insert(id),
            "Le même fichier a été sélectionné deux fois."
        );
    }
    Ok(seen)
}
