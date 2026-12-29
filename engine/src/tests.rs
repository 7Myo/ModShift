use super::*;
use std::io::Write;
use zip::{write::SimpleFileOptions, ZipWriter};

struct Fixture {
    temp: tempfile::TempDir,
    data: PathBuf,
    fivem: PathBuf,
    legacy: PathBuf,
    enhanced: PathBuf,
    fivem_id: String,
    legacy_id: String,
    engine: Engine,
}

impl Fixture {
    fn new() -> Result<Self> {
        let temp = tempfile::tempdir()?;
        let data = temp.path().join("store");
        let fivem = temp.path().join("client/FiveM.app");
        let legacy = temp.path().join("legacy");
        let enhanced = temp.path().join("enhanced");
        fs::create_dir_all(fivem.join("citizen"))?;
        fs::write(fivem.join("CitizenFX.ini"), b"[Game]\n")?;
        fs::create_dir_all(&legacy)?;
        fs::create_dir_all(&enhanced)?;
        fs::write(legacy.join("GTA5.exe"), b"synthetic executable marker")?;
        fs::write(
            enhanced.join("GTA5_Enhanced.exe"),
            b"synthetic executable marker",
        )?;

        fs::create_dir_all(&data)?;
        fs::write(
            data.join("state.json"),
            serde_json::to_vec(&State {
                initialized: true,
                ..State::default()
            })?,
        )?;
        let mut engine = Engine::open(&data)?;
        engine.set_installation(None, &fivem)?;
        engine.set_installation(None, &legacy)?;
        engine.set_installation(None, &enhanced)?;
        let fivem_id = engine.state.installations[0].id.clone();
        let legacy_id = engine.state.installations[1].id.clone();
        Ok(Self {
            temp,
            data,
            fivem,
            legacy,
            enhanced,
            fivem_id,
            legacy_id,
            engine,
        })
    }

    fn import_rpf(
        &mut self,
        profile: &str,
        filename: &str,
        marker: &str,
        replace: bool,
    ) -> Result<ImportResult> {
        let file = self.temp.path().join(filename);
        write_fivem(&file, marker, filename, "weapons.ytd")?;
        let preview = self.engine.preview_import(&[file])?;
        assert_eq!(preview.candidates[0].rule.kind, "Textures FiveM");
        self.engine
            .commit_import(profile, &[deploy(0, &self.fivem_id, "")], replace)
    }
}

fn deploy(id: usize, installation: &str, relative: &str) -> Selection {
    Selection {
        id,
        action: ImportAction::Deploy {
            installation: installation.into(),
            relative: relative.into(),
        },
    }
}

fn rpf_fixture(marker: &str, stem: &str, target: &str) -> Vec<u8> {
    let guid = if marker == "first" {
        "d627eea4-0b3d-41c5-8535-f6cc81fa1234"
    } else {
        "1435bbea-7aa9-4666-b1a3-399a70dad23a"
    };
    let xml = format!(
        r#"<package target="Five" id="{{{guid}}}"><metadata><name>{stem}</name><version><major>1</major><minor>0</minor></version><author><displayName>Fixture</displayName></author><description>{marker}</description></metadata><content><archive path="x64v.rpf"><add source="texture.ytd">models/{target}</add></archive></content></package>"#
    );
    let names = b"\0assembly.xml\0content\0texture.ytd\0";
    let mut rpf = Vec::new();
    let mut push = |v: u32| rpf.extend(v.to_le_bytes());
    for property in [0x52504637, 4, names.len() as u32, 0x4e45504f] {
        push(property);
    }
    for property in [
        0,
        0x7fffff00,
        1,
        2,
        1,
        256,
        xml.len() as u32,
        0,
        14,
        0x7fffff00,
        3,
        1,
        22,
        512,
        7,
        0,
    ] {
        push(property);
    }
    rpf.extend(names);
    rpf.resize(512, 0);
    rpf.extend(xml.bytes());
    rpf.resize(1024, 0);
    rpf.extend(b"fixture");
    rpf
}

fn write_fivem(path: &Path, marker: &str, filename: &str, target: &str) -> Result<()> {
    fs::write(path, rpf_fixture(marker, filename, target))?;
    Ok(())
}

#[test]
fn zip_detection_import_and_storage() -> Result<()> {
    let mut f = Fixture::new()?;
    let profile = f.engine.create_profile("RP")?;
    let zip = f.temp.path().join("nom-sans-indice.zip");
    let mut archive = ZipWriter::new(File::create(&zip)?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    archive.start_file("wrapper/visual.rpf", options)?;
    let pack = rpf_fixture("first", "visual", "visual.ytd");
    archive.write_all(&pack)?;
    archive.start_file("extras/look.ini", options)?;
    archive.write_all(b"Techniques=Example@Fixture.fx\n[Fixture.fx]\nEffect=0\n")?;
    archive.start_file("extras/settings.ini", options)?;
    archive.write_all(b"[GENERAL]\nPresetPath=other.ini\n")?;
    archive.finish()?;
    let preview = f.engine.preview_import(std::slice::from_ref(&zip))?;
    assert_eq!(
        preview.candidates[0].rule.destination.as_deref(),
        Some("mods/visual.rpf")
    );
    assert_eq!(preview.candidates[1].rule.kind, "Preset ReShade");
    assert_eq!(preview.candidates[2].rule.kind, "À identifier");
    let choices = [
        deploy(0, &f.fivem_id, ""),
        deploy(1, &f.legacy_id, "ModShift/ReShadePreset.ini"),
        Selection {
            id: 2,
            action: ImportAction::Keep,
        },
    ];
    assert_eq!(f.engine.commit_import(&profile, &choices, false)?.added, 3);
    fs::remove_file(zip)?;
    f.engine.activate(Some(&profile))?;
    assert_eq!(fs::read(f.fivem.join("mods/visual.rpf"))?, pack);
    assert!(f.legacy.join("ModShift/ReShadePreset.ini").is_file());
    assert!(!f.legacy.join("settings.ini").exists());
    Ok(())
}

#[test]
fn detects_separate_installations_and_refuses_nested_aliases() -> Result<()> {
    let mut f = Fixture::new()?;
    assert_eq!(detect::validate(f.fivem.parent().unwrap())?.0, Game::FiveM);
    assert_eq!(detect::validate(&f.legacy)?.0, Game::Legacy);
    assert_eq!(detect::validate(&f.enhanced)?.0, Game::Enhanced);
    assert!(f.engine.set_installation(None, &f.fivem).is_err());
    let replacement = f.temp.path().join("legacy-new");
    fs::create_dir(&replacement)?;
    fs::write(replacement.join("GTA5.exe"), b"fake")?;
    f.engine
        .set_installation(Some(&f.legacy_id), &replacement)?;
    assert_eq!(f.engine.installation(&f.legacy_id)?.game, Game::Legacy);
    Ok(())
}

#[test]
fn blocks_zip_traversal_links_duplicates_and_ratio() -> Result<()> {
    let mut f = Fixture::new()?;
    let file = f.temp.path().join("case.zip");
    for name in [
        "../outside.rpf",
        "prefix/../../outside.rpf",
        "C:/outside.rpf",
        "mods/CON.rpf",
        "mods/a.rpf:ads",
        "mods//x.rpf",
    ] {
        let mut zip = ZipWriter::new(File::create(&file)?);
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(b"test")?;
        zip.finish()?;
        assert!(
            f.engine
                .preview_import(std::slice::from_ref(&file))
                .is_err(),
            "{name}"
        );
    }
    let mut zip = ZipWriter::new(File::create(&file)?);
    zip.add_symlink(
        "mods/link.rpf",
        "../../other.rpf",
        SimpleFileOptions::default(),
    )?;
    zip.finish()?;
    assert!(f
        .engine
        .preview_import(std::slice::from_ref(&file))
        .is_err());
    let mut zip = ZipWriter::new(File::create(&file)?);
    for name in ["mods/file.rpf", "mods/FILE.RPF"] {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(b"fixture")?;
    }
    zip.finish()?;
    assert!(f
        .engine
        .preview_import(std::slice::from_ref(&file))
        .is_err());
    let mut zip = ZipWriter::new(File::create(&file)?);
    zip.start_file(
        "large.txt",
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    zip.write_all(&vec![b'a'; 3 * 1024 * 1024])?;
    zip.finish()?;
    assert!(f.engine.preview_import(&[file]).is_err());
    Ok(())
}

#[test]
fn server_resource_and_unknown_packs_stay_in_library() -> Result<()> {
    let mut f = Fixture::new()?;
    let dir = f.temp.path().join("resource");
    fs::create_dir(&dir)?;
    fs::write(
        dir.join("fxmanifest.lua"),
        b"fx_version 'cerulean'\ngame 'gta5'\n",
    )?;
    fs::write(dir.join("asset.ytd"), b"synthetic texture")?;
    fs::write(dir.join("BlueFX.ini"), b"[General]\nOption=1")?;
    let preview = f.engine.preview_import(&[dir])?;
    assert!(preview
        .candidates
        .iter()
        .all(|c| c.rule.kind == "Ressource serveur"));
    let profile = f.engine.create_profile("RP")?;
    assert!(f
        .engine
        .commit_import(
            &profile,
            &[deploy(0, &f.fivem_id, "mods/random.lua")],
            false
        )
        .is_err());
    assert!(f.engine.activate(Some(&profile)).is_err());
    Ok(())
}

#[test]
fn conflicts_include_same_asset_from_distinct_rpfs() -> Result<()> {
    let mut f = Fixture::new()?;
    let profile = f.engine.create_profile("RP")?;
    assert_eq!(f.import_rpf(&profile, "a.rpf", "first", false)?.added, 1);
    let result = f.import_rpf(&profile, "b.rpf", "second", false)?;
    assert_eq!(result.added, 0);
    assert_eq!(result.conflicts.len(), 1);
    assert_eq!(
        f.engine
            .commit_import(&profile, &[deploy(0, &f.fivem_id, "")], true)?
            .added,
        1
    );
    assert_eq!(f.engine.state.profiles[0].entries[0].name, "b.rpf");
    Ok(())
}

#[test]
fn switches_rp_to_gunfight_to_vanilla_restoring_original() -> Result<()> {
    let mut f = Fixture::new()?;
    let rp = f.engine.create_profile("RP")?;
    let gunfight = f.engine.create_profile("Gunfight")?;
    f.import_rpf(&rp, "visual.rpf", "first", false)?;
    f.import_rpf(&gunfight, "visual.rpf", "second", false)?;

    let destination = "x64/audio/sfx/RESIDENT.rpf";
    let original = f.legacy.join(destination);
    fs::create_dir_all(original.parent().unwrap())?;
    fs::write(&original, b"launcher original")?;
    let gta_rpf = f.temp.path().join("RESIDENT.rpf");
    let mut generic = rpf_fixture("first", "audio", "visual.ytd");
    generic[512] = b'!';
    fs::write(&gta_rpf, &generic)?;
    let preview = f.engine.preview_import(&[gta_rpf])?;
    assert_eq!(preview.candidates[0].rule.kind, "Archive RPF");
    assert_eq!(
        f.engine
            .commit_import(&rp, &[deploy(0, &f.legacy_id, destination)], false)?
            .added,
        1
    );
    f.engine.activate(Some(&rp))?;
    assert_eq!(f.engine.snapshot().active.as_deref(), Some(rp.as_str()));
    assert_eq!(fs::read(&original)?, generic);

    let installed = f.fivem.join("mods/visual.rpf");
    assert_eq!(
        fs::read(&installed)?,
        rpf_fixture("first", "visual.rpf", "weapons.ytd")
    );
    f.engine.activate(Some(&gunfight))?;
    assert_eq!(
        f.engine.snapshot().active.as_deref(),
        Some(gunfight.as_str())
    );
    assert_eq!(fs::read(&original)?, b"launcher original");
    assert_eq!(
        fs::read(&installed)?,
        rpf_fixture("second", "visual.rpf", "weapons.ytd")
    );

    f.engine.activate(None)?;
    assert!(!installed.exists());
    assert!(f.engine.snapshot().active.is_none());
    assert_eq!(fs::read(&original)?, b"launcher original");
    Ok(())
}

#[test]
fn stops_on_external_change_and_missing_backup() -> Result<()> {
    let mut f = Fixture::new()?;
    let profile = f.engine.create_profile("RP")?;
    f.import_rpf(&profile, "visual.rpf", "first", false)?;
    let installed = f.fivem.join("mods/visual.rpf");
    fs::create_dir_all(installed.parent().unwrap())?;
    fs::write(&installed, b"unmanaged")?;
    assert!(f.engine.activate(Some(&profile)).is_err());
    assert_eq!(fs::read(&installed)?, b"unmanaged");
    fs::remove_file(&installed)?;
    f.engine.activate(Some(&profile))?;
    fs::write(&installed, b"changed externally")?;
    assert!(f.engine.activate(None).is_err());
    assert_eq!(fs::read(&installed)?, b"changed externally");
    fs::write(
        &installed,
        rpf_fixture("first", "visual.rpf", "weapons.ytd"),
    )?;
    let managed = f.engine.state.managed.values().next().unwrap();
    fs::remove_file(f.engine.blob(&managed.current)?)?;
    assert!(f.engine.activate(None).is_err());
    assert!(installed.exists());
    Ok(())
}

#[cfg(windows)]
#[test]
fn locked_file_rolls_back_an_earlier_write() -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut f = Fixture::new()?;
    let path_a = f.fivem.join("a.rpf");
    let path_b = f.fivem.join("b.rpf");
    fs::write(&path_b, b"original")?;
    let replacement = f.temp.path().join("replacement");
    fs::write(&replacement, b"replacement")?;
    let before = f.engine.store_file(&path_b)?;
    let after = f.engine.store_file(&replacement)?;
    let locked = OpenOptions::new().read(true).share_mode(1).open(&path_b)?;
    let destination = |name: &str| Destination {
        installation: f.fivem_id.clone(),
        relative: name.into(),
    };
    let steps = vec![
        transaction::Step {
            destination: destination("a.rpf"),
            before: None,
            after: Some(after.clone()),
        },
        transaction::Step {
            destination: destination("b.rpf"),
            before: Some(before),
            after: Some(after),
        },
    ];
    let next = f.engine.state.clone();
    assert!(f.engine.execute(steps, next).is_err());
    assert!(!f.engine.snapshot().pending);
    assert!(!path_a.exists());
    assert_eq!(fs::read(&path_b)?, b"original");
    drop(locked);
    Ok(())
}

#[test]
fn killed_worker() -> Result<()> {
    let Some(sandbox) = std::env::var_os("MODSHIFT_INTERRUPTION_FIXTURE") else {
        return Ok(());
    };
    let data = PathBuf::from(sandbox);
    let mut engine = Engine::open(&data)?;
    transaction::interrupt_fixture(&mut engine)
}

#[test]
fn recovers_after_real_process_exit_during_copy() -> Result<()> {
    let f = Fixture::new()?;
    let marker = f.temp.path().join("replacement");
    fs::write(marker, b"replacement")?;
    let root = f.fivem.clone();
    let data = f.data.clone();
    drop(f.engine);
    let status = std::process::Command::new(std::env::current_exe()?)
        .args(["--exact", "tests::killed_worker"])
        .env("MODSHIFT_INTERRUPTION_FIXTURE", &data)
        .status()?;
    assert_eq!(status.code(), Some(77));
    assert!(root.join("a.rpf").is_file());
    assert!(root.join(".modshift-fixture-1.tmp").is_file());
    let mut reopened = Engine::open(&data)?;
    assert!(reopened.snapshot().pending);
    assert!(reopened.snapshot().active.is_none());
    reopened.recover()?;
    assert!(!reopened.snapshot().pending);
    assert!(!root.join("a.rpf").exists());
    assert!(!root.join(".modshift-fixture-1.tmp").exists());
    Ok(())
}

#[test]
fn clean_all_preserves_data_and_restores_quarantine() -> Result<()> {
    let mut f = Fixture::new()?;
    let p = f.engine.create_profile("RP")?;
    f.import_rpf(&p, "active.rpf", "first", false)?;
    f.engine.activate(Some(&p))?;
    fs::write(f.fivem.join("mods/manual.rpf"), b"manual")?;
    fs::write(f.fivem.join("mods/other.ini"), b"settings")?;
    fs::write(f.fivem.join("mods/shortcut.lnk"), b"shortcut")?;
    fs::create_dir_all(f.fivem.join("saves"))?;
    fs::write(f.fivem.join("saves/save.sav"), b"save")?;
    let preview = f.engine.preview_clean(&f.fivem_id, None)?;
    assert_eq!(preview.managed_changes, 1);
    let selected: Vec<_> = preview
        .findings
        .iter()
        .filter(|x| x.selectable)
        .map(|x| x.id.clone())
        .collect();
    assert_eq!(selected.len(), 1);
    f.engine.commit_clean(&preview.token, &selected)?;
    assert!(!f.fivem.join("mods/active.rpf").exists());
    assert!(!f.fivem.join("mods/manual.rpf").exists());
    assert_eq!(fs::read(f.fivem.join("mods/other.ini"))?, b"settings");
    assert_eq!(fs::read(f.fivem.join("mods/shortcut.lnk"))?, b"shortcut");
    assert_eq!(fs::read(f.fivem.join("saves/save.sav"))?, b"save");
    assert_eq!(f.engine.state.profiles[0].entries.len(), 1);
    let quarantined = f.engine.state.quarantine[0].id.clone();
    f.engine.restore_quarantine(&quarantined)?;
    assert_eq!(fs::read(f.fivem.join("mods/manual.rpf"))?, b"manual");
    Ok(())
}

#[test]
fn clean_reference_matches_edition_and_executable_and_restores_original() -> Result<()> {
    let mut f = Fixture::new()?;
    let reference = f.temp.path().join("clean-reference");
    fs::create_dir(&reference)?;
    fs::write(reference.join("GTA5.exe"), b"old version")?;
    assert!(f
        .engine
        .preview_clean(&f.legacy_id, Some(&reference))
        .is_err());
    fs::copy(f.legacy.join("GTA5.exe"), reference.join("GTA5.exe"))?;
    fs::write(reference.join("common.rpf"), b"clean")?;
    fs::write(f.legacy.join("common.rpf"), b"manual")?;
    fs::write(reference.join("settings.xml"), b"old settings")?;
    fs::write(f.legacy.join("settings.xml"), b"current settings")?;
    let preview = f.engine.preview_clean(&f.legacy_id, Some(&reference))?;
    assert!(preview.verified_reference);
    let selected: Vec<_> = preview
        .findings
        .iter()
        .filter(|item| item.selectable)
        .map(|item| item.id.clone())
        .collect();
    assert_eq!(selected.len(), 1);
    f.engine.commit_clean(&preview.token, &selected)?;
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"clean");
    assert_eq!(
        fs::read(f.legacy.join("settings.xml"))?,
        b"current settings"
    );
    let quarantined = f.engine.state.quarantine[0].id.clone();
    f.engine.restore_quarantine(&quarantined)?;
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"manual");
    assert!(f.engine.state.quarantine.is_empty());
    Ok(())
}

