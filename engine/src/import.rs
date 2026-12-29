use crate::{
    catalog::{self, Rule},
    paths,
};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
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
    pub excluded: usize,
    pub warnings: Vec<String>,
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
            claims: 0,
        };
        // Filter only after extraction so IDs of temporary files never collide.
        let mut lengths = Vec::new();
        for source in sources {
            let start = builder.files.len();
            builder.add_source(&paths::root(source)?)?;
            lengths.push(builder.files.len() - start);
        }
        let count = builder.files.len();
        let mut all = builder.files.into_iter();
        let mut candidates = Vec::new();
        let mut warnings = Vec::new();
        for n in lengths {
            let mut group = all.by_ref().take(n).collect::<Vec<_>>();
            select_graphics(&mut group, &mut warnings)?;
            candidates.extend(group);
        }
        ensure!(
            !candidates.is_empty(),
            "Aucun fichier compatible. {}",
            warnings.join(" ")
        );
        for (id, file) in candidates.iter_mut().enumerate() {
            file.id = id;
        }
        Ok(Self {
            excluded: count - candidates.len(),
            candidates,
            warnings,
            _storage: temp,
        })
    }
}

// Distinguish client overrides from files shipped by FiveM itself.
pub(crate) fn citizen_asset(path: &str) -> bool {
    let Some((_, tail)) = path
        .split_once("citizen/")
        .filter(|(p, _)| p.is_empty() || p.ends_with('/'))
    else {
        return false;
    };
    if tail.starts_with("common/shaders/db/") {
        return tail.ends_with(".sps");
    }
    if matches!(
        tail,
        "common/data/gameconfig.xml"
            | "common/data/gta5_cache_y.dat"
            | "common/data/ui/pausemenu.xml"
            | "platform/audio/config/categories.dat22.rel"
    ) || tail.starts_with("platform/data/control/")
    {
        return false;
    }
    (tail.starts_with("common/data/")
        || tail.starts_with("platform/data/")
        || tail.starts_with("platform/textures/"))
        && matches!(
            tail.rsplit('.').next(),
            Some(
                "dat"
                    | "meta"
                    | "xml"
                    | "ymt"
                    | "ytd"
                    | "ydr"
                    | "ydd"
                    | "yft"
                    | "ypt"
                    | "ymap"
                    | "ytyp"
                    | "ybn"
                    | "gfx"
                    | "fxc"
            )
        )
}

fn select_graphics(files: &mut Vec<Candidate>, warnings: &mut Vec<String>) -> Result<()> {
    if files.is_empty() || files.iter().any(|f| f.rule.kind == "Ressource serveur") {
        return Ok(());
    }
    let mut citizen = false;
    for f in files.iter_mut() {
        if f.source.eq_ignore_ascii_case("citizen")
            && !f.name.to_ascii_lowercase().starts_with("citizen/")
        {
            f.name = format!("citizen/{}", f.name);
        }
        let path = f.name.to_ascii_lowercase();
        citizen |= path.starts_with("citizen/") || path.contains("/citizen/");
    }
    let mut graphics = Vec::new();
    if citizen {
        let (assets, rest): (Vec<_>, Vec<_>) = std::mem::take(files).into_iter().partition(|f| {
            citizen_asset(&f.name.to_ascii_lowercase()) || f.rule.game == Some(crate::Game::FiveM)
        });
        graphics = assets;
        for file in &mut graphics {
            if citizen_asset(&file.name.to_ascii_lowercase()) {
                file.rule.kind = crate::citizen::KIND;
                file.rule.message = "Fichier graphique du pack Citizen.";
            }
        }
        *files = rest;
        if !graphics
            .iter()
            .any(|f| citizen_asset(&f.name.to_ascii_lowercase()))
        {
            warnings.push(
                "Aucun remplacement graphique Citizen. Le pack Citizen en place restera actif."
                    .into(),
            );
        }
    }
    let (mut standalone, rest): (Vec<_>, Vec<_>) =
        std::mem::take(files).into_iter().partition(|f| {
            let path = f.name.to_ascii_lowercase();
            if path
                .split('/')
                .any(|part| matches!(part, "citizen" | "reshade-shaders"))
            {
                return false;
            }
            let name = path.rsplit('/').next().unwrap();
            f.rule.kind == "Archive RPF"
                || f.rule.game == Some(crate::Game::FiveM)
                || matches!(
                    name,
                    "bloodfx.dat" | "visualsettings.dat" | "hud.gfx" | "hud_reticle.gfx"
                )
        });
    *files = rest;
    let configs: Vec<_> = files
        .iter()
        .filter_map(|f| {
            let (base, file) = f
                .name
                .rsplit_once('/')
                .map_or(("", f.name.as_str()), |(p, n)| (&f.name[..p.len() + 1], n));
            (file.eq_ignore_ascii_case("ReShade.ini")
                && files.iter().any(|s| {
                    s.name.to_ascii_lowercase().starts_with(&format!(
                        "{}reshade-shaders/shaders/",
                        base.to_ascii_lowercase()
                    ))
                }))
            .then(|| base.to_owned())
        })
        .collect();
    ensure!(
        configs.len() <= 1,
        "Plusieurs configurations ReShade. Déposez un seul pack."
    );
    if let Some(base) = configs.first() {
        files.retain_mut(|f| {
            if let Some(rel) = f.name.strip_prefix(base) {
                f.name = rel.into();
                true
            } else {
                false
            }
        });
    }
    if !files.is_empty() {
        if let Err(err) = select_reshade(files, warnings) {
            if graphics.is_empty() {
                return Err(err);
            }
            warnings.push(format!("ReShade ignoré. {err}"));
            files.clear();
        }
    }
    if citizen {
        files.retain(|f| f.rule.kind == "Pack ReShade");
        files.append(&mut graphics);
    }
    files.append(&mut standalone);
    files.sort_by_key(|file| file.id);
    Ok(())
}

