use crate::*;

#[derive(Serialize)]
pub struct ProfileFile {
    name: String,
    relative: String,
    absolute: PathBuf,
    status: String,
    kind: String,
    effect: String,
    evidence: String,
    confidence: String,
    resources: Vec<String>,
    bytes: u64,
    available: bool,
}

#[derive(Serialize)]
pub struct ProfileDetails {
    pub profile: String,
    pub scope: String,
    pub base: Option<String>,
    pub can_update: bool,
    pub can_restore: bool,
    pub files: Vec<ProfileFile>,
}

fn describe(
    relative: &str,
    rule: Option<&crate::catalog::Rule>,
) -> (String, String, String, Vec<String>) {
    let resources: Vec<_> = rule
        .map(|r| {
            r.claims
                .iter()
                .filter_map(|claim| claim.strip_prefix("asset:").map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let is_rpf = relative.to_lowercase().ends_with(".rpf");
    let indicators = if resources.is_empty() && !is_rpf {
        relative.to_lowercase()
    } else {
        resources.join(" ").to_lowercase()
    };
    let effect = if indicators.contains("tracer") {
        "Effets de projectiles probables"
    } else if indicators.contains("blood") {
        "Effets de sang probables"
    } else if indicators.contains("weapon")
        && (indicators.contains(".awc") || indicators.contains("audio"))
    {
        "Audio d’armes probable"
    } else if indicators.contains("weapon")
        && [".ydr", ".ydd", ".yft"]
            .iter()
            .any(|ext| indicators.contains(ext))
    {
        "Modèles d’armes — remplacement probable"
    } else if indicators.contains("weapon") && indicators.contains(".ytd") {
        "Textures d’armes probables"
    } else {
        match rule.map(|r| r.kind).unwrap_or("") {
            "Audio" | "Audio FiveM" => "Ressources audio",
            "Preset ReShade" => "Preset graphique ReShade",
            "Effet visuel" => "Shader visuel",
            "Texture" | "Textures FiveM" => "Ressources de textures",
            "Ressource GTA" => "Modèle ou ressource GTA — effet non identifié",
            "Code ou exécutable" => "Code ou plugin — effet non identifié",
            "Ressource serveur" => "Ressource serveur FiveM",
            _ => "Effet non identifié",
        }
    }
    .to_owned();
    let inferred = effect.contains("probable");
    let confidence = if inferred {
        "Probable, non confirmé en jeu"
    } else if !resources.is_empty() {
        "Ressources déclarées par le pack"
    } else {
        "Format identifié, effet précis non confirmé"
    }
    .to_owned();
    let evidence = if !resources.is_empty() {
        "Chemins cibles du manifeste assembly.xml validé"
    } else if inferred {
        "Indice dans le chemin fourni ; le nom seul ne prouve pas l’effet"
    } else {
        "Analyse locale du format ; aucune exécution du fichier"
    }
    .to_owned();
    (effect, evidence, confidence, resources)
}

impl Engine {
    pub fn profile_details(&self, id: &str) -> Result<ProfileDetails> {
        let profile = self
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .context("Profil introuvable.")?;
        let root = profile
            .folder
            .as_ref()
            .context("Choisissez un dossier pour ce profil.")?;
        let base = profile
            .base_id
            .as_ref()
            .and_then(|id| self.state.bases.get(id));
        let reference = base.and_then(|b| b.reference.as_ref());
        let ready = base.is_some_and(|b| self.check_base_version(b).is_ok());
        let saved = self.state.saved.get(id);
        let mut records: Vec<(String, Option<String>, String)> = Vec::new();
        let scope;
        if profile.kind == ProfileKind::Base {
            scope = if ready {
                "Vanilla · référence fournie"
            } else {
                "Vanilla non vérifiée · originaux nécessaires"
            };
        } else if let Some(image) = saved {
            scope = if image.complete && reference.is_none() {
                "Inventaire sauvegardé · comparaison Vanilla indisponible"
            } else if image.partial && !image.complete {
                "Ancienne sauvegarde partielle · comparaison non garantie"
            } else {
                "Différences enregistrées par rapport à Vanilla"
            };
            for (relative, hash) in &image.files {
                if image.complete && reference.is_some_and(|r| r.files.get(relative) == Some(hash))
                {
                    continue;
                }
                let status = if reference.is_some_and(|r| r.files.contains_key(relative)) {
                    "modified"
                } else if reference.is_some() {
                    "added"
                } else {
                    "unverified"
                };
                records.push((relative.clone(), Some(hash.clone()), status.into()));
            }
            for relative in &image.removed {
                records.push((relative.clone(), None, "removed".into()));
            }
            if image.complete {
                if let Some(reference) = reference {
                    for relative in reference
                        .files
                        .keys()
                        .filter(|name| !image.files.contains_key(*name))
                    {
                        records.push((relative.clone(), None, "removed".into()));
                    }
                }
            }
        } else {
            scope = "Historique des imports · comparaison Vanilla indisponible";
            for entry in &profile.entries {
                records.push((
                    entry
                        .destination
                        .as_ref()
                        .map(|d| d.relative.clone())
                        .unwrap_or_else(|| entry.name.clone()),
                    Some(entry.blob.clone()),
                    "unverified".into(),
                ));
            }
        }
        records.sort_by(|a, b| a.0.cmp(&b.0));
        records.dedup_by(|a, b| a.0 == b.0);
        let mut files = Vec::new();
        for (relative, hash, status) in records {
            let blob = hash.as_ref().and_then(|hash| self.blob(hash).ok());
            let metadata = blob
                .as_ref()
                .and_then(|path| fs::symlink_metadata(path).ok());
            let available = metadata
                .as_ref()
                .is_some_and(|m| m.is_file() && !paths::is_link(m));
            let rule = if available {
                crate::catalog::inspect(&relative, blob.as_ref().unwrap()).ok()
            } else {
                None
            };
            let (effect, evidence, confidence, resources) = describe(&relative, rule.as_ref());
            let layer = profile.kind == ProfileKind::Package
                && profile.entries.iter().any(|e| {
                    e.kind == "Calque ReShade"
                        && e.destination
                            .as_ref()
                            .is_some_and(|d| d.relative == relative)
                });
            let (effect, evidence, confidence, resources) = if layer {
                (
                    "Image superposée via Layer.fx".into(),
                    "Shader et chemins ReShade détectés à la création".into(),
                    "Calque ReShade reconnu".into(),
                    resources,
                )
            } else {
                (effect, evidence, confidence, resources)
            };
            let document = crate::compat::documentation(&relative);
            let (effect, evidence, confidence, resources) = if document {
                (
                    "Document conservé, non installé".into(),
                    "Fichier d’accompagnement".into(),
                    "Non déployé".into(),
                    vec![],
                )
            } else {
                (effect, evidence, confidence, resources)
            };
            let status = if document { "stored".into() } else { status };
            let absolute = if document {
                blob.clone().unwrap_or_default()
            } else if saved.is_none() {
                profile
                    .entries
                    .iter()
                    .find(|entry| {
                        entry
                            .destination
                            .as_ref()
                            .is_some_and(|d| d.relative == relative)
                    })
                    .and_then(|e| e.destination.as_ref())
                    .and_then(|d| self.resolve(d).ok())
                    .unwrap_or_else(|| root.join(&relative))
            } else {
                root.join(&relative)
            };
            files.push(ProfileFile {
                name: relative.rsplit('/').next().unwrap_or(&relative).into(),
                relative,
                absolute,
                status,
                kind: rule.as_ref().map(|r| r.kind.to_owned()).unwrap_or_else(|| {
                    if hash.is_none() {
                        "Fichier retiré".into()
                    } else {
                        "Format non identifié ou sauvegarde indisponible".into()
                    }
                }),
                effect,
                evidence,
                confidence,
                resources,
                bytes: metadata.map(|m| m.len()).unwrap_or(0),
                available,
            });
        }
        let version_matches = match (base, saved.and_then(|s| s.marker.as_ref())) {
            (Some(base), Some(marker)) => self
                .current_marker(base)
                .is_ok_and(|current| current.as_ref() == Some(marker)),
            _ => true,
        };
        Ok(ProfileDetails {
            profile: id.into(),
            scope: scope.into(),
            base: profile.base_id.clone(),
            can_update: profile.kind != ProfileKind::Base
                && version_matches
                && (base.is_none() || (ready && saved.is_some_and(|s| !s.partial || s.complete))),
            can_restore: (profile.kind == ProfileKind::Package
                || (profile.kind != ProfileKind::Base
                    && saved.is_some()
                    && version_matches
                    && (ready || saved.is_some_and(|s| s.partial)))),
            files,
        })
    }
}