#[test]
fn layer_png_requires_format_and_explicit_destination() -> Result<()> {
    let mut f = Fixture::new()?;
    let profile = f.engine.create_profile("Layer")?;
    let layer = f.temp.path().join("custom.png");
    let fake = f.temp.path().join("Layer.png");
    fs::write(&fake, b"not an image")?;
    let mut image = Vec::new();
    let fixture = "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000b49444154789c636000020000050001a5f645400000000049454e44ae426082";
    for pair in fixture.as_bytes().as_chunks::<2>().0 {
        image.push(u8::from_str_radix(std::str::from_utf8(pair)?, 16)?);
    }
    fs::write(&layer, &image)?;
    let preview = f.engine.preview_import(&[layer, fake])?;
    assert_eq!(preview.candidates[0].rule.kind, "Image PNG");
    assert_eq!(preview.candidates[1].rule.kind, "À identifier");
    assert!(preview.candidates[0].rule.destination.is_none());
    assert!(f
        .engine
        .commit_import(
            &profile,
            &[deploy(0, &f.legacy_id, "textures/other.png")],
            false
        )
        .is_err());
    let relative = "ModShift/Textures/Layer.png";
    f.engine
        .commit_import(&profile, &[deploy(0, &f.legacy_id, relative)], false)?;
    f.engine.activate(Some(&profile))?;
    assert_eq!(fs::read(f.legacy.join(relative))?, image);
    f.engine.activate(None)?;
    assert!(!f.legacy.join(relative).exists());
    Ok(())
}

#[test]
fn enhanced_link_blocks_fivem_deployment() -> Result<()> {
    let mut f = Fixture::new()?;
    let profile = f.engine.create_profile("RP")?;
    f.import_rpf(&profile, "visual.rpf", "first", false)?;
    fs::write(
        f.fivem.join("CitizenFX.ini"),
        format!("[Game]\nIVPath={}\n", f.enhanced.display()),
    )?;
    let error = f.engine.activate(Some(&profile)).unwrap_err();
    assert!(error.to_string().contains("Enhanced"));
    assert!(!f.fivem.join("mods/visual.rpf").exists());
    Ok(())
}