// Only activate a self-contained ReShade preset. Never copy the sender's
// runtime, configuration (which may contain commands), or client files.
fn select_reshade(files: &mut Vec<Candidate>, warnings: &mut Vec<String>) -> Result<()> {
    let exported = "FiveM/plugins/";
    let preset = if let Some(config) = files
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("ReShade.ini"))
    {
        if !files.iter().any(|f| {
            f.name
                .to_ascii_lowercase()
                .starts_with("reshade-shaders/shaders/")
        }) {
            return Ok(());
        }
        ensure!(
            config.bytes <= 2 * 1024 * 1024,
            "Configuration ReShade trop volumineuse."
        );
        let text = fs::read_to_string(&config.path)?;
        let raw = crate::compat::get(text.trim_start_matches('\u{feff}'), "GENERAL", "PresetPath")
            .context("PresetPath ReShade absent.")?;
        paths::relative(raw.replace('\\', "/").trim_start_matches("./"))?
    } else if files.iter().all(|f| f.name.starts_with(exported))
        && files
            .iter()
            .any(|f| f.name == "FiveM/plugins/ReShadePreset.ini")
        && files
            .iter()
            .any(|f| f.name.starts_with("FiveM/plugins/reshade-shaders/Shaders/"))
    {
        for f in files.iter_mut() {
            f.name = f.name[exported.len()..].to_owned();
        }
        "ReShadePreset.ini".into()
    } else {
        return Ok(());
    };
    let active = files
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case(&preset) && f.rule.kind == "Preset ReShade")
        .context("Préréglage ReShade introuvable.")?;
    let text = fs::read_to_string(&active.path)?;
    let techniques = crate::compat::get(text.trim_start_matches('\u{feff}'), "", "Techniques")
        .context("Techniques ReShade absentes.")?;
    let addons: BTreeSet<_> = files
        .iter()
        .filter_map(|f| {
            f.name
                .to_ascii_lowercase()
                .rsplit('/')
                .next()?
                .strip_suffix(".addon")
                .map(str::to_owned)
        })
        .collect();
    let mut keep = Vec::new();
    let mut effects = BTreeSet::new();
    for t in techniques.split(',') {
        let (_, fx) = t
            .trim()
            .rsplit_once('@')
            .context("Effet ReShade sans fichier .fx explicite.")?;
        ensure!(
            fx.to_ascii_lowercase().ends_with(".fx"),
            "Effet ReShade invalide."
        );
        let lower = fx.to_ascii_lowercase();
        let stem = lower.trim_end_matches(".fx");
        if stem == "quantv" || stem.starts_with("quantv_") || addons.contains(stem) {
            warnings.push(format!("{fx} ignoré (module externe)."));
            continue;
        }
        keep.push(t.trim());
        effects.insert(lower);
    }
    ensure!(
        !effects.is_empty(),
        "Aucun effet ReShade autonome compatible."
    );
    if keep.len() != techniques.split(',').count() {
        let filtered = crate::compat::set(
            text.trim_start_matches('\u{feff}'),
            "",
            "Techniques",
            &keep.join(","),
        );
        fs::write(&active.path, filtered)?;
    }
    let resources: BTreeMap<_, _> = files
        .iter()
        .map(|f| (f.name.to_ascii_lowercase(), f))
        .collect();
    let mut pending = Vec::new();
    for fx in effects {
        let mut matches = resources.keys().filter(|n| {
            n.starts_with("reshade-shaders/shaders/") && n.rsplit('/').next() == Some(&fx)
        });
        let path = matches
            .next()
            .with_context(|| format!("Effet ReShade absent : {fx}"))?;
        ensure!(matches.next().is_none(), "Effet ReShade ambigu : {fx}");
        pending.push(path.clone());
    }
    // Follow literal references only. Copying whole header trees breaks
    // unrelated shaders when the installed collection is a different version.
    let mut selected = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if !selected.insert(name.clone()) {
            continue;
        }
        let file = resources[&name];
        ensure!(
            file.bytes <= 8 * 1024 * 1024,
            "Shader ReShade trop volumineux."
        );
        let bytes = fs::read(&file.path)?;
        let parent = name.rsplit_once('/').unwrap().0;
        for line in String::from_utf8_lossy(&bytes).lines() {
            let line = line.split("//").next().unwrap().trim();
            if let Some(include) = line.strip_prefix("#include") {
                let Some(raw) = include.trim().split(['"', '<', '>']).nth(1) else {
                    continue;
                };
                let raw = raw.to_ascii_lowercase().replace('\\', "/");
                if !raw.ends_with(".fxh") {
                    continue;
                }
                let local = format!("{parent}/{raw}");
                let path = if resources.contains_key(&local) {
                    local
                } else {
                    format!("reshade-shaders/shaders/{raw}")
                };
                ensure!(
                    resources.contains_key(&path),
                    "En-tête ReShade absent : {raw}"
                );
                pending.push(path);
            } else if line.contains("source") {
                for raw in line.split('"').skip(1).step_by(2) {
                    let raw = raw.to_ascii_lowercase().replace('\\', "/");
                    if matches!(
                        raw.rsplit('.').next(),
                        Some("png" | "jpg" | "dds" | "cube" | "bmp")
                    ) {
                        let path = format!("reshade-shaders/textures/{raw}");
                        ensure!(
                            resources.contains_key(&path),
                            "Texture ReShade absente : {raw}"
                        );
                        selected.insert(path);
                    }
                }
            }
        }
    }
    files.retain_mut(|f| {
        if f.name.eq_ignore_ascii_case(&preset) {
            f.name = "ReShadePreset.ini".into();
        } else if !selected.contains(&f.name.to_ascii_lowercase()) {
            return false;
        }
        f.rule.kind = "Pack ReShade";
        f.rule.message = "Effets actifs et ressources pour ReShade déjà installé sur FiveM.";
        true
    });
    for file in files.iter_mut() {
        file.bytes = fs::metadata(&file.path)?.len();
    }
    Ok(())
}

