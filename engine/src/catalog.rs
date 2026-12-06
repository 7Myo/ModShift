use crate::{paths, Game};
use anyhow::{ensure, Context, Result};
use flate2::read::DeflateDecoder;
use serde::Serialize;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Rule {
    pub kind: &'static str,
    pub message: &'static str,
    pub game: Option<Game>,
    pub destination: Option<String>,
    pub claims: Vec<String>,
}

fn rule(kind: &'static str, message: &'static str) -> Rule {
    Rule {
        kind,
        message,
        game: None,
        destination: None,
        claims: Vec::new(),
    }
}

pub(crate) fn inspect(name: &str, path: &Path) -> Result<Rule> {
    let lowercase = name.to_ascii_lowercase();
    let file = lowercase.rsplit('/').next().unwrap_or(&lowercase);
    let ext = file.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    Ok(match (file, ext) {
        ("fxmanifest.lua" | "__resource.lua", _) => rule("Ressource serveur", "Manifeste Cfx détecté. Ce format nécessite un serveur FiveM."),
        (_, "rpf") => {
            if let Ok((kind, claims)) = fivem_rpf(path) {
                Rule {
                    kind, message: "RPF7 client avec assembly.xml et entrées d’ajout vérifiées.",
                    game: Some(Game::FiveM), destination: Some(format!("mods/{file}")), claims,
                }
            } else if valid_rpf(path)? {
                rule("Archive RPF", "Confirmez une installation GTA V et le chemin d’un RPF existant, ou conservez le fichier dans le profil.")
            } else {
                rule("Fichier inconnu", "Le fichier ne présente pas un en-tête RPF7 lisible.")
            }
        }
        (_, "ini" | "txt") if is_preset(path)? => rule(
            "Preset ReShade", "Preset avec Techniques. Choisissez son installation, ou conservez-le dans le profil."
        ),
        (_, "png") if png_header(path)? => rule(
            "Image PNG",
            "Peut servir de layer si l’effet Layer.fx est configuré pour charger Layer.png.",
        ),
        (_, "awc" | "rel") => rule("Audio", "Ce fichier nécessite une archive ou une ressource appropriée. Destination libre non déduite."),
        (_, "ytd") => rule("Texture", "Dictionnaire de textures. Destination libre non déduite."),
        (_, "ydd" | "ydr" | "yft" | "ymap" | "ytyp" | "ybn") => rule("Ressource GTA", "Ce fichier nécessite un conteneur ou une ressource appropriée."),
        (_, "fx" | "fxh") => rule("Effet visuel", "Le shader et ses dépendances sont conservables dans le profil."),
        (_, "asi" | "dll" | "exe" | "bat" | "cmd" | "ps1" | "msi" | "com" | "scr" | "lua" | "js") => rule(
            "Code ou exécutable", "Le contenu peut être conservé. Son déploiement est désactivé."
        ),
        (_, "oiv") => rule("Paquet OpenIV", "Le paquet complet est conservable. ModShift ne lance aucun programme d’installation de mod."),
        _ => rule("À identifier", "Aucune destination confirmée. Conservez ce fichier dans le profil ou ignorez-le."),
    })
}

pub(crate) fn manual_destination(
    rule: &Rule,
    game: Game,
    destination: &str,
    filename: &str,
) -> Result<String> {
    let relative = paths::relative(destination)?;
    let path = relative.to_ascii_lowercase();
    if rule.kind == "Preset ReShade" {
        ensure!(
            path == "modshift/reshadepreset.ini",
            "Le preset géré doit cibler ModShift/ReShadePreset.ini."
        );
    } else if rule.kind == "Image PNG" {
        ensure!(
            path == "modshift/textures/layer.png",
            "Le layer géré doit cibler ModShift/Textures/Layer.png."
        );
    } else {
        ensure!(
            rule.kind == "Archive RPF" && matches!(game, Game::Legacy | Game::Enhanced),
            "Ce fichier ne dispose pas d’une règle de déploiement manuel."
        );
        let basename = path.rsplit('/').next().unwrap_or("");
        ensure!(
            filename
                .rsplit('/')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case(basename)),
            "Le nom du RPF doit correspondre au fichier d’origine."
        );
        let allowed = (path.starts_with("x64/audio/sfx/") && path.split('/').count() == 4)
            || matches!(
                path.as_str(),
                "update/update.rpf" | "update/update2.rpf" | "common.rpf"
            )
            || (path.starts_with("update/x64/dlcpacks/")
                && path.split('/').count() == 5
                && basename == "dlc.rpf")
            || (!path.contains('/')
                && basename
                    .strip_prefix("x64")
                    .and_then(|s| s.strip_suffix(".rpf"))
                    .is_some_and(|s| s.len() == 1 && s.as_bytes()[0].is_ascii_lowercase()));
        ensure!(allowed, "Sélectionnez un chemin RPF GTA V pris en charge.");
    }
    Ok(relative)
}