#[test]
fn direct_install_conflict_duplicates_undo_and_persistence() -> Result<()> {
    let mut f = Fixture::new()?;
    let folder = f.temp.path().join("mods");
    fs::create_dir(&folder)?;
    let input = f.temp.path().join("texture.ytd");
    fs::write(&input, b"new texture")?;
    f.engine
        .edit_profile(None, "Mon jeu", Some(&folder), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    f.engine.preview_import(std::slice::from_ref(&input))?;
    f.engine.install_direct(&id, false)?;
    assert_eq!(fs::read(folder.join("texture.ytd"))?, b"new texture");
    f.engine.preview_import(std::slice::from_ref(&input))?;
    let duplicate = serde_json::to_value(f.engine.install_direct(&id, false)?)?;
    assert_eq!(duplicate["duplicates"], 1);
    assert!(!f.engine.state.undo.is_empty());
    f.engine.undo_direct()?;
    assert!(!folder.join("texture.ytd").exists());
    fs::write(folder.join("texture.ytd"), b"original")?;
    f.engine.preview_import(std::slice::from_ref(&input))?;
    let conflict = serde_json::to_value(f.engine.install_direct(&id, false)?)?;
    assert_eq!(conflict["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(fs::read(folder.join("texture.ytd"))?, b"original");
    f.engine.install_direct(&id, true)?;
    drop(f.engine);
    let mut reopened = Engine::open(&f.data)?;
    assert_eq!(reopened.state.selected.as_deref(), Some(id.as_str()));
    reopened.undo_direct()?;
    assert_eq!(fs::read(folder.join("texture.ytd"))?, b"original");
    reopened.delete_profile(&id)?;
    assert!(folder.join("texture.ytd").exists());
    Ok(())
}

#[test]
fn direct_refuses_stale_confirmation_and_external_changes_on_undo() -> Result<()> {
    let mut f = Fixture::new()?;
    let folder = f.temp.path().join("mods");
    fs::create_dir(&folder)?;
    let input = f.temp.path().join("a.txt");
    fs::write(&input, b"incoming")?;
    fs::write(folder.join("a.txt"), b"before")?;
    f.engine.edit_profile(None, "Test", Some(&folder), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    f.engine.preview_import(std::slice::from_ref(&input))?;
    f.engine.install_direct(&id, false)?;
    fs::write(folder.join("a.txt"), b"changed")?;
    assert!(f.engine.install_direct(&id, true).is_err());
    f.engine.preview_import(std::slice::from_ref(&input))?;
    f.engine.install_direct(&id, false)?;
    f.engine.install_direct(&id, true)?;
    fs::write(folder.join("a.txt"), b"external")?;
    assert!(f.engine.undo_direct().is_err());
    assert_eq!(fs::read(folder.join("a.txt"))?, b"external");
    Ok(())
}

#[test]
fn direct_profile_validation_duplication_and_legacy_migration() -> Result<()> {
    let mut f = Fixture::new()?;
    let id = f.engine.create_profile("Ancien profil")?;
    assert!(f.engine.state.profiles[0].folder.is_none());
    assert!(f
        .engine
        .edit_profile(None, "Bad", Some(&f.data), false)
        .is_err());
    f.engine
        .edit_profile(Some(&id), "Ancien profil", Some(&f.legacy), false)?;
    f.engine.edit_profile(Some(&id), "Copie", None, true)?;
    assert_eq!(f.engine.state.profiles.len(), 2);
    assert_ne!(f.engine.state.selected.as_deref(), Some(id.as_str()));
    f.engine.select_profile(&id)?;
    drop(f.engine);
    let reopened = Engine::open(&f.data)?;
    assert_eq!(reopened.state.profiles.len(), 2);
    assert_eq!(reopened.state.selected.as_deref(), Some(id.as_str()));
    Ok(())
}

#[test]
fn direct_zip_multi_file_install_and_safe_target_validation() -> Result<()> {
    let mut f = Fixture::new()?;
    let folder = f.temp.path().join("mods");
    fs::create_dir(&folder)?;
    f.engine
        .edit_profile(None, "Archive", Some(&folder), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    let archive = f.temp.path().join("pack.zip");
    let mut zip = ZipWriter::new(File::create(&archive)?);
    zip.start_file("textures/a.ytd", SimpleFileOptions::default())?;
    zip.write_all(b"texture")?;
    zip.start_file("readme.txt", SimpleFileOptions::default())?;
    zip.write_all(b"instructions")?;
    zip.finish()?;
    f.engine.preview_import(&[archive])?;
    let result = serde_json::to_value(f.engine.install_direct(&id, false)?)?;
    assert_eq!(result["installed"], 2);
    assert_eq!(fs::read(folder.join("textures/a.ytd"))?, b"texture");
    f.engine.undo_direct()?;
    assert!(!folder.join("textures/a.ytd").exists());
    assert!(!folder.join("readme.txt").exists());
    let target = f.temp.path().join("file.txt");
    fs::write(&target, b"not a folder")?;
    assert!(f
        .engine
        .edit_profile(None, "Invalid", Some(&target), false)
        .is_err());
    Ok(())
}

#[test]
fn reads_pre_glass_catalog_without_new_fields() -> Result<()> {
    let f = Fixture::new()?;
    let data = f.data.clone();
    drop(f.engine);
    let path = data.join("state.json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
    old.as_object_mut().unwrap().remove("selected");
    old.as_object_mut().unwrap().remove("undo");
    fs::write(path, serde_json::to_vec(&old)?)?;
    let engine = Engine::open(&data)?;
    assert_eq!(engine.state.installations.len(), 3);
    assert!(engine.state.selected.is_none());
    assert!(engine.state.undo.is_empty());
    Ok(())
}

#[test]
fn folder_replaced_by_file_cannot_be_opened_as_profile_folder() -> Result<()> {
    let mut f = Fixture::new()?;
    let folder = f.temp.path().join("mods");
    fs::create_dir(&folder)?;
    f.engine
        .edit_profile(None, "Folder", Some(&folder), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    fs::remove_dir(&folder)?;
    fs::write(&folder, b"not a directory")?;
    assert!(f.engine.profile_folder(&id).is_err());
    Ok(())
}

#[test]
fn rejects_corrupt_recovery_catalog_without_panic() -> Result<()> {
    let f = Fixture::new()?;
    let data = f.data.clone();
    drop(f.engine);
    let path = data.join("state.json");
    let mut state: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
    state["journal"] = serde_json::json!({"id":"corrupt", "steps":[], "attempted":1});
    fs::write(&path, serde_json::to_vec(&state)?)?;
    assert!(Engine::open(&data).is_err());
    assert!(path.exists());
    Ok(())
}

#[test]
fn missing_undo_backup_is_rejected_before_any_target_write() -> Result<()> {
    let mut f = Fixture::new()?;
    f.engine
        .edit_profile(None, "Safe", Some(&f.legacy), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    let source = f.temp.path().join("bundle");
    fs::create_dir(&source)?;
    for name in ["a.ytd", "b.ytd"] {
        fs::write(source.join(name), b"new")?;
        fs::write(f.legacy.join(name), name.as_bytes())?;
    }
    f.engine.preview_import(&[source])?;
    f.engine.install_direct(&id, false)?;
    f.engine.install_direct(&id, true)?;
    let hash = f.engine.state.undo[0].before.clone().unwrap();
    fs::remove_file(f.engine.blob(&hash)?)?;
    assert!(f.engine.undo_direct().is_err());
    assert!(f.engine.state.journal.is_none());
    for name in ["a.ytd", "b.ytd"] {
        assert_eq!(fs::read(f.legacy.join(name))?, b"new");
    }
    let internal = f.engine.state.undo[0].destination.installation.clone();
    assert!(f
        .engine
        .set_installation(Some(&internal), &f.enhanced)
        .is_err());
    Ok(())
}

#[test]
fn rejects_zip_metadata_limits_before_extraction() -> Result<()> {
    let mut f = Fixture::new()?;
    let archive = f.temp.path().join("excess.zip");
    let mut end = vec![0; 22];
    end[..4].copy_from_slice(b"PK\x05\x06");
    end[8..10].copy_from_slice(&6001_u16.to_le_bytes());
    end[10..12].copy_from_slice(&6001_u16.to_le_bytes());
    fs::write(&archive, &end)?;
    assert!(f
        .engine
        .preview_import(std::slice::from_ref(&archive))
        .is_err());
    end[8..12].fill(0);
    end[12..16].copy_from_slice(&(32_u32 * 1024 * 1024).to_le_bytes());
    fs::write(&archive, &end)?;
    assert!(f.engine.preview_import(&[archive]).is_err());
    assert!(f.engine.draft.is_none());
    Ok(())
}

#[test]
fn changing_profile_folder_keeps_undo_bound_to_original_folder() -> Result<()> {
    let mut f = Fixture::new()?;
    f.engine
        .edit_profile(None, "Move", Some(&f.legacy), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    let source = f.temp.path().join("a.ytd");
    fs::write(&source, b"mod")?;
    f.engine.preview_import(std::slice::from_ref(&source))?;
    f.engine.install_direct(&id, false)?;
    f.engine
        .edit_profile(Some(&id), "Move", Some(&f.enhanced), false)?;
    f.engine.undo_direct()?;
    assert!(!f.legacy.join("a.ytd").exists());
    assert!(!f.enhanced.join("a.ytd").exists());
    f.engine.preview_import(&[source])?;
    f.engine.install_direct(&id, false)?;
    assert_eq!(fs::read(f.enhanced.join("a.ytd"))?, b"mod");
    assert!(!f.legacy.join("a.ytd").exists());
    Ok(())
}

fn synthetic_rpf(marker: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for value in [0x52504637_u32, 1, 1, 0, 0, 0x7fffff00, 1, 0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(0);
    bytes.extend(marker.as_bytes());
    bytes
}

fn mod_matrix_case(category: &str, gta_destination: &str, asset: &str) -> Result<()> {
    for game in [Game::FiveM, Game::Legacy, Game::Enhanced] {
        let mut f = Fixture::new()?;
        let root = match game {
            Game::FiveM => f.fivem.clone(),
            Game::Legacy => f.legacy.clone(),
            Game::Enhanced => f.enhanced.clone(),
        };
        let executable = match game {
            Game::FiveM => "CitizenFX.ini",
            Game::Legacy => "GTA5.exe",
            Game::Enhanced => "GTA5_Enhanced.exe",
        };
        let executable_before = fs::read(root.join(executable))?;
        let vanilla = root.join("update/update.rpf");
        fs::create_dir_all(vanilla.parent().unwrap())?;
        let vanilla_bytes = synthetic_rpf("vanilla game data");
        fs::write(&vanilla, &vanilla_bytes)?;
        fs::create_dir_all(root.join("profiles"))?;
        fs::write(root.join("profiles/SGTA50000"), b"personal save")?;
        let destination = if game == Game::FiveM {
            format!("mods/{category}.rpf")
        } else {
            gta_destination.to_owned()
        };
        let target = root.join(&destination);
        fs::create_dir_all(target.parent().unwrap())?;
        let original = synthetic_rpf("previous mod");
        fs::write(&target, &original)?;
        let incoming = if game == Game::FiveM {
            rpf_fixture(category, category, asset)
        } else {
            synthetic_rpf(category)
        };
        let zip_path = f.temp.path().join(format!("{category}.zip"));
        let mut zip = ZipWriter::new(File::create(&zip_path)?);
        zip.start_file(&destination, SimpleFileOptions::default())?;
        zip.write_all(&incoming)?;
        let extra = format!("ModShift/{category}.txt");
        zip.start_file(&extra, SimpleFileOptions::default())?;
        zip.write_all(b"Synthetic fixture. No copyrighted game content.")?;
        zip.finish()?;
        f.engine.edit_profile(None, category, Some(&root), false)?;
        let id = f.engine.state.selected.clone().unwrap();
        f.engine.preview_import(std::slice::from_ref(&zip_path))?;
        let preview = serde_json::to_value(f.engine.install_direct(&id, false)?)?;
        assert_eq!(preview["installed"], 0, "{category} {game:?}");
        assert_eq!(fs::read(&target)?, original);
        assert_eq!(preview["conflicts"].as_array().unwrap().len(), 1);
        let installed = serde_json::to_value(f.engine.install_direct(&id, true)?)?;
        assert_eq!(installed["installed"], 2);
        assert_eq!(fs::read(&target)?, incoming);
        assert_eq!(paths::hash(&target)?, Some(f.engine.store_file(&target)?));
        f.engine.preview_import(&[zip_path])?;
        let duplicates = serde_json::to_value(f.engine.install_direct(&id, false)?)?;
        assert_eq!(duplicates["duplicates"], 2);
        drop(f.engine);
        let mut engine = Engine::open(&f.data)?;
        assert_eq!(engine.state.selected.as_deref(), Some(id.as_str()));
        engine.undo_direct()?;
        assert_eq!(fs::read(&target)?, original);
        assert!(!root.join(&extra).exists());
        assert_eq!(fs::read(&vanilla)?, vanilla_bytes);
        assert_eq!(fs::read(root.join(executable))?, executable_before);
        assert_eq!(fs::read(root.join("profiles/SGTA50000"))?, b"personal save");
        println!("PASS {category} {game:?}: conflict, install, exact bytes, duplicate, restart, undo, vanilla and save preserved");
    }
    Ok(())
}

#[test]
fn matrix_tracer_pack() -> Result<()> {
    mod_matrix_case("tracers", "mods/update/update.rpf", "tracerfx.ytd")
}
#[test]
fn matrix_bloodfx_pack() -> Result<()> {
    mod_matrix_case("bloodfx", "mods/update/update.rpf", "bloodfx.ytd")
}
#[test]
fn matrix_weapon_replacement() -> Result<()> {
    mod_matrix_case("weapons", "mods/x64e.rpf", "weapons.ytd")
}
#[test]
fn matrix_sound_pack() -> Result<()> {
    mod_matrix_case(
        "soundpack",
        "mods/x64/audio/sfx/WEAPONS_PLAYER.rpf",
        "audio/weapons.awc",
    )
}
#[test]
fn matrix_graphics_pack() -> Result<()> {
    mod_matrix_case("graphics", "mods/update/update.rpf", "visual.ytd")
}
#[test]
fn matrix_texture_pack() -> Result<()> {
    mod_matrix_case("textures", "mods/x64v.rpf", "texture.ytd")
}

#[test]
fn client_pack_is_routed_to_fivem_mods_and_conflicting_assets_are_rejected() -> Result<()> {
    let mut f = Fixture::new()?;
    f.engine
        .edit_profile(None, "FiveM", Some(&f.fivem), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    let first = f.temp.path().join("tracers.rpf");
    let second = f.temp.path().join("other-tracers.rpf");
    write_fivem(&first, "first", "tracers", "tracer.ytd")?;
    write_fivem(&second, "second", "tracers2", "tracer.ytd")?;
    f.engine.preview_import(&[first.clone(), second])?;
    assert!(f.engine.install_direct(&id, false).is_err());
    assert!(!f.fivem.join("mods/tracers.rpf").exists());
    f.engine.preview_import(std::slice::from_ref(&first))?;
    f.engine.install_direct(&id, false)?;
    assert_eq!(
        fs::read(f.fivem.join("mods/tracers.rpf"))?,
        fs::read(&first)?
    );
    assert!(!f.fivem.join("tracers.rpf").exists());
    let conflicting = f.temp.path().join("conflicting.rpf");
    write_fivem(&conflicting, "second", "conflict", "tracer.ytd")?;
    f.engine.preview_import(&[conflicting])?;
    assert!(f.engine.install_direct(&id, false).is_err());
    assert!(!f.fivem.join("mods/conflicting.rpf").exists());
    f.engine.undo_direct()?;
    f.engine
        .edit_profile(Some(&id), "GTA", Some(&f.legacy), false)?;
    f.engine.preview_import(&[first])?;
    assert!(f.engine.install_direct(&id, false).is_err());
    Ok(())
}

#[test]
fn unsupported_installers_are_not_reported_as_successful_installs() -> Result<()> {
    let mut f = Fixture::new()?;
    f.engine
        .edit_profile(None, "Mods", Some(&f.legacy), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    for extension in ["rar", "7z", "oiv"] {
        let source = f.temp.path().join(format!("pack.{extension}"));
        fs::write(&source, b"unsupported archive fixture")?;
        f.engine.preview_import(std::slice::from_ref(&source))?;
        assert!(f.engine.install_direct(&id, false).is_err());
        assert!(!f.legacy.join(source.file_name().unwrap()).exists());
    }
    Ok(())
}

fn base_fixture(f: &mut Fixture) -> Result<(String, PathBuf)> {
    fs::write(f.legacy.join("common.rpf"), b"modded before ModShift")?;
    fs::create_dir_all(f.legacy.join("mods"))?;
    fs::write(f.legacy.join("mods/pack.rpf"), b"pre-existing pack")?;
    fs::create_dir_all(f.legacy.join("profiles"))?;
    fs::write(f.legacy.join("profiles/SGTA50000"), b"savegame")?;
    fs::write(f.legacy.join("settings.xml"), b"personal settings")?;
    fs::write(f.legacy.join("notes.txt"), b"unrelated file")?;
    let reference = f.temp.path().join("clean-reference");
    fs::create_dir(&reference)?;
    fs::write(
        reference.join("GTA5.exe"),
        fs::read(f.legacy.join("GTA5.exe"))?,
    )?;
    fs::write(reference.join("common.rpf"), b"original vanilla")?;
    fs::write(reference.join("missing.dat"), b"original missing file")?;
    let base = f.engine.discover_folder_base(&f.legacy)?.unwrap();
    Ok((base, reference))
}

#[test]
fn vanilla_is_never_inferred_from_an_already_modded_installation() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, _) = base_fixture(&mut f)?;
    let view = f.engine.base_view(&base)?;
    assert!(!view.ready);
    assert_eq!(view.detected, 1);
    assert!(f.engine.preview_configuration(&base).is_err());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    let saved = f.engine.capture_current(&base, "Mods détectés")?;
    assert!(f.engine.state.saved[&saved].partial);
    assert!(!f.engine.state.saved[&saved]
        .files
        .contains_key("common.rpf"));
    assert!(f.engine.delete_profile(&base).is_err());
    Ok(())
}

#[test]
fn preexisting_configuration_can_be_saved_restored_and_returned_to_vanilla() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    let saved = f.engine.capture_current(&base, "Mon pack existant")?;
    assert!(!f.engine.state.saved[&saved].partial);
    let plan = f.engine.preview_configuration(&base)?;
    assert_eq!(plan.changes.len(), 3);
    f.engine.commit_configuration(&plan.token)?;
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"original vanilla");
    assert!(!f.legacy.join("mods/pack.rpf").exists());
    assert_eq!(
        fs::read(f.legacy.join("missing.dat"))?,
        b"original missing file"
    );
    assert_eq!(fs::read(f.legacy.join("profiles/SGTA50000"))?, b"savegame");
    assert_eq!(
        fs::read(f.legacy.join("settings.xml"))?,
        b"personal settings"
    );
    assert_eq!(fs::read(f.legacy.join("notes.txt"))?, b"unrelated file");
    drop(f.engine);
    let mut engine = Engine::open(&f.data)?;
    let plan = engine.preview_configuration(&saved)?;
    engine.commit_configuration(&plan.token)?;
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    assert_eq!(
        fs::read(f.legacy.join("mods/pack.rpf"))?,
        b"pre-existing pack"
    );
    assert!(!f.legacy.join("missing.dat").exists());
    engine.undo_direct()?;
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"original vanilla");
    Ok(())
}

#[test]
fn base_restore_refuses_stale_preview_and_changed_reference_without_writes() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    fs::write(reference.join("common.rpf"), b"reference modified")?;
    assert!(f.engine.preview_configuration(&base).is_err());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    fs::write(reference.join("common.rpf"), b"original vanilla")?;
    let plan = f.engine.preview_configuration(&base)?;
    fs::write(f.legacy.join("common.rpf"), b"external change")?;
    assert!(f.engine.commit_configuration(&plan.token).is_err());
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"external change");
    assert!(f.engine.state.journal.is_none());
    assert!(f.legacy.join("mods/pack.rpf").exists());
    Ok(())
}

#[test]
fn base_profiles_are_discovered_idempotently_without_replacing_user_profiles() -> Result<()> {
    let mut f = Fixture::new()?;
    let custom = f.engine.create_profile("Mon profil")?;
    f.engine.refresh_known_bases()?;
    assert_eq!(f.engine.state.bases.len(), 3);
    f.engine.refresh_known_bases()?;
    assert_eq!(f.engine.state.bases.len(), 3);
    assert!(f.engine.state.profiles.iter().any(|p| p.id == custom));
    Ok(())
}

#[test]
fn full_unknown_installation_snapshot_is_restorable_but_is_never_vanilla() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, _) = base_fixture(&mut f)?;
    let saved = f
        .engine
        .capture_installation(&base, "État avant ModShift")?;
    assert!(f.engine.state.saved[&saved].complete);
    assert!(f.engine.state.saved[&saved].partial);
    assert!(f.engine.state.saved[&saved]
        .files
        .contains_key("common.rpf"));
    assert!(f.engine.preview_configuration(&base).is_err());
    fs::write(f.legacy.join("common.rpf"), b"new configuration")?;
    fs::write(f.legacy.join("new-file.txt"), b"new file preserved by undo")?;
    let preview = f.engine.preview_configuration(&saved)?;
    assert!(preview.changes.iter().any(|p| p == "common.rpf"));
    f.engine.commit_configuration(&preview.token)?;
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    assert!(!f.legacy.join("new-file.txt").exists());
    f.engine.undo_direct()?;
    assert_eq!(
        fs::read(f.legacy.join("new-file.txt"))?,
        b"new file preserved by undo"
    );
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"new configuration");
    assert!(!f.engine.base_view(&base)?.ready);
    Ok(())
}

#[test]
fn a_game_update_blocks_old_vanilla_references_before_restore() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    fs::write(f.legacy.join("GTA5.exe"), b"new game version")?;
    assert!(!f.engine.base_view(&base)?.ready);
    assert!(f.engine.preview_configuration(&base).is_err());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    assert!(f.engine.state.journal.is_none());
    Ok(())
}

#[test]
fn new_mod_profiles_start_from_vanilla_and_updates_are_explicit() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    assert!(f
        .engine
        .create_mod_profile("Sans référence", &base)
        .is_err());
    f.engine.set_base_reference(&base, &reference)?;
    let first = f.engine.create_mod_profile("Pack A", &base)?;
    assert!(f.engine.state.saved[&first].files.is_empty());
    let a = f.temp.path().join("a.rpf");
    fs::write(&a, synthetic_rpf("A"))?;
    f.engine.preview_import(&[a])?;
    let preview = serde_json::to_value(f.engine.install_desktop(&first, false, false)?)?;
    assert!(!preview["conflicts"].as_array().unwrap().is_empty());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    f.engine.install_desktop(&first, true, false)?;
    assert_eq!(fs::read(f.legacy.join("common.rpf"))?, b"original vanilla");
    assert!(!f.legacy.join("mods/pack.rpf").exists());
    assert!(f.legacy.join("a.rpf").exists());
    let second = f.engine.create_mod_profile("Pack B", &base)?;
    let b = f.temp.path().join("b.rpf");
    fs::write(&b, synthetic_rpf("B"))?;
    f.engine.preview_import(&[b])?;
    f.engine.install_desktop(&second, false, false)?;
    f.engine.install_desktop(&second, true, false)?;
    assert!(!f.legacy.join("a.rpf").exists());
    assert!(f.legacy.join("b.rpf").exists());
    assert_eq!(f.engine.state.saved[&first].files.len(), 1);
    assert_eq!(f.engine.state.saved[&second].files.len(), 1);
    let restore = f.engine.preview_configuration(&first)?;
    f.engine.commit_configuration(&restore.token)?;
    assert!(f.legacy.join("a.rpf").exists());
    assert!(!f.legacy.join("b.rpf").exists());
    let update = f.temp.path().join("c.ytd");
    fs::write(&update, b"new texture")?;
    f.engine.preview_import(&[update])?;
    assert!(f.engine.install_desktop(&first, false, false).is_err());
    f.engine.install_desktop(&first, false, true)?;
    assert!(f.legacy.join("a.rpf").exists());
    assert!(f.legacy.join("c.ytd").exists());
    assert_eq!(f.engine.state.saved[&first].files.len(), 2);
    assert_eq!(f.engine.state.saved[&second].files.len(), 1);
    Ok(())
}