struct DraftBuilder<'a> {
    root: &'a Path,
    files: Vec<Candidate>,
    bytes: u64,
    claims: usize,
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

    fn add_zip(&mut self, name: &str, mut file: File) -> Result<()> {
        preflight_zip(&mut file)?;
        let mut zip = ZipArchive::new(file).context("ZIP illisible.")?;
        ensure!(zip.len() <= MAX_FILES, "Trop d’entrées dans le ZIP.");
        let mut seen = BTreeMap::new();
        for index in 0..zip.len() {
            let entry = zip
                .by_index(index)
                .context("Entrée ZIP chiffrée ou format de compression non pris en charge.")?;
            let dir = entry.is_dir();
            let entry_name = entry.name()?;
            let raw = if dir {
                entry_name.trim_end_matches(['/', '\\'])
            } else {
                entry_name.as_ref()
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
        self.claims += rule.claims.len();
        ensure!(
            self.claims <= 100_000,
            "Trop de ressources déclarées dans cet import."
        );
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

fn preflight_zip(file: &mut File) -> Result<()> {
    let length = file.metadata()?.len();
    ensure!((22..=MAX_BYTES).contains(&length), "Taille ZIP invalide.");
    let tail_len = length.min(65_557) as usize;
    file.seek(SeekFrom::End(-(tail_len as i64)))?;
    let mut tail = vec![0; tail_len];
    file.read_exact(&mut tail)?;
    let end = (0..=tail_len - 22)
        .rev()
        .find(|&i| {
            tail[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]
                && i + 22 + u16::from_le_bytes([tail[i + 20], tail[i + 21]]) as usize == tail_len
        })
        .context("Fin du ZIP invalide.")?;
    let u16_at = |i| u16::from_le_bytes([tail[end + i], tail[end + i + 1]]);
    let u32_at = |i| u32::from_le_bytes(tail[end + i..end + i + 4].try_into().unwrap());
    let count = u16_at(10) as usize;
    ensure!(
        u16_at(4) == 0 && u16_at(6) == 0 && u16_at(8) as usize == count && count <= MAX_FILES,
        "ZIP multi-volume, ZIP64 ou nombre d’entrées non pris en charge."
    );
    let central_size = u32_at(12) as u64;
    let central_start = u32_at(16) as u64;
    let end_position = length - tail_len as u64 + end as u64;
    ensure!(
        central_size <= 16 * 1024 * 1024 && central_start + central_size <= end_position,
        "Métadonnées ZIP trop volumineuses ou invalides."
    );
    file.seek(SeekFrom::Start(central_start))?;
    let central_end = central_start + central_size;
    for _ in 0..count {
        ensure!(
            file.stream_position()? + 46 <= central_end,
            "Table ZIP tronquée."
        );
        let mut header = [0; 46];
        file.read_exact(&mut header)?;
        ensure!(
            header[..4] == [0x50, 0x4b, 0x01, 0x02],
            "Table ZIP invalide."
        );
        let extra: u64 = [28, 30, 32]
            .into_iter()
            .map(|i| u16::from_le_bytes([header[i], header[i + 1]]) as u64)
            .sum();
        ensure!(
            file.stream_position()? + extra <= central_end,
            "Métadonnées ZIP hors limites."
        );
        file.seek(SeekFrom::Current(extra as i64))?;
    }
    ensure!(
        file.stream_position()? == central_end,
        "Taille de la table ZIP incohérente."
    );
    file.seek(SeekFrom::Start(0))?;
    Ok(())
}