fn png_header(path: &Path) -> Result<bool> {
    let mut file = File::open(path)?;
    if file.metadata()?.len() > 32 * 1024 * 1024 {
        return Ok(false);
    }
    let mut header = [0; 24];
    if file.read_exact(&mut header).is_err() || &header[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return Ok(false);
    }
    Ok(header[16..]
        .as_chunks::<4>()
        .0
        .iter()
        .all(|bytes| (1..=8192).contains(&u32::from_be_bytes(*bytes))))
}

fn is_preset(path: &Path) -> Result<bool> {
    let mut buffer = Vec::new();
    File::open(path)?
        .take(1024 * 1024 + 1)
        .read_to_end(&mut buffer)?;
    if buffer.len() > 1024 * 1024 {
        return Ok(false);
    }
    let Ok(text) = std::str::from_utf8(&buffer) else {
        return Ok(false);
    };
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with('[') {
            break;
        }
        if line
            .split_once('=')
            .is_some_and(|(key, _)| key.trim() == "Techniques")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        bytes[offset..offset + 4]
            .try_into()
            .expect("fixed RPF field"),
    )
}

fn rpf_header(file: &mut File) -> Result<(usize, usize, u32)> {
    let mut header = [0; 16];
    file.read_exact(&mut header)?;
    ensure!(u32_at(&header, 0) == 0x52504637, "En-tête RPF7 absent.");
    let entries = u32_at(&header, 4) as usize;
    let names = u32_at(&header, 8) as usize;
    let encryption = u32_at(&header, 12);
    ensure!(
        entries > 0 && 16 + entries as u64 * 16 + names as u64 <= file.metadata()?.len(),
        "Table du RPF tronquée."
    );
    ensure!(
        matches!(encryption, 0 | 0x4e45504f | 0xffffff9 | 0xfefffff),
        "Chiffrement RPF inconnu."
    );
    Ok((entries, names, encryption))
}

fn valid_rpf(path: &Path) -> Result<bool> {
    Ok(rpf_header(&mut File::open(path)?).is_ok())
}