#[test]
fn profile_inventory_uses_manifest_evidence_and_does_not_invent_effects_from_archive_names(
) -> Result<()> {
    let mut f = Fixture::new()?;
    let clean = f.temp.path().join("reference/FiveM.app");
    fs::create_dir_all(clean.join("citizen"))?;
    fs::write(clean.join("CitizenFX.ini"), b"[Game]")?;
    fs::write(clean.join("citizen/base.dat"), b"base")?;
    let base = f.engine.discover_folder_base(&f.fivem)?.unwrap();
    f.engine.set_base_reference(&base, &clean)?;
    let profile = f.engine.create_mod_profile("Tracers", &base)?;
    let pack = f.temp.path().join("neutral-name.rpf");
    write_fivem(&pack, "first", "Example", "tracerfx.ytd")?;
    f.engine.preview_import(&[pack])?;
    f.engine.install_desktop(&profile, false, false)?;
    let details = serde_json::to_value(f.engine.profile_details(&profile)?)?;
    assert_eq!(details["files"].as_array().unwrap().len(), 1);
    assert_eq!(details["files"][0]["relative"], "mods/neutral-name.rpf");
    assert!(details["files"][0]["effect"]
        .as_str()
        .unwrap()
        .contains("Textures FiveM"));
    assert!(details["files"][0]["evidence"]
        .as_str()
        .unwrap()
        .contains("assembly.xml"));
    assert!(details["files"][0]["confidence"]
        .as_str()
        .unwrap()
        .is_empty());
    let generic = f.temp.path().join("generic");
    fs::create_dir(&generic)?;
    f.engine
        .edit_profile(None, "Dossier", Some(&generic), false)?;
    let id = f.engine.state.selected.clone().unwrap();
    let ambiguous = f.temp.path().join("bloodfx.rpf");
    fs::write(&ambiguous, synthetic_rpf("unknown"))?;
    f.engine.preview_import(&[ambiguous])?;
    f.engine.install_desktop(&id, false, false)?;
    let details = serde_json::to_value(f.engine.profile_details(&id)?)?;
    assert_eq!(details["files"][0]["effect"], "Archive RPF");
    assert!(details["files"][0]["absolute"]
        .as_str()
        .unwrap()
        .contains("bloodfx.rpf"));
    Ok(())
}

