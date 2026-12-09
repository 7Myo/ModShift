use crate::{detect, paths, transaction::Step, Destination, Engine, Game, Quarantined};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;
use walkdir::WalkDir;

const SCAN_LIMIT: usize = 40_000;

#[derive(Clone, Serialize)]
pub struct Finding {
    pub id: String,
    pub destination: Destination,
    pub description: String,
    pub selectable: bool,
}

#[derive(Serialize)]
pub struct CleanPreview {
    pub token: String,
    pub findings: Vec<Finding>,
    pub managed_changes: usize,
    pub verified_reference: bool,
}

struct PlanItem {
    finding: Finding,
    step: Option<Step>,
    reference: Option<PathBuf>,
}

pub(crate) struct CleanPlan {
    token: String,
    items: Vec<PlanItem>,
}

impl Engine {
    pub fn preview_clean(
        &mut self,
        installation: &str,
        reference: Option<&Path>,
    ) -> Result<CleanPreview> {
        self.ready()?;
        detect::ensure_closed()?;
        self.clean = None;
        let (vanilla, _) = self.activation_plan(None)?;
        let install = self.installation(installation)?;
        let target_root = paths::root(&install.root)?;
        let mut reference_files = BTreeMap::new();
        if let Some(reference) = reference {
            let (game, reference_root) = detect::validate(reference)?;
            ensure!(
                game == install.game
                    && !self
                        .state
                        .installations
                        .iter()
                        .any(|i| paths::overlap(&i.root, &reference_root))
                    && !paths::overlap(&reference_root, &self.data),
                "Choisissez une copie propre distincte de la même édition."
            );
            let marker = match game {
                Game::Legacy => "GTA5.exe",
                Game::Enhanced => "GTA5_Enhanced.exe",
                Game::FiveM => anyhow::bail!("Cette version prend en charge les références complètes pour GTA V. Le nettoyage ciblé reste disponible pour FiveM."),
            };
            let current = paths::hash(&paths::target(&target_root, marker)?)?;
            let reference = paths::hash(&paths::target(&reference_root, marker)?)?;
            ensure!(current.is_some() && current == reference, "L’exécutable diffère de la référence. Vérifiez le jeu avec le launcher et utilisez une copie de la même version.");
            reference_files = scan(&reference_root)?;
        }

        let current_files = scan(&target_root)?;
        let keys: BTreeSet<_> = current_files
            .keys()
            .chain(reference_files.keys())
            .cloned()
            .collect();
        let mut items = Vec::new();
        for key in keys {
            let current = current_files.get(&key);
            let expected = reference_files.get(&key);
            let exemplar = current
                .or(expected)
                .context("Fichier absent de l’inventaire.")?;
            let destination = Destination {
                installation: installation.to_owned(),
                relative: exemplar.relative.clone(),
            };
            if self.state.managed.contains_key(&destination.key()) {
                if reference.is_some() || suspicious(install.game, &key) {
                    items.push(item(destination, "Géré par Vanilla. Un nouvel inventaire pourra vérifier l’original restauré.", None, None));
                }
                continue;
            }

            if protected(&key)
                || current.is_some_and(|c| c.link)
                || expected.is_some_and(|c| c.link)
            {
                if current.is_some() {
                    items.push(item(
                        destination,
                        "Fichier personnel, réglage ou lien préservé.",
                        None,
                        None,
                    ));
                }
                continue;
            }

            match (current, expected, reference.is_some()) {
                (Some(current), Some(expected), true) => {
                    let before = paths::hash(&current.path)?;
                    let after = paths::hash(&expected.path)?;
                    if before != after {
                        items.push(item(destination.clone(), "Diffère de la référence. Mettre la version présente en quarantaine et restaurer la copie propre.",
                            Some(Step { destination, before, after }), Some(expected.path.clone())));
                    }
                }
                (None, Some(expected), true) => {
                    let after = paths::hash(&expected.path)?;
                    items.push(item(
                        destination.clone(),
                        "Absent. Restaurer depuis la copie propre.",
                        Some(Step {
                            destination,
                            before: None,
                            after,
                        }),
                        Some(expected.path.clone()),
                    ));
                }
                (Some(current), None, true) if suspicious(install.game, &key) => {
                    let before = paths::hash(&current.path)?;
                    items.push(item(
                        destination.clone(),
                        "Absent de la référence. Mettre en quarantaine.",
                        Some(Step {
                            destination,
                            before,
                            after: None,
                        }),
                        None,
                    ));
                }
                (Some(_), None, true) => {
                    items.push(item(
                        destination,
                        "Absent de la référence et nature incertaine. Fichier préservé.",
                        None,
                        None,
                    ));
                }
                (Some(current), None, false) if suspicious(install.game, &key) => {
                    if safe_candidate(install.game, &key) {
                        let before = paths::hash(&current.path)?;
                        items.push(item(
                            destination.clone(),
                            "Emplacement ou format de mod. Mettre en quarantaine.",
                            Some(Step {
                                destination,
                                before,
                                after: None,
                            }),
                            None,
                        ));
                    } else {
                        items.push(item(destination, "Mod possible. Vérification du launcher requise pour établir l’original.", None, None));
                    }
                }
                _ => {}
            }
        }
        let token = Uuid::new_v4().to_string();
        let preview = CleanPreview {
            token: token.clone(),
            findings: items.iter().map(|i| i.finding.clone()).collect(),
            managed_changes: vanilla.len(),
            verified_reference: reference.is_some(),
        };
        self.clean = Some(CleanPlan { token, items });
        Ok(preview)
    }