fn fivem_rpf(path: &Path) -> Result<(&'static str, Vec<String>)> {
    let mut file = File::open(path)?;
    let (entries, names, encryption) = rpf_header(&mut file)?;
    ensure!(matches!(encryption, 0 | 0x4e45504f) && entries <= 600_000 && names <= 8 * 1024 * 1024);
    let mut table = vec![0; entries * 16];
    let mut strings = vec![0; names];
    file.read_exact(&mut table)?;
    file.read_exact(&mut strings)?;
    let entry = |index: usize| &table[index * 16..index * 16 + 16];
    let children = |directory: &[u8]| -> Result<std::ops::Range<usize>> {
        ensure!(u32_at(directory, 4) == 0x7fffff00);
        let start = u32_at(directory, 8) as usize;
        let count = u32_at(directory, 12) as usize;
        ensure!(start > 0 && start + count <= entries);
        Ok(start..start + count)
    };
    let mut members = std::collections::BTreeMap::new();
    let mut visited = vec![false; entries];
    let mut stack = vec![(String::new(), 0, 0)];
    while let Some((parent, index, depth)) = stack.pop() {
        ensure!(depth <= 24 && !std::mem::replace(&mut visited[index], true));
        let item = entry(index);
        let dir = u32_at(item, 4) == 0x7fffff00;
        let member = if index == 0 {
            String::new()
        } else {
            let offset = if dir {
                u32_at(item, 0) as usize
            } else {
                u16::from_le_bytes([item[0], item[1]]) as usize
            };
            let start = strings.get(offset..).context("Nom RPF tronqué.")?;
            let end = start
                .iter()
                .position(|byte| *byte == 0)
                .context("Nom RPF incomplet.")?;
            let name = std::str::from_utf8(&start[..end])?;
            ensure!(!name.contains(['/', '\\']));
            let name = paths::relative(name)?;
            format!("{parent}{name}").to_ascii_lowercase()
        };
        if dir {
            for child in children(item)? {
                stack.push((
                    if member.is_empty() {
                        String::new()
                    } else {
                        format!("{member}/")
                    },
                    child,
                    depth + 1,
                ));
            }
        } else {
            ensure!(members.insert(member, index).is_none());
        }
    }
    let manifest = entry(
        *members
            .get("assembly.xml")
            .context("assembly.xml absent.")?,
    );
    let compressed = u32_at(manifest, 2) & 0x00ff_ffff;
    let block = u32_at(manifest, 5) & 0x00ff_ffff;
    let size = u32_at(manifest, 8) as u64;
    let offset = u64::from(block) * 512;
    let stored = if compressed == 0 {
        size
    } else {
        u64::from(compressed)
    };
    ensure!(
        u32_at(manifest, 12) == 0
            && stored <= 1024 * 1024
            && size <= 1024 * 1024
            && offset >= (16 + table.len() + strings.len()) as u64
            && offset + stored <= file.metadata()?.len()
    );
    file.seek(SeekFrom::Start(offset))?;
    let mut xml = Vec::new();
    let reader = file.take(stored);
    if compressed == 0 {
        reader.take(size + 1).read_to_end(&mut xml)?;
    } else {
        DeflateDecoder::new(reader)
            .take(size + 1)
            .read_to_end(&mut xml)?;
    }
    ensure!(xml.len() as u64 == size);
    let text = std::str::from_utf8(&xml)?.trim_start_matches('\u{feff}');
    let parsed = roxmltree::Document::parse(text)?;
    let package = parsed.root_element();
    ensure!(package.has_tag_name("package") && package.attribute("target") == Some("Five"));
    let guid = package
        .attribute("id")
        .context("Identifiant FiveM absent.")?
        .parse::<Uuid>()?;
    let metadata = child(package, "metadata").context("Métadonnées absentes.")?;
    let version = child(metadata, "version").context("Version absente.")?;
    ensure!(
        child(metadata, "name").and_then(|n| n.text()).is_some()
            && child(metadata, "description")
                .and_then(|n| n.text())
                .is_some()
            && child(metadata, "author")
                .and_then(|a| child(a, "displayName"))
                .and_then(|n| n.text())
                .is_some()
            && child(version, "major").is_some()
            && child(version, "minor").is_some()
    );
    let content = child(package, "content").context("Contenu absent.")?;
    let mut claims = vec![format!("id:{guid}")];
    let mut supported_kind = None;
    for add in content
        .descendants()
        .filter(|n| n.has_tag_name("add"))
        .take(10_001)
    {
        let source = paths::relative(add.attribute("source").context("Source absente.")?)?
            .to_ascii_lowercase();
        ensure!(members.contains_key(&format!("content/{source}")) && claims.len() <= 10_000);
        let output =
            paths::relative(add.text().context("Cible absente.")?.trim())?.to_ascii_lowercase();
        let kind = if output.contains("/audio/")
            || output.starts_with("audio/")
            || output.ends_with(".awc")
        {
            "Audio FiveM"
        } else if output.ends_with(".ytd") {
            "Textures FiveM"
        } else {
            "Pack client FiveM"
        };
        supported_kind = Some(match supported_kind {
            Some(previous) if previous != kind => "Pack client FiveM",
            _ => kind,
        });
        let mut archive_parts = Vec::new();
        for archive in add.ancestors().skip(1).take_while(|n| *n != content) {
            ensure!(archive.has_tag_name("archive"));
            archive_parts.push(
                paths::relative(
                    archive
                        .attribute("path")
                        .context("Archive cible absente.")?,
                )?
                .to_ascii_lowercase(),
            );
        }
        archive_parts.reverse();
        archive_parts.push(output);
        claims.push(format!("asset:{}", archive_parts.join(" > ")));
    }
    Ok((supported_kind.context("Aucun ajout vérifiable.")?, claims))
}

fn child<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
    name: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    node.children().find(|c| c.has_tag_name(name))
}