#[test]
fn cancelling_a_profile_import_invalidates_its_restore_plan() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    let profile = f.engine.create_mod_profile("Cancelled", &base)?;
    let pack = f.temp.path().join("new.ytd");
    fs::write(&pack, b"texture")?;
    f.engine.preview_import(&[pack])?;
    f.engine.install_desktop(&profile, false, false)?;
    f.engine.cancel_import();
    assert!(f.engine.install_desktop(&profile, true, false).is_err());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    Ok(())
}

#[test]
fn saved_unknown_snapshot_rejects_a_different_game_version() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, _) = base_fixture(&mut f)?;
    let saved = f.engine.capture_installation(&base, "Ma version")?;
    fs::write(f.legacy.join("GTA5.exe"), b"new game version")?;
    assert!(f.engine.preview_configuration(&saved).is_err());
    let details = serde_json::to_value(f.engine.profile_details(&saved)?)?;
    assert_eq!(details["can_restore"], false);
    assert_eq!(details["can_update"], false);
    assert!(f.engine.state.journal.is_none());
    Ok(())
}

#[test]
fn windows_manifest_normalization_rejects_ambiguous_names() -> Result<()> {
    assert!(normalize_manifest(BTreeMap::from([
        ("Mods/Test.ytd".into(), "a".into()),
        ("mods/test.ytd".into(), "b".into()),
    ]))
    .is_err());
    let normalized = normalize_manifest(BTreeMap::from([
        ("Mods/Test.ytd".into(), "a".into()),
        ("mods/test.ytd".into(), "a".into()),
    ]))?;
    assert_eq!(normalized.len(), 1);
    assert_eq!(normalized["mods/test.ytd"], "a");
    Ok(())
}

#[test]
fn version_change_after_restore_preview_blocks_commit() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    let preview = f.engine.preview_configuration(&base)?;
    fs::write(f.legacy.join("GTA5.exe"), b"new game version")?;
    assert!(f.engine.commit_configuration(&preview.token).is_err());
    assert_eq!(
        fs::read(f.legacy.join("common.rpf"))?,
        b"modded before ModShift"
    );
    assert!(f.engine.state.journal.is_none());
    Ok(())
}

#[test]
fn unchanged_configuration_keeps_undo_and_does_not_create_backup() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, reference) = base_fixture(&mut f)?;
    f.engine.set_base_reference(&base, &reference)?;
    let first = f.engine.preview_configuration(&base)?;
    f.engine.commit_configuration(&first.token)?;
    let profiles = f.engine.state.profiles.len();
    let undo = serde_json::to_value(&f.engine.state.undo)?;
    let second = f.engine.preview_configuration(&base)?;
    assert!(second.changes.is_empty());
    f.engine.commit_configuration(&second.token)?;
    assert_eq!(f.engine.state.profiles.len(), profiles);
    assert_eq!(serde_json::to_value(&f.engine.state.undo)?, undo);
    Ok(())
}

fn save_client_package(f: &mut Fixture, name: &str, filename: &str, asset: &str) -> Result<String> {
    let source = f.temp.path().join(filename);
    write_fivem(&source, name, filename, asset)?;
    f.engine.preview_import(&[source])?;
    f.engine.save_package(None, name, &f.fivem_id)
}
fn apply_client_package(f: &mut Fixture, id: &str) -> Result<()> {
    let preview = f.engine.preview_package(id)?;
    f.engine.apply_package(preview["token"].as_str().unwrap())
}

#[test]
fn package_creation_is_staged_and_persistent_without_game_writes() -> Result<()> {
    let mut f = Fixture::new()?;
    let a = f.temp.path().join("downloads/a.rpf");
    let b = f.temp.path().join("desktop/b.rpf");
    fs::create_dir_all(a.parent().unwrap())?;
    fs::create_dir_all(b.parent().unwrap())?;
    write_fivem(&a, "first", "a.rpf", "weapon_a.ytd")?;
    write_fivem(&b, "B", "b.rpf", "weapon_b.ytd")?;
    f.engine.preview_import(&[a, b])?;
    let id = f.engine.save_package(None, "Mon pack", &f.fivem_id)?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    assert_eq!(
        f.engine
            .state
            .profiles
            .iter()
            .find(|p| p.id == id)
            .unwrap()
            .entries
            .len(),
        2
    );
    drop(f.engine);
    f.engine = Engine::open(&f.data)?;
    apply_client_package(&mut f, &id)?;
    assert!(f.fivem.join("mods/a.rpf").exists());
    assert!(f.fivem.join("mods/b.rpf").exists());
    f.engine.undo_direct()?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    assert!(f.engine.state.managed.is_empty());
    Ok(())
}
#[test]
fn switching_packages_removes_previous_managed_pack_and_undo_restores_it() -> Result<()> {
    let mut f = Fixture::new()?;
    let a = save_client_package(&mut f, "A", "a.rpf", "a.ytd")?;
    let b = save_client_package(&mut f, "B", "b.rpf", "b.ytd")?;
    apply_client_package(&mut f, &a)?;
    apply_client_package(&mut f, &b)?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    assert!(f.fivem.join("mods/b.rpf").exists());
    f.engine.undo_direct()?;
    assert!(f.fivem.join("mods/a.rpf").exists());
    assert!(!f.fivem.join("mods/b.rpf").exists());
    assert_eq!(f.engine.state.active.as_deref(), Some(a.as_str()));
    apply_client_package(&mut f, &b)?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    Ok(())
}
#[test]
fn editing_an_applied_package_does_not_change_game_until_apply() -> Result<()> {
    let mut f = Fixture::new()?;
    let id = save_client_package(&mut f, "A", "a.rpf", "a.ytd")?;
    apply_client_package(&mut f, &id)?;
    let original = fs::read(f.fivem.join("mods/a.rpf"))?;
    let sources = f.engine.package_sources(&id)?;
    assert!(sources[0].exists());
    let b = f.temp.path().join("b.rpf");
    write_fivem(&b, "B", "b.rpf", "b.ytd")?;
    f.engine.preview_import(&[b])?;
    f.engine.save_package(Some(&id), "B", &f.fivem_id)?;
    assert_eq!(fs::read(f.fivem.join("mods/a.rpf"))?, original);
    assert!(f.engine.snapshot().applied_profile.is_none());
    apply_client_package(&mut f, &id)?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    assert!(f.fivem.join("mods/b.rpf").exists());
    f.engine.undo_direct()?;
    assert_eq!(fs::read(f.fivem.join("mods/a.rpf"))?, original);
    assert!(f.engine.snapshot().applied_profile.is_none());
    Ok(())
}
#[test]
fn package_preview_rejects_external_change_and_foreign_resource_collision() -> Result<()> {
    let mut f = Fixture::new()?;
    let id = save_client_package(&mut f, "A", "a.rpf", "shared.ytd")?;
    let preview = f.engine.preview_package(&id)?;
    fs::create_dir_all(f.fivem.join("mods"))?;
    write_fivem(
        &f.fivem.join("mods/foreign.rpf"),
        "B",
        "foreign.rpf",
        "shared.ytd",
    )?;
    assert!(f
        .engine
        .apply_package(preview["token"].as_str().unwrap())
        .is_err());
    assert!(!f.fivem.join("mods/a.rpf").exists());
    fs::remove_file(f.fivem.join("mods/foreign.rpf"))?;
    let preview = f.engine.preview_package(&id)?;
    fs::write(f.fivem.join("mods/a.rpf"), b"external")?;
    assert!(f
        .engine
        .apply_package(preview["token"].as_str().unwrap())
        .is_err());
    assert_eq!(fs::read(f.fivem.join("mods/a.rpf"))?, b"external");
    Ok(())
}
#[test]
fn unsupported_package_does_not_create_empty_profile_or_touch_game() -> Result<()> {
    let mut f = Fixture::new()?;
    let source = f.temp.path().join("weapon.ytd");
    fs::write(&source, b"unknown placement")?;
    f.engine.preview_import(&[source])?;
    let count = f.engine.state.profiles.len();
    assert!(f.engine.save_package(None, "Ambigu", &f.fivem_id).is_err());
    assert_eq!(f.engine.state.profiles.len(), count);
    assert!(!f.fivem.join("weapon.ytd").exists());
    Ok(())
}
#[test]
fn deleting_active_package_preserves_files_and_reversible_state() -> Result<()> {
    let mut f = Fixture::new()?;
    let id = save_client_package(&mut f, "A", "a.rpf", "a.ytd")?;
    apply_client_package(&mut f, &id)?;
    f.engine.delete_profile(&id)?;
    assert!(f.fivem.join("mods/a.rpf").exists());
    f.engine.undo_direct()?;
    assert!(!f.fivem.join("mods/a.rpf").exists());
    Ok(())
}

#[test]
fn folder_citizen_routes_and_applies_with_audio_in_another_game() -> Result<()> {
    let mut f = Fixture::new()?;
    let dir = f.temp.path().join("citizen");
    fs::create_dir_all(dir.join("common/data/effects"))?;
    fs::write(dir.join("common/data/effects/bloodfx.dat"), b"blood pack")?;
    fs::create_dir_all(f.legacy.join("x64/audio/sfx"))?;
    fs::write(
        f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"),
        synthetic_rpf("original"),
    )?;
    fs::create_dir_all(f.enhanced.join("x64/audio/sfx"))?;
    fs::write(
        f.enhanced.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"),
        synthetic_rpf("enhanced"),
    )?;
    fs::write(
        f.fivem.join("CitizenFX.ini"),
        format!("[Game]\nIVPath={}\n", f.legacy.display()),
    )?;
    let sound = f.temp.path().join("WEAPONS_PLAYER.rpf");
    fs::write(&sound, synthetic_rpf("replacement"))?;
    f.engine.preview_import(&[dir, sound])?;
    let recognized = f.engine.recognize_import("")?;
    assert_eq!(recognized["ready"], true, "{recognized:#}");
    let id = f.engine.save_package(None, "Mix", "")?;
    assert!(!f
        .fivem
        .join("citizen/common/data/effects/bloodfx.dat")
        .exists());
    let preview = f.engine.preview_package(&id)?;
    f.engine.apply_package(preview["token"].as_str().unwrap())?;
    assert_eq!(
        fs::read(f.fivem.join("citizen/common/data/effects/bloodfx.dat"))?,
        b"blood pack"
    );
    assert_eq!(
        fs::read(f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"))?,
        synthetic_rpf("replacement")
    );
    f.engine.undo_direct()?;
    assert_eq!(
        fs::read(f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"))?,
        synthetic_rpf("original")
    );
    let other = f.temp.path().join("other/FiveM.app");
    fs::create_dir_all(other.join("citizen"))?;
    fs::write(
        other.join("CitizenFX.ini"),
        format!("[Game]\nIVPath={}\n", f.enhanced.display()),
    )?;
    f.engine.set_installation(None, &other)?;
    f.engine.state.selected = None;
    f.engine
        .preview_import(&[f.temp.path().join("WEAPONS_PLAYER.rpf")])?;
    assert_eq!(f.engine.recognize_import("")?["ready"], false);
    assert_eq!(f.engine.recognize_import(&f.fivem_id)?["ready"], true);
    Ok(())
}
#[test]
fn layer_uses_configured_texture_path_activates_preset_and_undo_restores_it() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("plugins/Shaders/SweetFX"))?;
    fs::write(
        f.fivem.join("plugins/dxgi.dll"),
        b"MZ synthetic test library",
    )?;
    fs::write(f.fivem.join("plugins/ReShade.ini"),b"[GENERAL]\nEffectSearchPaths=.\\Shaders\\**\nTextureSearchPaths=.\\Textures\\**\nPresetPath=active.ini\n")?;
    fs::write(
        f.fivem.join("plugins/active.ini"),
        b"Techniques=Existing@Existing.fx\n[Existing.fx]\nValue=5\n",
    )?;
    fs::write(
        f.fivem.join("plugins/Shaders/SweetFX/Layer.fx"),
        b"#define LAYER_SOURCE \"Layer.png\"\ntechnique Layer {}",
    )?;
    let png = f.temp.path().join("crosshair.png");
    {
        let mut encoder = png::Encoder::new(File::create(&png)?, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&[255, 255, 255, 255])?;
    }
    f.engine.preview_import(&[png])?;
    assert_eq!(f.engine.recognize_import("")?["ready"], true);
    let id = f.engine.save_package(None, "Crosshair", "")?;
    assert!(!f.fivem.join("plugins/Textures/Layer.png").exists());
    apply_client_package(&mut f, &id)?;
    assert!(f.fivem.join("plugins/Textures/Layer.png").exists());
    let preset = fs::read_to_string(f.fivem.join("plugins/active.ini"))?;
    assert!(preset.contains("Existing@Existing.fx,Layer@Layer.fx"));
    assert!(preset.contains("Value=5"));
    f.engine.undo_direct()?;
    assert!(!f.fivem.join("plugins/Textures/Layer.png").exists());
    assert_eq!(
        fs::read(f.fivem.join("plugins/active.ini"))?,
        b"Techniques=Existing@Existing.fx\n[Existing.fx]\nValue=5\n"
    );
    Ok(())
}
#[test]
fn root_wrapper_graphics_paths_preserve_citizen_and_refuse_executables() -> Result<()> {
    let mut f = Fixture::new()?;
    let pack = f.temp.path().join("Graphics");
    fs::create_dir_all(pack.join("citizen/common/data/timecycle"))?;
    fs::write(
        pack.join("citizen/common/data/timecycle/timecycle_mods_1.xml"),
        b"<timecycle/>",
    )?;
    fs::write(pack.join("readme.txt"), b"instructions")?;
    f.engine.preview_import(&[pack.clone()])?;
    let id = f.engine.save_package(None, "Graphics", "")?;
    let exported = f.engine.package_sources(&id)?;
    assert!(f.engine.preview_import(&[f.data.clone()]).is_err());
    f.engine.preview_import(&exported)?;
    assert_eq!(f.engine.recognize_import("")?["ready"], true);
    fs::write(pack.join("citizen/inject.dll"), b"MZ")?;
    let preview = f.engine.preview_import(&[pack])?;
    assert!(preview.candidates.iter().all(|f| !f.name.ends_with(".dll")));
    assert_eq!(preview.candidates.len(), 1);
    assert_eq!(preview.excluded, 2);
    Ok(())
}

