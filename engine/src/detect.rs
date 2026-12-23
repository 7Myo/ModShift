use crate::{paths, Game, Installation};
use anyhow::{ensure, Result};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use sysinfo::{ProcessesToUpdate, System};
use uuid::Uuid;

pub fn validate(path: &Path) -> Result<(Game, PathBuf)> {
    let selected = paths::root(path)?;
    let app = selected.join("FiveM.app");
    let fivem = if selected
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("FiveM.app"))
    {
        selected.clone()
    } else {
        app
    };
    if fivem.is_dir() {
        let fivem = paths::root(&fivem)?;
        let ini = paths::target(&fivem, "CitizenFX.ini")?.is_file();
        let citizen = paths::target(&fivem, "citizen")?.is_dir();
        let launcher = fivem
            .parent()
            .is_some_and(|p| p.join("FiveM.exe").is_file());
        if (ini && citizen) || (launcher && (ini || citizen)) {
            return Ok((Game::FiveM, fivem));
        }
    }

    let legacy = paths::target(&selected, "GTA5.exe")?.is_file();
    let enhanced = paths::target(&selected, "GTA5_Enhanced.exe")?.is_file();
    ensure!(!(legacy && enhanced), "Les deux exécutables GTA V partagent ce dossier. Sélectionnez des dossiers d’installation distincts.");
    ensure!(
        legacy || enhanced,
        "Ce dossier ne contient pas une installation FiveM ou GTA V identifiable."
    );
    Ok((if legacy { Game::Legacy } else { Game::Enhanced }, selected))
}

fn push(found: &mut Vec<Installation>, path: &Path) {
    if let Ok((game, root)) = validate(path) {
        if !found
            .iter()
            .any(|entry| paths::equivalent(&entry.root, &root))
        {
            found.push(Installation {
                id: Uuid::new_v4().to_string(),
                game,
                root,
            });
        }
    }
}

pub fn discover() -> Vec<Installation> {
    let mut found = Vec::new();
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        push(&mut found, &PathBuf::from(&local).join("FiveM"));
    }
    #[cfg(windows)]
    windows_locations(&mut found);

    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    for (_, process) in system
        .processes()
        .iter()
        .filter(|(_, p)| game_process(&p.name().to_string_lossy()))
    {
        if let Some(parent) = process.exe().and_then(Path::parent) {
            push(&mut found, parent);
        }
    }

    let linked: Vec<_> = found
        .iter()
        .filter(|i| i.game == Game::FiveM)
        .filter_map(|i| linked_gtav(&i.root))
        .collect();
    for path in linked {
        push(&mut found, &path);
    }
    found
}

fn linked_gtav(fivem: &Path) -> Option<PathBuf> {
    let ini = fs::read_to_string(paths::target(fivem, "CitizenFX.ini").ok()?).ok()?;
    ini.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("IVPath"))
        .map(|(_, value)| PathBuf::from(value.trim().trim_matches('"')))
}

pub(crate) fn supports_client_mods(installation: &Installation) -> Result<()> {
    if installation.game == Game::FiveM {
        let linked = linked_gtav(&installation.root).and_then(|path| validate(&path).ok());
        ensure!(!matches!(linked, Some((Game::Enhanced, _))),
            "Ce client FiveM pointe vers GTA V Enhanced. ModShift réserve le déploiement client à FiveM Legacy.");
    }
    Ok(())
}

