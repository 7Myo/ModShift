use crate::{detect, paths, Destination, Engine, Quarantined};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io,
    path::PathBuf,
};
use uuid::Uuid;

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Managed {
    pub destination: Destination,
    pub original: Option<String>,
    pub current: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Step {
    pub destination: Destination,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Journal {
    pub(crate) id: String,
    pub(crate) steps: Vec<Step>,
    pub(crate) attempted: usize,
}

impl Engine {
    pub fn activate(&mut self, profile: Option<&str>) -> Result<()> {
        self.ready()?;
        detect::ensure_closed()?;
        let (steps, managed) = self.activation_plan(profile)?;
        let mut next = self.state.clone();
        next.active = profile.map(str::to_owned);
        next.managed = managed;
        self.execute(steps, next)
    }

    pub(crate) fn activation_plan(
        &self,
        profile: Option<&str>,
    ) -> Result<(Vec<Step>, BTreeMap<String, Managed>)> {
        self.plan_with_citizen(profile, &crate::citizen::Citizen::default())
    }

    pub(crate) fn plan_with_citizen(
        &self,
        profile: Option<&str>,
        citizen: &crate::citizen::Citizen,
    ) -> Result<(Vec<Step>, BTreeMap<String, Managed>)> {
        let desired = if let Some(id) = profile {
            let profile = self
                .state
                .profiles
                .iter()
                .find(|p| p.id == id)
                .context("Profil introuvable.")?;
            let entries: BTreeMap<_, _> = profile
                .entries
                .iter()
                .filter_map(|e| e.destination.as_ref().map(|d| (d.key(), (d, e))))
                .collect();
            ensure!(
                !entries.is_empty(),
                "Aucun fichier n’a de destination dans ce profil."
            );
            entries
        } else {
            BTreeMap::new()
        };

        let citizen_only = !citizen.targets.is_empty()
            && desired
                .values()
                .all(|(_, e)| e.kind == crate::citizen::KIND);
        let all: BTreeSet<_> = desired
            .keys()
            .chain(self.state.managed.keys())
            .chain(citizen.files.keys())
            .collect();
        let mut steps = Vec::new();
        let mut managed = BTreeMap::new();
        for key in all {
            let current = self.state.managed.get(key);
            let wanted = desired.get(key);
            let dest = current
                .map(|m| &m.destination)
                .or_else(|| wanted.map(|(d, _)| *d))
                .or_else(|| citizen.files.get(key)?.destination.as_ref())
                .context("Cible inconnue.")?;
            let path = self.resolve(dest)?;
            let before = paths::hash(&path)?;
            let swap = citizen.targets.contains(&dest.installation)
                && crate::import::citizen_asset(&dest.relative.to_ascii_lowercase());
            // Dropping just Citizen must not uninstall an independent ReShade or RPF.
            if citizen_only && !swap && wanted.is_none() {
                let prior = current.context("Fichier suivi introuvable.")?;
                ensure!(
                    before.as_ref() == Some(&prior.current),
                    "Modification externe détectée : {}",
                    path.display()
                );
                managed.insert(key.clone(), prior.clone());
                continue;
            }
            let original = if swap {
                ensure!(
                    before.as_ref() == citizen.files.get(key).map(|e| &e.blob),
                    "L’état du Citizen a changé. Actualisez l’aperçu."
                );
                ensure!(
                    current.is_none_or(|m| before.as_ref() == Some(&m.current)),
                    "Modification externe détectée dans le Citizen."
                );
                // The old pack is its own profile, never a fallback for the new one.
                None
            } else if let Some(current) = current {
                ensure!(
                    before.as_ref() == Some(&current.current),
                    "Modification externe détectée : {}. Aucune écriture effectuée.",
                    path.display()
                );
                if let Some(original) = &current.original {
                    self.verified_blob(original)?;
                }
                current.original.clone()
            } else if let Some(hash) = &before {
                let (_, entry) = wanted.context("Fichier sans destination.")?;
                ensure!(entry.expected_original.as_ref() == Some(hash),
                    "Un fichier non géré occupe {} ou a changé depuis l’import. Examinez ce fichier avant de poursuivre.", path.display());
                ensure!(
                    &self.store_file(&path)? == hash,
                    "Fichier modifié pendant sa sauvegarde : {}",
                    path.display()
                );
                Some(hash.clone())
            } else {
                ensure!(wanted.is_none_or(|(_, entry)| entry.expected_original.is_none()),
                    "L’original sélectionné à l’import a disparu : {}. Utilisez la vérification officielle du launcher.", path.display());
                None
            };
            let after = if let Some((_, entry)) = wanted {
                detect::supports_client_mods(self.installation(&dest.installation)?)?;
                if !swap && entry.expected_original.is_some() {
                    ensure!(
                        entry.expected_original == original,
                        "L’original de {} diffère de celui confirmé lors de l’import.",
                        path.display()
                    );
                }
                self.verified_blob(&entry.blob)?;
                managed.insert(
                    key.clone(),
                    Managed {
                        destination: dest.clone(),
                        original: original.clone(),
                        current: entry.blob.clone(),
                    },
                );
                Some(entry.blob.clone())
            } else {
                original
            };
            if before != after {
                if let Some(hash) = &before {
                    if current.is_some() {
                        self.verified_blob(hash)?;
                    }
                }
                steps.push(Step {
                    destination: dest.clone(),
                    before,
                    after,
                });
            }
        }
        if !citizen.targets.is_empty() {
            // Shared paths are replaced atomically. Clear obsolete paths first.
            steps.sort_by_key(|step| step.after.is_some());
        }
        Ok((steps, managed))
    }

    pub(crate) fn execute(&mut self, steps: Vec<Step>, mut next: crate::State) -> Result<()> {
        self.ready()?;
        detect::ensure_closed()?;
        for step in &steps {
            self.check(&step.destination, &step.before)?;
            for digest in [&step.before, &step.after].into_iter().flatten() {
                self.verified_blob(digest)?;
            }
        }
        let id = Uuid::new_v4().simple().to_string();
        let journal = Journal {
            id: id.clone(),
            steps,
            attempted: 0,
        };
        let mut started = self.state.clone();
        started.journal = Some(journal);
        self.save(started)?;
        let result = (|| -> Result<()> {
            let count = self
                .state
                .journal
                .as_ref()
                .context("Journal absent.")?
                .steps
                .len();
            for index in 0..count {
                detect::ensure_closed()?;
                let mut progress = self.state.clone();
                let journal = progress.journal.as_mut().context("Journal absent.")?;
                let step = journal.steps[index].clone();
                self.check(&step.destination, &step.before)?;
                journal.attempted = index + 1;
                self.save(progress)?;
                self.write_step(&id, index, &step, false)?;
            }
            let journal = self.state.journal.as_ref().context("Journal absent.")?;
            for step in &journal.steps {
                self.check(&step.destination, &step.after)?;
            }
            for entry in next.managed.values() {
                self.check(&entry.destination, &Some(entry.current.clone()))?;
            }
            next.journal = None;
            next.last_operation = Some(id);
            self.save(next)
        })();
        if let Err(failure) = result {
            match self.recover() {
                Ok(()) => bail!("{failure:#}\nÉtat précédent restauré."),
                Err(recovery) => bail!("{failure:#}\nRécupération en attente : {recovery:#}"),
            }
        }
        Ok(())
    }

    pub fn recover(&mut self) -> Result<()> {
        detect::ensure_closed()?;
        let journal = self
            .state
            .journal
            .clone()
            .context("Aucune opération en attente.")?;
        ensure!(
            journal.attempted <= journal.steps.len(),
            "Journal de récupération incohérent. Sauvegardes conservées."
        );
        for index in (0..journal.attempted).rev() {
            detect::ensure_closed()?;
            let step = &journal.steps[index];
            self.remove_temp(&journal.id, index, &step.destination)?;
            let path = self.resolve(&step.destination)?;
            let actual = paths::hash(&path)?;
            if actual == step.before {
                continue;
            }
            ensure!(actual == step.after,
                "Un changement externe bloque la restauration de {}. Le journal et les sauvegardes sont conservés.", path.display());
            self.write_step(&journal.id, index, step, true)?;
        }
        let mut previous = self.state.clone();
        previous.journal = None;
        self.save(previous)
    }

    pub(crate) fn check(&self, destination: &Destination, expected: &Option<String>) -> Result<()> {
        let path = self.resolve(destination)?;
        ensure!(
            paths::hash(&path)? == *expected,
            "Le fichier a changé : {}",
            path.display()
        );
        Ok(())
    }

    fn temporary(
        &self,
        operation: &str,
        index: usize,
        destination: &Destination,
    ) -> Result<PathBuf> {
        let (parent, _) = destination.relative.rsplit_once('/').unwrap_or(("", ""));
        let name = format!(".modshift-{operation}-{index}.tmp");
        self.resolve(&Destination {
            installation: destination.installation.clone(),
            relative: if parent.is_empty() {
                name
            } else {
                format!("{parent}/{name}")
            },
        })
    }

    fn remove_temp(&self, operation: &str, index: usize, destination: &Destination) -> Result<()> {
        let file = self.temporary(operation, index, destination)?;
        match fs::remove_file(file) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    fn write_step(&self, operation: &str, index: usize, step: &Step, reverse: bool) -> Result<()> {
        let (before, after) = if reverse {
            (&step.after, &step.before)
        } else {
            (&step.before, &step.after)
        };
        let path = self.resolve(&step.destination)?;
        let change = (|| -> Result<()> {
            self.check(&step.destination, before)?;
            if let Some(digest) = after {
                let blob = self.verified_blob(digest)?;
                fs::create_dir_all(path.parent().context("Dossier parent absent.")?)?;
                let temporary = self.temporary(operation, index, &step.destination)?;
                let mut file = OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&temporary)?;
                io::copy(&mut File::open(blob)?, &mut file)?;
                file.sync_all()?;
                drop(file);
                ensure!(
                    paths::hash(&temporary)?.as_ref() == Some(digest),
                    "Copie temporaire invalide."
                );
                self.check(&step.destination, before)?;
                if before.is_none() {
                    fs::hard_link(&temporary, &path)?;
                    fs::remove_file(&temporary)?;
                } else {
                    fs::rename(&temporary, &path)?;
                }
            } else if before.is_some() {
                fs::remove_file(&path)?;
            }
            self.check(&step.destination, after)
        })();
        change.with_context(|| format!("Écriture de {}", path.display()))
    }

    pub fn restore_quarantine(&mut self, id: &str) -> Result<()> {
        self.ready()?;
        detect::ensure_closed()?;
        let item: Quarantined = self
            .state
            .quarantine
            .iter()
            .find(|item| item.id == id)
            .cloned()
            .context("Élément de quarantaine introuvable.")?;
        ensure!(
            !self.state.managed.contains_key(&item.destination.key()),
            "Activez Vanilla avant de restaurer un fichier utilisé par un profil."
        );
        self.check(&item.destination, &item.replacement)?;
        self.verified_blob(&item.previous)?;
        let step = Step {
            destination: item.destination,
            before: item.replacement,
            after: Some(item.previous),
        };
        let mut next = self.state.clone();
        next.quarantine.retain(|entry| entry.id != id);
        self.execute(vec![step], next)
    }
}

#[cfg(test)]
pub(crate) fn interrupt_fixture(engine: &mut Engine) -> Result<()> {
    use std::io::Write;
    let id = engine.state.installations[0].id.clone();
    let hash = engine.store_file(&engine.data.parent().unwrap().join("replacement"))?;
    let steps: Vec<_> = ["a.rpf", "b.rpf"]
        .into_iter()
        .map(|name| Step {
            destination: Destination {
                installation: id.clone(),
                relative: name.into(),
            },
            before: None,
            after: Some(hash.clone()),
        })
        .collect();
    let mut interrupted = engine.state.clone();
    interrupted.journal = Some(Journal {
        id: "fixture".into(),
        steps: steps.clone(),
        attempted: 2,
    });
    engine.save(interrupted)?;
    engine.write_step("fixture", 0, &steps[0], false)?;
    let mut partial = File::create(engine.temporary("fixture", 1, &steps[1].destination)?)?;
    partial.write_all(b"replac")?;
    partial.sync_all()?;
    std::process::exit(77);
}