fn test_layer_png(f: &mut Fixture) -> Result<PathBuf> {
    let path = f.temp.path().join("Layer.png");
    let mut encoder = png::Encoder::new(File::create(&path)?, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&[255; 16])?;
    f.engine.preview_import(std::slice::from_ref(&path))?;
    Ok(path)
}

#[test]
fn automatic_reshade_is_staged_persistent_editable_and_reversible() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    assert_eq!(f.engine.recognize_import("")?["ready"], true);
    let id = f.engine.save_package(None, "Layer", "")?;
    assert!(!f.fivem.join("plugins/dxgi.dll").exists());
    apply_client_package(&mut f, &id)?;
    assert_eq!(
        fs::read(f.fivem.join("plugins/dxgi.dll"))?,
        include_bytes!("../assets/reshade/ReShade64.bin")
    );
    let sources = f.engine.package_sources(&id)?;
    f.engine.preview_import(&sources)?;
    f.engine.save_package(Some(&id), "Layer edited", "")?;
    apply_client_package(&mut f, &id)?;
    assert!(f.fivem.join("plugins/dxgi.dll").is_file());
    drop(f.engine);
    let mut engine = Engine::open(&f.data)?;
    let preview = engine.preview_package(&id)?;
    engine.apply_package(preview["token"].as_str().unwrap())?;
    engine.undo_direct()?;
    Ok(())
}

#[test]
fn automatic_reshade_undo_removes_runtime_and_switch_preserves_originals() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    let id = f.engine.save_package(None, "Layer", "")?;
    apply_client_package(&mut f, &id)?;
    f.engine.undo_direct()?;
    for name in [
        "plugins/dxgi.dll",
        "plugins/ReShade.ini",
        "plugins/ReShadePreset.ini",
        "plugins/reshade-shaders/Textures/Layer.png",
        "plugins/reshade-shaders/Shaders/Layer.fx",
    ] {
        assert!(!f.fivem.join(name).exists(), "{name}");
    }
    Ok(())
}

#[test]
fn automatic_reshade_refuses_foreign_partial_installation_and_invalid_png() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    fs::create_dir_all(f.fivem.join("plugins"))?;
    fs::write(f.fivem.join("plugins/dxgi.dll"), b"foreign plugin")?;
    assert_eq!(f.engine.recognize_import("")?["ready"], false);
    assert!(f.engine.save_package(None, "Blocked", "").is_err());
    assert_eq!(
        fs::read(f.fivem.join("plugins/dxgi.dll"))?,
        b"foreign plugin"
    );
    fs::remove_file(f.fivem.join("plugins/dxgi.dll"))?;
    fs::write(f.temp.path().join("Layer.png"), b"not a PNG")?;
    f.engine
        .preview_import(&[f.temp.path().join("Layer.png")])?;
    assert!(f.engine.save_package(None, "Invalid", "").is_err());
    assert!(!f.fivem.join("plugins/dxgi.dll").exists());
    Ok(())
}

#[test]
fn existing_reshade_gets_missing_layer_without_replacing_runtime_or_settings() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("plugins"))?;
    fs::write(f.fivem.join("plugins/dxgi.dll"), b"MZ existing runtime")?;
    fs::write(
        f.fivem.join("plugins/ReShade.ini"),
        b"[GENERAL]\nPresetPath=custom.ini\n",
    )?;
    fs::write(
        f.fivem.join("plugins/custom.ini"),
        b"Techniques=Existing@Existing.fx\n",
    )?;
    test_layer_png(&mut f)?;
    let id = f.engine.save_package(None, "Layer", "")?;
    apply_client_package(&mut f, &id)?;
    assert!(f
        .fivem
        .join("plugins/reshade-shaders/Shaders/Layer.fx")
        .is_file());
    assert_eq!(
        fs::read(f.fivem.join("plugins/dxgi.dll"))?,
        b"MZ existing runtime"
    );
    f.engine.undo_direct()?;
    assert_eq!(
        fs::read(f.fivem.join("plugins/custom.ini"))?,
        b"Techniques=Existing@Existing.fx\n"
    );
    assert!(!f
        .fivem
        .join("plugins/reshade-shaders/Shaders/Layer.fx")
        .exists());
    Ok(())
}

#[test]
fn automatic_reshade_blocks_known_incompatible_gpu_mode_and_changed_dependency() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    fs::write(
        f.fivem.join("CitizenFX.ini"),
        b"[Game]\nnui_useInProcessGpu = true\n",
    )?;
    assert!(f.engine.save_package(None, "Blocked", "").is_err());
    fs::write(f.fivem.join("CitizenFX.ini"), b"[Game]\n")?;
    let id = f.engine.save_package(None, "Layer", "")?;
    apply_client_package(&mut f, &id)?;
    fs::write(f.fivem.join("plugins/dxgi.dll"), b"external change")?;
    test_layer_png(&mut f)?;
    assert!(f.engine.save_package(Some(&id), "Layer", "").is_err());
    assert!(f.engine.undo_direct().is_err());
    assert_eq!(
        fs::read(f.fivem.join("plugins/dxgi.dll"))?,
        b"external change"
    );
    Ok(())
}

#[test]
fn switching_layer_to_citizen_removes_runtime_and_undo_restores_layer() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    let layer = f.engine.save_package(None, "Layer", "")?;
    apply_client_package(&mut f, &layer)?;
    let blood = f.temp.path().join("bloodfx.dat");
    fs::write(&blood, b"effects")?;
    f.engine.preview_import(&[blood])?;
    let id = f.engine.save_package(None, "Blood", "")?;
    apply_client_package(&mut f, &id)?;
    assert!(!f.fivem.join("plugins/dxgi.dll").exists());
    assert!(f
        .fivem
        .join("citizen/common/data/effects/bloodfx.dat")
        .exists());
    f.engine.undo_direct()?;
    assert!(f.fivem.join("plugins/dxgi.dll").exists());
    assert!(!f
        .fivem
        .join("citizen/common/data/effects/bloodfx.dat")
        .exists());
    Ok(())
}

#[test]
fn multiple_layers_collide_before_writes_and_unknown_layer_is_preserved() -> Result<()> {
    let mut f = Fixture::new()?;
    let png = test_layer_png(&mut f)?;
    let second = f.temp.path().join("crosshair.png");
    fs::copy(&png, &second)?;
    f.engine.preview_import(&[png.clone(), second])?;
    assert!(f.engine.save_package(None, "Conflict", "").is_err());
    assert!(!f.fivem.join("plugins/dxgi.dll").exists());
    fs::create_dir_all(f.fivem.join("plugins/reshade-shaders/Shaders"))?;
    fs::write(f.fivem.join("plugins/dxgi.dll"), b"MZ existing runtime")?;
    fs::write(f.fivem.join("plugins/ReShade.ini"), b"[GENERAL]\n")?;
    let shader = f.fivem.join("plugins/reshade-shaders/Shaders/Layer.fx");
    fs::write(&shader, b"custom incompatible shader")?;
    f.engine.preview_import(&[png])?;
    assert!(f.engine.save_package(None, "Unsupported", "").is_err());
    assert_eq!(fs::read(shader)?, b"custom incompatible shader");
    Ok(())
}

#[test]
fn cache_cleanup_only_removes_confirmed_temporary_files_and_preserves_state() -> Result<()> {
    let mut f = Fixture::new()?;
    for path in [
        "data/cache/a.bin",
        "data/server-cache/db/b.bin",
        "data/server-cache-priv/c.bin",
        "data/cache/game/base.rpf",
        "data/game-storage/base.rpf",
        "data/nui-storage/cookies",
        "citizen/base.dat",
        "mods/custom.rpf",
        "CitizenFX.ini",
    ] {
        let path = f.fivem.join(path);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, b"keep or remove")?;
    }
    let state = fs::read(f.data.join("state.json"))?;
    let preview = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    assert_eq!(preview["files"], 3);
    assert!(f.fivem.join("data/cache/a.bin").exists());
    let token = preview["token"].as_str().unwrap();
    let result = serde_json::to_value(f.engine.clear_caches(token)?)?;
    assert_eq!(result["files"], 3);
    for path in [
        "data/cache/game/base.rpf",
        "data/game-storage/base.rpf",
        "data/nui-storage/cookies",
        "citizen/base.dat",
        "mods/custom.rpf",
        "CitizenFX.ini",
    ] {
        assert_eq!(fs::read(f.fivem.join(path))?, b"keep or remove");
    }
    assert_eq!(fs::read(f.data.join("state.json"))?, state);
    assert!(f.engine.clear_caches(token).is_err());
    assert_eq!(
        serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?["files"],
        0
    );
    Ok(())
}

#[test]
fn cache_cleanup_rejects_stale_preview_and_other_games_without_deleting() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    let file = f.fivem.join("data/cache/a.bin");
    fs::write(&file, b"old")?;
    assert!(f.engine.preview_caches(&f.legacy_id).is_err());
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    fs::write(&file, b"changed")?;
    assert!(f.engine.clear_caches(p["token"].as_str().unwrap()).is_err());
    assert_eq!(fs::read(&file)?, b"changed");
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    fs::write(f.fivem.join("data/cache/new.bin"), b"new")?;
    assert!(f.engine.clear_caches(p["token"].as_str().unwrap()).is_err());
    assert!(file.exists());
    Ok(())
}