#[cfg(windows)]
fn windows_locations(found: &mut Vec<Installation>) {
    use winreg::{enums::*, RegKey};

    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let uninstall_path = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    if let Ok(uninstall) = user.open_subkey(uninstall_path) {
        uninstall_locations(found, &uninstall);
    }
    for key in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(programs) = env::var_os(key) {
            for title in [
                "Grand Theft Auto V",
                "Grand Theft Auto V Legacy",
                "Grand Theft Auto V Enhanced",
            ] {
                push(
                    found,
                    &PathBuf::from(&programs).join("Rockstar Games").join(title),
                );
            }
        }
    }
    for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
        for title in [
            "Grand Theft Auto V",
            "Grand Theft Auto V Legacy",
            "Grand Theft Auto V Enhanced",
        ] {
            let key_path = format!(r"SOFTWARE\Rockstar Games\{title}");
            if let Ok(key) = machine.open_subkey_with_flags(key_path, KEY_READ | view) {
                if let Ok(path) = key.get_value::<String, _>("InstallFolder") {
                    push(found, Path::new(&path));
                }
            }
        }
        if let Ok(uninstall) = machine.open_subkey_with_flags(uninstall_path, KEY_READ | view) {
            uninstall_locations(found, &uninstall);
        }
    }

    if let Ok(steam) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
        if let Ok(value) = steam.get_value::<String, _>("SteamPath") {
            let original = PathBuf::from(value);
            let mut libraries = vec![original.clone()];
            if let Ok(vdf) = fs::read_to_string(original.join("steamapps/libraryfolders.vdf")) {
                libraries.extend(
                    vdf.lines()
                        .filter_map(|line| quoted_value(line, "path"))
                        .map(PathBuf::from),
                );
            }
            for library in libraries {
                let apps = library.join("steamapps");
                for id in ["271590", "3240220"] {
                    if let Ok(manifest) =
                        fs::read_to_string(apps.join(format!("appmanifest_{id}.acf")))
                    {
                        if let Some(dir) = manifest
                            .lines()
                            .find_map(|line| quoted_value(line, "installdir"))
                        {
                            if paths::relative(&dir).is_ok() {
                                push(found, &apps.join("common").join(dir));
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(data) = env::var_os("ProgramData") {
        let manifest_dir = PathBuf::from(data).join("Epic/EpicGamesLauncher/Data/Manifests");
        if let Ok(entries) = fs::read_dir(manifest_dir) {
            for entry in entries
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "item"))
            {
                if let Ok(bytes) = fs::read(entry.path()) {
                    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                        if let Some(location) =
                            value.get("InstallLocation").and_then(|v| v.as_str())
                        {
                            push(found, Path::new(location));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
fn uninstall_locations(found: &mut Vec<Installation>, registry: &winreg::RegKey) {
    for name in registry.enum_keys().flatten() {
        if let Ok(entry) = registry.open_subkey(name) {
            let display = entry
                .get_value::<String, _>("DisplayName")
                .unwrap_or_default();
            if [
                "Grand Theft Auto V",
                "Grand Theft Auto V Legacy",
                "Grand Theft Auto V Enhanced",
                "FiveM",
            ]
            .iter()
            .any(|title| display.eq_ignore_ascii_case(title))
            {
                if let Ok(path) = entry.get_value::<String, _>("InstallLocation") {
                    push(found, Path::new(&path));
                }
            }
        }
    }
}

#[cfg(windows)]
fn quoted_value(line: &str, name: &str) -> Option<String> {
    let mut items = line.split('"');
    items.next()?;
    if !items.next()?.eq_ignore_ascii_case(name) {
        return None;
    }
    items.next()?;
    Some(items.next()?.replace(r"\\", r"\"))
}

fn game_process(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "gta5.exe"
            | "gta5_enhanced.exe"
            | "playgtav.exe"
            | "gtavlauncher.exe"
            | "fivem.exe"
            | "fivem_gtaprocess.exe"
            | "fivem_gameprocess.exe"
    ) || (name.starts_with("fivem_") && name.ends_with(".exe") && !name.contains("chromium"))
}

#[cfg(not(test))]
fn process_names() -> Vec<String> {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    system
        .processes()
        .values()
        .map(|p| p.name().to_string_lossy().into_owned())
        .collect()
}

// Unit tests operate on temporary clients, independent of the host session.
#[cfg(test)]
fn process_names() -> Vec<String> {
    Vec::new()
}

pub(crate) fn ensure_closed() -> Result<()> {
    check_processes(process_names())
}

fn check_processes(names: Vec<String>) -> Result<()> {
    let mut running: Vec<_> = names
        .into_iter()
        .filter(|name| game_process(name))
        .collect();
    running.sort_unstable();
    running.dedup();
    ensure!(
        running.is_empty(),
        "Fermez ces processus, puis réessayez : {}",
        running.join(", ")
    );
    Ok(())
}

#[test]
fn active_game_blocks_deployment() {
    for name in ["FiveM.exe", "FiveM_b3751_GTAProcess.exe", "GTA5.exe"] {
        assert!(check_processes(vec![name.into()]).is_err());
    }
    assert!(check_processes(vec!["ModShift.exe".into()]).is_ok());
}