    pub fn commit_clean(&mut self, token: &str, selection: &[String]) -> Result<()> {
        self.ready()?;
        detect::ensure_closed()?;
        let plan = self
            .clean
            .as_ref()
            .filter(|p| p.token == token)
            .context("Relancez l’aperçu Clean All.")?;
        let (mut steps, _) = self.activation_plan(None)?;
        let mut next = self.state.clone();
        let operation = Uuid::new_v4().to_string();
        let selected: BTreeSet<_> = selection.iter().collect();
        for id in selected {
            let item = plan
                .items
                .iter()
                .find(|i| &i.finding.id == id)
                .context("Élément non présent dans l’aperçu.")?;
            let step = item
                .step
                .as_ref()
                .context("Ce fichier doit être conservé.")?;
            ensure!(
                !self.state.managed.contains_key(&step.destination.key()),
                "Le profil actif a changé. Relancez l’aperçu."
            );
            self.check(&step.destination, &step.before)?;
            if let Some(reference) = &item.reference {
                let reference = paths::root(reference)?;
                ensure!(
                    Some(self.store_file(&reference)?) == step.after,
                    "La copie de référence a changé depuis l’aperçu."
                );
            }
            if let Some(before) = &step.before {
                let current = self.resolve(&step.destination)?;
                ensure!(
                    &self.store_file(&current)? == before,
                    "Le fichier a changé depuis l’aperçu."
                );
                next.quarantine.push(Quarantined {
                    id: Uuid::new_v4().to_string(),
                    destination: step.destination.clone(),
                    previous: before.clone(),
                    replacement: step.after.clone(),
                    operation: operation.clone(),
                });
            }
            steps.push(step.clone());
        }
        next.active = None;
        next.managed.clear();
        self.execute(steps, next)?;
        self.clean = None;
        Ok(())
    }
}

fn item(
    destination: Destination,
    description: &str,
    step: Option<Step>,
    reference: Option<PathBuf>,
) -> PlanItem {
    PlanItem {
        finding: Finding {
            id: Uuid::new_v4().to_string(),
            destination,
            description: description.into(),
            selectable: step.is_some(),
        },
        step,
        reference,
    }
}

pub(crate) struct Scanned {
    pub(crate) relative: String,
    pub(crate) path: PathBuf,
    pub(crate) link: bool,
}

pub(crate) fn scan(root: &Path) -> Result<BTreeMap<String, Scanned>> {
    let mut files = BTreeMap::new();
    let mut walker = WalkDir::new(root)
        .min_depth(1)
        .follow_links(false)
        .into_iter();
    let mut count = 0;
    while let Some(entry) = walker.next() {
        let entry = entry?;
        count += 1;
        ensure!(
            count <= SCAN_LIMIT && entry.depth() <= 32,
            "Installation trop volumineuse pour un inventaire complet."
        );
        let path = entry.into_path();
        let relative = path
            .strip_prefix(root)?
            .to_str()
            .context("Chemin non Unicode.")?;
        let relative = paths::relative(relative)?;
        let key = relative.to_lowercase();
        let meta = fs::symlink_metadata(&path)?;
        let link = paths::is_link(&meta);
        if meta.is_dir() {
            if link {
                walker.skip_current_dir();
            } else if excluded_tree(&key) {
                walker.skip_current_dir();
                continue;
            } else {
                continue;
            }
        }
        ensure!(
            files
                .insert(
                    key,
                    Scanned {
                        relative,
                        path,
                        link
                    }
                )
                .is_none(),
            "Chemins en collision dans l’inventaire."
        );
    }
    Ok(files)
}

fn excluded_tree(path: &str) -> bool {
    matches!(
        path,
        "profiles" | "savegames" | "saves" | "screenshots" | "logs" | "crashes"
    ) || matches!(
        path,
        "data/cache"
            | "data/server-cache"
            | "data/server-cache-priv"
            | "data/game-storage"
            | "data/nui-storage"
    )
}

pub(crate) fn protected(path: &str) -> bool {
    let filename = path.rsplit('/').next().unwrap_or(path);
    filename.starts_with("sgta5")
        || filename.starts_with("fivem_set")
        || filename.starts_with(".modshift-")
        || filename.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext,
                "sav" | "save" | "lnk" | "url" | "ini" | "cfg" | "log" | "bak" | "exe" | "dmp"
            )
        })
        || matches!(
            filename,
            "settings.xml" | "pc_settings.bin" | "cfg.dat" | "control" | "user.xml"
        )
}

pub(crate) fn safe_candidate(game: Game, path: &str) -> bool {
    let extension = path.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    (game == Game::FiveM
        && (path.starts_with("mods/") || path.starts_with("addons/"))
        && extension == "rpf")
        || (game != Game::FiveM && path.starts_with("mods/") && extension == "rpf")
        || (extension == "asi" && (!path.contains('/') || path.starts_with("plugins/")))
        || (path.starts_with("reshade-shaders/")
            && matches!(extension, "fx" | "fxh" | "png" | "dds" | "jpg" | "jpeg"))
}

pub(crate) fn suspicious(game: Game, path: &str) -> bool {
    safe_candidate(game, path)
        || [
            "dxgi.dll",
            "d3d11.dll",
            "d3d12.dll",
            "dinput8.dll",
            "scriptHookV.dll",
        ]
        .iter()
        .any(|candidate| path.eq_ignore_ascii_case(candidate))
        || path.ends_with(".rpf")
        || path.starts_with("citizen/common/")
        || path.starts_with("citizen/platform/")
}