#[test]
fn cache_cleanup_protects_profile_destinations_and_modshift_data() -> Result<()> {
    let mut f = Fixture::new()?;
    let cache = f.fivem.join("data/cache");
    fs::create_dir_all(&cache)?;
    fs::write(cache.join("keep.bin"), b"personal")?;
    f.engine
        .edit_profile(None, "Protected", Some(&cache), false)?;
    assert!(f.engine.preview_caches(&f.fivem_id).is_err());
    assert!(cache.join("keep.bin").exists());
    drop(f.engine);
    let mut nested = Engine::open(&cache.join("ModShift"))?;
    nested.state.installations.push(Installation {
        id: "client".into(),
        game: Game::FiveM,
        root: paths::root(&f.fivem)?,
    });
    let id = "client".to_owned();
    assert!(nested.preview_caches(&id).is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn cache_cleanup_refuses_links_including_links_added_after_preview() -> Result<()> {
    use std::os::unix::fs::symlink;
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    fs::write(f.fivem.join("data/cache/a.bin"), b"cache")?;
    let outside = f.temp.path().join("outside");
    fs::write(&outside, b"personal")?;
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    symlink(&outside, f.fivem.join("data/cache/link"))?;
    assert!(f.engine.clear_caches(p["token"].as_str().unwrap()).is_err());
    assert!(f.engine.preview_caches(&f.fivem_id).is_err());
    assert_eq!(fs::read(&outside)?, b"personal");
    assert!(f.fivem.join("data/cache/a.bin").exists());
    Ok(())
}

#[cfg(windows)]
#[test]
fn cache_cleanup_reports_locked_files_without_touching_game_data() -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    let file = f.fivem.join("data/cache/a.bin");
    fs::write(&file, b"locked")?;
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    let lock = OpenOptions::new().read(true).share_mode(0).open(&file)?;
    assert!(f.engine.clear_caches(p["token"].as_str().unwrap()).is_err());
    drop(lock);
    assert_eq!(fs::read(file)?, b"locked");
    Ok(())
}

#[test]
fn cache_cleanup_requires_valid_confirmation_and_preserves_managed_files() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    let file = f.fivem.join("data/cache/a.bin");
    fs::write(&file, b"managed")?;
    f.engine.preview_caches(&f.fivem_id)?;
    assert!(f.engine.clear_caches("invalid-token").is_err());
    assert!(file.exists());
    let d = Destination {
        installation: f.fivem_id.clone(),
        relative: "data/cache/a.bin".into(),
    };
    f.engine.state.managed.insert(
        d.key(),
        Managed {
            destination: d,
            original: None,
            current: paths::hash(&file)?.unwrap(),
        },
    );
    assert!(f.engine.preview_caches(&f.fivem_id).is_err());
    assert_eq!(fs::read(file)?, b"managed");
    Ok(())
}

#[test]
fn cache_cleanup_refuses_relocated_installation_after_confirmation() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    fs::write(f.fivem.join("data/cache/a.bin"), b"keep")?;
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    let other = f.temp.path().join("other/FiveM.app");
    fs::create_dir_all(other.join("citizen"))?;
    fs::write(other.join("CitizenFX.ini"), b"[Game]")?;
    f.engine.set_installation(Some(&f.fivem_id), &other)?;
    assert!(f.engine.clear_caches(p["token"].as_str().unwrap()).is_err());
    assert!(f.fivem.join("data/cache/a.bin").exists());
    Ok(())
}

#[test]
fn locating_cache_installation_is_idempotent_and_rejects_gta_without_profiles() -> Result<()> {
    let mut f = Fixture::new()?;
    let profiles = f.engine.state.profiles.len();
    assert!(f.engine.locate_cache_installation(&f.legacy).is_err());
    assert_eq!(f.engine.locate_cache_installation(&f.fivem)?, f.fivem_id);
    assert_eq!(f.engine.state.installations.len(), 3);
    assert_eq!(f.engine.state.profiles.len(), profiles);
    Ok(())
}

#[test]
fn cache_cleanup_works_when_an_unrelated_managed_game_is_unavailable() -> Result<()> {
    let mut f = Fixture::new()?;
    fs::create_dir_all(f.fivem.join("data/cache"))?;
    fs::write(f.fivem.join("data/cache/a.bin"), b"cache")?;
    let d = Destination {
        installation: f.legacy_id.clone(),
        relative: "x64/audio/sfx/test.rpf".into(),
    };
    f.engine.state.managed.insert(
        d.key(),
        Managed {
            destination: d,
            original: None,
            current: "a".repeat(64),
        },
    );
    fs::rename(&f.legacy, f.temp.path().join("offline"))?;
    let p = serde_json::to_value(f.engine.preview_caches(&f.fivem_id)?)?;
    f.engine.clear_caches(p["token"].as_str().unwrap())?;
    assert!(!f.fivem.join("data/cache/a.bin").exists());
    assert_eq!(f.engine.state.managed.len(), 1);
    Ok(())
}

#[test]
fn mixed_reshade_zip_uses_existing_client_and_restores_preset() -> Result<()> {
    let mut f = Fixture::new()?;
    let plugins = f.fivem.join("plugins");
    fs::create_dir_all(&plugins)?;
    let config="[GENERAL]\nPresetPath=.\\ReShadePreset.ini\nEffectSearchPaths=.\\reshade-shaders\\Shaders\\**\nTextureSearchPaths=.\\reshade-shaders\\Textures\\**\n";
    fs::write(plugins.join("ReShade.ini"), config)?;
    fs::write(plugins.join("dxgi.dll"), b"MZexisting")?;
    fs::write(plugins.join("ReShadePreset.ini"), b"Techniques=")?;
    let zip = f.temp.path().join("pack.zip");
    let mut archive = ZipWriter::new(File::create(&zip)?);
    for (name, data) in [
        ("ReShade.ini", "[GENERAL]\nPresetPath=.\\Daily.ini"),
        (
            "Daily.ini",
            "Techniques=QuantV@QuantV.fx,Clarity@Clarity.fx",
        ),
        ("QuantV.addon", "code"),
        ("reshade-shaders/Shaders/QuantV.fx", "unsupported"),
        ("citizen/common/data/visualsettings.dat", "graphics"),
        ("citizen/common/shaders/db/alpha.sps", ""),
        ("dxgi.dll", "old"),
        ("other.addon", "code"),
        ("citizen/common/data/gameconfig.xml", "old"),
        ("reshade-shaders/Shaders/Clarity.fx", "#include \"Lib.fxh\""),
        ("reshade-shaders/Shaders/Unused.fx", "inactive"),
        ("reshade-shaders/Shaders/Lib.fxh", "headers"),
        ("reshade-shaders/Textures/unsafe.cmd", "code"),
    ] {
        archive.start_file(name, SimpleFileOptions::default())?;
        archive.write_all(data.as_bytes())?;
    }
    drop(archive.finish()?);
    let preview = f.engine.preview_import(&[zip])?;
    assert_eq!(preview.excluded, 8);
    assert!(preview.warnings.iter().any(|w| w.contains("QuantV")));
    let id = f.engine.save_package(None, "Daily", &f.fivem_id)?;
    apply_client_package(&mut f, &id)?;
    assert_eq!(fs::read(plugins.join("dxgi.dll"))?, b"MZexisting");
    assert_eq!(fs::read_to_string(plugins.join("ReShade.ini"))?, config);
    assert_eq!(
        fs::read(plugins.join("ReShadePreset.ini"))?,
        b"Techniques=Clarity@Clarity.fx\n"
    );
    assert!(!plugins.join("other.addon").exists());
    let sources = f.engine.package_sources(&id)?;
    assert_eq!(f.engine.preview_import(&sources)?.candidates.len(), 5);
    assert_eq!(
        fs::read(f.fivem.join("citizen/common/data/visualsettings.dat"))?,
        b"graphics"
    );
    assert!(f.fivem.join("citizen/common/shaders/db/alpha.sps").exists());
    assert!(!plugins.join("reshade-shaders/Shaders/QuantV.fx").exists());
    f.engine.undo_direct()?;
    assert_eq!(fs::read(plugins.join("ReShadePreset.ini"))?, b"Techniques=");
    assert!(!plugins.join("reshade-shaders/Shaders/Clarity.fx").exists());
    Ok(())
}

#[test]
fn citizen_folder_excludes_runtime_and_keeps_visual_overrides() -> Result<()> {
    let mut f = Fixture::new()?;
    let c = f.temp.path().join("citizen");
    fs::create_dir_all(c.join("common/data/levels/gta5"))?;
    fs::write(c.join("common/data/gameconfig.xml"), "client")?;
    fs::write(c.join("version.txt"), "old")?;
    fs::write(c.join("module.addon"), "code")?;
    assert!(f.engine.preview_import(std::slice::from_ref(&c)).is_err());
    fs::write(c.join("common/data/levels/gta5/weather.xml"), "<weather/>")?;
    let p = f.engine.preview_import(&[c])?;
    assert_eq!(p.candidates.len(), 1);
    let id = f.engine.save_package(None, "Citizen", &f.fivem_id)?;
    apply_client_package(&mut f, &id)?;
    assert!(f
        .fivem
        .join("citizen/common/data/levels/gta5/weather.xml")
        .exists());
    assert!(!f.fivem.join("citizen/version.txt").exists());
    f.engine.undo_direct()?;
    assert!(!f
        .fivem
        .join("citizen/common/data/levels/gta5/weather.xml")
        .exists());
    Ok(())
}

#[test]
fn citizen_swap_snapshots_unmanaged_pack_and_allows_round_trips() -> Result<()> {
    let mut f = Fixture::new()?;
    let data = f.fivem.join("citizen/common/data");
    fs::create_dir_all(data.join("timecycle"))?;
    fs::write(data.join("timecycle/old.xml"), "old sky")?;
    fs::write(data.join("visualsettings.dat"), "old light")?;
    fs::write(data.join("gameconfig.xml"), "client")?;
    fs::write(data.join("private.xml"), "unrelated")?;
    let pack = f.temp.path().join("new/citizen/common/data");
    fs::create_dir_all(&pack)?;
    fs::write(pack.join("visualsettings.dat"), "new light")?;
    fs::write(pack.join("clouds.xml"), "new sky")?;
    f.engine
        .preview_import(&[f.temp.path().join("new/citizen")])?;
    let id = f.engine.save_package(None, "New", &f.fivem_id)?;
    let plan = f.engine.preview_package(&id)?;
    assert_eq!(plan["citizen_only"], true);
    assert_eq!(plan["changes"][0]["action"], "remove");
    assert_eq!(plan["changes"][0]["managed"], false);
    assert_eq!(plan["changes"].as_array().unwrap().len(), 3);
    assert_eq!(f.engine.state.profiles.len(), 1);
    assert!(data.join("timecycle/old.xml").exists());
    f.engine.apply_package(plan["token"].as_str().unwrap())?;
    let old = f
        .engine
        .state
        .profiles
        .iter()
        .find(|p| p.name == plan["citizen_backup"])
        .unwrap();
    assert_eq!(old.entries.len(), 2);
    let backup = old.id.clone();
    assert_eq!(fs::read(data.join("visualsettings.dat"))?, b"new light");
    assert!(!data.join("timecycle/old.xml").exists());
    assert!(data.join("clouds.xml").exists());
    drop(f.engine);
    f.engine = Engine::open(&f.data)?;
    let switch = f.engine.preview_package(&backup)?;
    assert!(switch["changes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|change| change["action"] == "add" || change["managed"] == true));
    f.engine.apply_package(switch["token"].as_str().unwrap())?;
    assert_eq!(fs::read(data.join("timecycle/old.xml"))?, b"old sky");
    assert_eq!(fs::read(data.join("visualsettings.dat"))?, b"old light");
    assert!(!data.join("clouds.xml").exists());
    apply_client_package(&mut f, &id)?;
    assert_eq!(f.engine.state.profiles.len(), 2);
    f.engine.undo_direct()?;
    assert_eq!(fs::read(data.join("visualsettings.dat"))?, b"old light");
    assert_eq!(fs::read(data.join("timecycle/old.xml"))?, b"old sky");
    assert!(!data.join("clouds.xml").exists());
    assert_eq!(fs::read(data.join("gameconfig.xml"))?, b"client");
    assert_eq!(fs::read(data.join("private.xml"))?, b"unrelated");
    Ok(())
}

#[test]
fn citizen_swap_rejects_late_arrivals_and_does_not_clean_for_loose_files() -> Result<()> {
    let mut f = Fixture::new()?;
    let data = f.fivem.join("citizen/common/data");
    fs::create_dir_all(&data)?;
    fs::write(data.join("visualsettings.dat"), "old")?;
    let source = f.temp.path().join("citizen/common/data");
    fs::create_dir_all(&source)?;
    fs::write(source.join("clouds.xml"), "new")?;
    f.engine.preview_import(&[f.temp.path().join("citizen")])?;
    let id = f.engine.save_package(None, "New", "")?;
    let plan = f.engine.preview_package(&id)?;
    fs::write(data.join("watertune.xml"), "late")?;
    assert!(f
        .engine
        .apply_package(plan["token"].as_str().unwrap())
        .is_err());
    assert!(!data.join("clouds.xml").exists());
    let single = f.temp.path().join("bloodfx.dat");
    fs::write(&single, "effect")?;
    f.engine.preview_import(&[single])?;
    let loose = f.engine.save_package(None, "Single", "")?;
    apply_client_package(&mut f, &loose)?;
    assert_eq!(fs::read(data.join("visualsettings.dat"))?, b"old");
    assert_eq!(fs::read(data.join("watertune.xml"))?, b"late");
    Ok(())
}

#[cfg(windows)]
#[test]
fn citizen_locked_replacement_restores_removed_files_and_keeps_saved_profile() -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut f = Fixture::new()?;
    let data = f.fivem.join("citizen/common/data");
    fs::create_dir_all(&data)?;
    fs::write(data.join("clouds.xml"), "old sky")?;
    fs::write(data.join("visualsettings.dat"), "old light")?;
    let incoming = f.temp.path().join("citizen");
    fs::create_dir_all(incoming.join("common/data"))?;
    fs::write(incoming.join("common/data/visualsettings.dat"), "new light")?;
    f.engine.preview_import(&[incoming])?;
    let id = f.engine.save_package(None, "New", "")?;
    let plan = f.engine.preview_package(&id)?;
    let _locked = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(data.join("visualsettings.dat"))?;
    assert!(f
        .engine
        .apply_package(plan["token"].as_str().unwrap())
        .is_err());
    assert_eq!(fs::read(data.join("clouds.xml"))?, b"old sky");
    assert_eq!(fs::read(data.join("visualsettings.dat"))?, b"old light");
    assert!(!f.engine.snapshot().pending);
    assert_eq!(f.engine.state.profiles[0].name, plan["citizen_backup"]);
    assert_eq!(f.engine.state.profiles[0].entries.len(), 2);
    Ok(())
}

#[test]
fn full_citizen_preserves_separate_managed_reshade() -> Result<()> {
    let mut f = Fixture::new()?;
    test_layer_png(&mut f)?;
    let layer = f.engine.save_package(None, "Layer", "")?;
    apply_client_package(&mut f, &layer)?;
    let incoming = f.temp.path().join("citizen");
    fs::create_dir_all(incoming.join("common/data"))?;
    fs::write(incoming.join("common/data/visualsettings.dat"), "new")?;
    f.engine.preview_import(&[incoming])?;
    let id = f.engine.save_package(None, "Full Citizen", "")?;
    let plan = f.engine.preview_package(&id)?;
    assert_eq!(plan["citizen_only"], true);
    assert_eq!(plan["changes"].as_array().unwrap().len(), 1);
    f.engine.apply_package(plan["token"].as_str().unwrap())?;
    assert_eq!(f.engine.snapshot().applied_profile.as_ref(), Some(&id));
    assert!(f.fivem.join("plugins/dxgi.dll").exists());
    f.engine.undo_direct()?;
    assert_eq!(f.engine.snapshot().applied_profile.as_ref(), Some(&layer));
    Ok(())
}

#[test]
fn mixed_drop_survives_restart_and_undo_restores_both_games() -> Result<()> {
    let mut f = Fixture::new()?;
    let audio = "x64/audio/sfx/WEAPONS_PLAYER.rpf";
    let fx = "citizen/common/data/effects/bloodfx.dat";
    let originals = synthetic_rpf("original sound");
    let replacement = synthetic_rpf("new sound");
    for root in [&f.legacy, &f.enhanced] {
        fs::create_dir_all(root.join("x64/audio/sfx"))?;
        fs::write(root.join(audio), &originals)?;
    }
    fs::write(
        f.fivem.join("CitizenFX.ini"),
        format!("[Game]\nIVPath={}\n", f.legacy.display()),
    )?;
    let src = f.temp.path().join("Téléchargements");
    fs::create_dir_all(src.join("citizen/common/data"))?;
    let visual = "citizen/common/data/visualsettings.dat";
    fs::write(src.join(visual), b"graphics")?;
    fs::write(src.join("WEAPONS_PLAYER.rpf"), &replacement)?;
    fs::write(src.join("bloodfx.dat"), b"new effects")?;
    write_fivem(
        &src.join("tracers.rpf"),
        "first",
        "tracers.rpf",
        "tracers.ytd",
    )?;
    f.engine.preview_import(&[src.clone()])?;
    let routes = f.engine.recognize_import("")?;
    assert_eq!(routes["ready"], true, "{routes:#}");
    let id = f.engine.save_package(None, "Mix", "")?;
    fs::remove_dir_all(src)?;
    let preview = f.engine.preview_package(&id)?;
    let changes = preview["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 4);
    assert!(changes
        .iter()
        .any(|c| c["game"] == "GTA V Legacy" && c["path"] == audio && c["action"] == "replace"));
    assert_eq!(
        changes
            .iter()
            .filter(|c| c["game"] == "FiveM" && c["action"] == "add")
            .count(),
        3
    );
    assert_eq!(fs::read(f.legacy.join(audio))?, originals);
    assert!(!f.fivem.join(fx).exists());
    f.engine.apply_package(preview["token"].as_str().unwrap())?;
    assert_eq!(fs::read(f.legacy.join(audio))?, replacement);
    assert_eq!(fs::read(f.enhanced.join(audio))?, originals);
    assert_eq!(fs::read(f.fivem.join(visual))?, b"graphics");
    assert_eq!(fs::read(f.fivem.join(fx))?, b"new effects");
    assert!(f.fivem.join("mods/tracers.rpf").is_file());
    drop(f.engine);
    let mut engine = Engine::open(&f.data)?;
    engine.undo_direct()?;
    assert!(!f.fivem.join(visual).exists());
    assert_eq!(fs::read(f.legacy.join(audio))?, originals);
    assert_eq!(fs::read(f.enhanced.join(audio))?, originals);
    assert!(!f.fivem.join(fx).exists());
    assert!(!f.fivem.join("mods/tracers.rpf").exists());
    assert_eq!(
        fs::read(f.legacy.join("GTA5.exe"))?,
        b"synthetic executable marker"
    );
    Ok(())
}

fn import_mixed_zip(f: &mut Fixture, name: &str) -> Result<String> {
    let source = f.temp.path().join(format!("{name}.zip"));
    let mut zip = ZipWriter::new(File::create(&source)?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("Pack/citizen/common/data/visualsettings.dat", options)?;
    zip.write_all(name.as_bytes())?;
    zip.start_file("Pack/WEAPONS_PLAYER.rpf", options)?;
    zip.write_all(&synthetic_rpf(name))?;
    zip.finish()?;
    let preview = f.engine.preview_import(&[source])?;
    assert_eq!(preview.candidates.len(), 2);
    assert_eq!(preview.excluded, 0);
    assert_eq!(f.engine.recognize_import("")?["ready"], true);
    f.engine.save_package(None, name, "")
}

fn mixed_installation() -> Result<Fixture> {
    let f = Fixture::new()?;
    fs::create_dir_all(f.legacy.join("x64/audio/sfx"))?;
    fs::write(
        f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"),
        synthetic_rpf("original"),
    )?;
    Ok(f)
}

#[test]
fn wrapped_zip_keeps_gta_audio_beside_citizen() -> Result<()> {
    let mut f = mixed_installation()?;
    let id = import_mixed_zip(&mut f, "Jour")?;
    let preview = f.engine.preview_package(&id)?;
    let audio = f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf");
    assert_eq!(fs::read(&audio)?, synthetic_rpf("original"));
    assert!(preview["changes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["action"] == "replace" && c["managed"] == false && c["game"] == "GTA V Legacy"));
    f.engine.apply_package(preview["token"].as_str().unwrap())?;
    assert_eq!(fs::read(&audio)?, synthetic_rpf("Jour"));
    assert_eq!(
        fs::read(f.fivem.join("citizen/common/data/visualsettings.dat"))?,
        b"Jour"
    );
    Ok(())
}

#[test]
fn mixed_switch_rechecks_audio_before_touching_citizen() -> Result<()> {
    let mut f = mixed_installation()?;
    let day = import_mixed_zip(&mut f, "Jour")?;
    apply_client_package(&mut f, &day)?;
    let night = import_mixed_zip(&mut f, "Nuit")?;
    let preview = f.engine.preview_package(&night)?;
    let audio = f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf");
    fs::write(&audio, synthetic_rpf("external"))?;
    assert!(f
        .engine
        .apply_package(preview["token"].as_str().unwrap())
        .is_err());
    assert_eq!(fs::read(audio)?, synthetic_rpf("external"));
    assert_eq!(
        fs::read(f.fivem.join("citizen/common/data/visualsettings.dat"))?,
        b"Jour"
    );
    assert_eq!(f.engine.snapshot().applied_profile.as_ref(), Some(&day));
    Ok(())
}

#[test]
fn mixed_profiles_toggle_together_without_duplicate_backups() -> Result<()> {
    let mut f = mixed_installation()?;
    let day = import_mixed_zip(&mut f, "Jour")?;
    apply_client_package(&mut f, &day)?;
    let night = import_mixed_zip(&mut f, "Nuit")?;
    for (profile, name) in [(&night, "Nuit"), (&day, "Jour")]
        .into_iter()
        .cycle()
        .take(6)
    {
        let preview = f.engine.preview_package(profile)?;
        let changes = preview["changes"].as_array().unwrap();
        assert_eq!(changes.len(), 2);
        assert!(changes.iter().all(|c| c["managed"] == true));
        f.engine.apply_package(preview["token"].as_str().unwrap())?;
        assert_eq!(
            fs::read(f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"))?,
            synthetic_rpf(name)
        );
        assert_eq!(
            fs::read(f.fivem.join("citizen/common/data/visualsettings.dat"))?,
            name.as_bytes()
        );
        assert_eq!(f.engine.snapshot().applied_profile.as_ref(), Some(profile));
    }
    assert_eq!(f.engine.state.profiles.len(), 4);
    Ok(())
}

#[test]
fn mixed_undo_after_restart_restores_the_previous_profile() -> Result<()> {
    let mut f = mixed_installation()?;
    let day = import_mixed_zip(&mut f, "Jour")?;
    apply_client_package(&mut f, &day)?;
    let night = import_mixed_zip(&mut f, "Nuit")?;
    apply_client_package(&mut f, &night)?;
    drop(f.engine);
    let mut engine = Engine::open(&f.data)?;
    assert_eq!(engine.snapshot().applied_profile.as_ref(), Some(&night));
    engine.undo_direct()?;
    assert_eq!(engine.snapshot().applied_profile.as_ref(), Some(&day));
    assert_eq!(
        fs::read(f.legacy.join("x64/audio/sfx/WEAPONS_PLAYER.rpf"))?,
        synthetic_rpf("Jour")
    );
    assert_eq!(
        fs::read(f.fivem.join("citizen/common/data/visualsettings.dat"))?,
        b"Jour"
    );
    Ok(())
}
