use crate::import::Candidate;
use crate::*;
use serde_json::{json, Value};

pub(crate) fn documentation(name: &str) -> bool {
    matches!(
        name.rsplit('/')
            .next()
            .unwrap_or(name)
            .to_lowercase()
            .as_str(),
        "readme.txt"
            | "readme.md"
            | "readme"
            | "license"
            | "license.txt"
            | "instructions.txt"
            | "desktop.ini"
            | ".ds_store"
            | "thumbs.db"
    )
}
pub(crate) struct Route {
    pub installation: String,
    pub relative: String,
    pub extra: Vec<(String, Vec<u8>)>,
}
fn read(path: &Path) -> Result<String> {
    ensure!(
        fs::metadata(path)?.len() <= 2 * 1024 * 1024,
        "Configuration trop volumineuse."
    );
    Ok(fs::read_to_string(path)?
        .trim_start_matches('\u{feff}')
        .to_owned())
}
fn get(text: &str, section: &str, key: &str) -> Option<String> {
    let mut current = "";
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') && line.ends_with(']') {
            current = &line[1..line.len() - 1];
        }
        if current.eq_ignore_ascii_case(section) {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    return Some(v.trim().to_owned());
                }
            }
        }
    }
    None
}
fn set(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut current = "";
    let mut insert = if section.is_empty() { Some(0) } else { None };
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            current = &t[1..t.len() - 1];
            if current.eq_ignore_ascii_case(section) {
                insert = Some(i + 1);
            }
        }
        if current.eq_ignore_ascii_case(section)
            && line
                .split_once('=')
                .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
        {
            lines[i] = format!("{key}={value}");
            return lines.join("\n") + "\n";
        }
    }
    if let Some(i) = insert {
        lines.insert(i, format!("{key}={value}"));
    } else {
        lines.push(format!("[{section}]"));
        lines.push(format!("{key}={value}"));
    }
    lines.join("\n") + "\n"
}
fn config_relative(root: &Path, base: &str, raw: &str) -> Result<String> {
    let mut raw = raw.trim().trim_matches('"').replace('\\', "/");
    ensure!(!raw.contains('%'), "Variable ReShade non résolue.");
    let mut absolute = false;
    if raw.starts_with('/') || raw.contains(':') {
        let prefix = format!(
            "{}/",
            root.to_string_lossy()
                .replace('\\', "/")
                .trim_end_matches('/')
        );
        ensure!(
            raw.to_lowercase().starts_with(&prefix.to_lowercase()),
            "Chemin ReShade externe non géré : {raw}"
        );
        raw = raw[prefix.len()..].to_owned();
        absolute = true;
    }
    let mut parts: Vec<&str> = if absolute {
        vec![]
    } else {
        base.split('/').filter(|p| !p.is_empty()).collect()
    };
    for part in raw.trim_end_matches("/**").split('/') {
        match part {
            "" | "." => {}
            ".." => {
                ensure!(parts.pop().is_some(), "Chemin ReShade hors du jeu.");
            }
            p => parts.push(p),
        }
    }
    paths::relative(&parts.join("/"))
}
impl Engine {
    fn original_text(&self, root: &Path, relative: &str) -> Result<String> {
        let target = paths::target(root, relative)?;
        if let Some(m) = self.state.managed.values().find(|m| {
            self.resolve(&m.destination)
                .is_ok_and(|p| paths::equivalent(&p, &target))
        }) {
            return match &m.original {
                Some(hash) => read(&self.verified_blob(hash)?),
                None => Ok(String::new()),
            };
        }
        if target.is_file() {
            read(&target)
        } else {
            Ok(String::new())
        }
    }

    fn pick_installation(&self, choices: Vec<&Installation>, preferred: &str) -> Result<String> {
        let mut unique: Vec<&Installation> = Vec::new();
        for i in choices {
            if !detect::validate(&i.root)
                .is_ok_and(|(game, root)| game == i.game && paths::equivalent(&root, &i.root))
            {
                continue;
            }
            if !unique.iter().any(|u| paths::equivalent(&u.root, &i.root)) {
                unique.push(i);
            }
        }
        if let Some(i) = unique.iter().find(|i| i.id == preferred) {
            return Ok(i.id.clone());
        }
        if unique.len() == 1 {
            return Ok(unique[0].id.clone());
        }
        let selected = self
            .state
            .profiles
            .iter()
            .find(|p| Some(&p.id) == self.state.selected.as_ref())
            .and_then(|p| p.folder.as_ref());
        if let Some(i) = unique
            .iter()
            .find(|i| selected.is_some_and(|p| paths::equivalent(p, &i.root)))
        {
            return Ok(i.id.clone());
        }
        let client_hint = self
            .state
            .installations
            .iter()
            .find(|i| i.game == Game::FiveM && i.id == preferred)
            .map(|i| &i.root)
            .or_else(|| {
                selected.filter(|p| {
                    self.state
                        .installations
                        .iter()
                        .any(|i| i.game == Game::FiveM && paths::equivalent(p, &i.root))
                })
            });
        let mut linked = Vec::new();
        for client in self.state.installations.iter().filter(|i| {
            i.game == Game::FiveM
                && client_hint.is_none_or(|p| paths::equivalent(p, &i.root))
                && detect::validate(&i.root).is_ok_and(|(game, root)| {
                    game == Game::FiveM && paths::equivalent(&root, &i.root)
                })
        }) {
            if let Ok(ini) = read(&paths::target(&client.root, "CitizenFX.ini")?) {
                if let Some(path) = get(&ini, "Game", "IVPath") {
                    let Ok(linked_root) = fs::canonicalize(Path::new(path.trim_matches('"')))
                    else {
                        continue;
                    };
                    if let Some(i) = unique
                        .iter()
                        .find(|i| paths::equivalent(&i.root, &linked_root))
                    {
                        if !linked.contains(&i.id) {
                            linked.push(i.id.clone());
                        }
                    }
                }
            }
        }
        if linked.len() == 1 {
            return Ok(linked.remove(0));
        }
        bail!(
            "{} installations possibles. Localisez ou sélectionnez la destination compatible.",
            unique.len()
        )
    }
    pub(crate) fn route_file(&self, file: &Candidate, preferred: &str) -> Result<Route> {
        let name = file.name.replace('\\', "/");
        let lower = name.to_lowercase();
        let basename = lower.rsplit('/').next().unwrap();
        let extension = basename.rsplit('.').next().unwrap_or("");
        ensure!(
            !matches!(
                extension,
                "exe" | "dll" | "asi" | "bat" | "cmd" | "ps1" | "lua" | "js" | "msi"
            ),
            "Code non déployé : {}",
            file.name
        );
        let roots = ["citizen", "common", "platform", "mods", "x64", "update"];
        let mut logical = name.clone();
        let source = file.source.to_lowercase();
        if roots.contains(&source.as_str()) && !lower.starts_with(&(source.clone() + "/")) {
            logical = format!("{}/{name}", file.source);
        }
        let parts: Vec<_> = logical.split('/').collect();
        if let Some(at) = parts
            .iter()
            .position(|p| roots.contains(&p.to_lowercase().as_str()))
        {
            logical = parts[at..].join("/");
        }
        let l = logical.to_lowercase();
        let citizen = if l.starts_with("citizen/") {
            Some(logical.clone())
        } else if l.starts_with("common/") || l.starts_with("platform/") {
            Some(format!("citizen/{logical}"))
        } else {
            match basename {
                "bloodfx.dat" => Some("citizen/common/data/effects/bloodfx.dat".into()),
                "visualsettings.dat" => Some("citizen/common/data/visualsettings.dat".into()),
                "hud.gfx" | "hud_reticle.gfx" => Some(format!("citizen/common/data/ui/{basename}")),
                _ => None,
            }
        };
        let citizen = citizen.or_else(|| {
            if extension != "xml" {
                return None;
            }
            let xml = read(&file.path).ok()?;
            let document = roxmltree::Document::parse(&xml).ok()?;
            if matches!(
                document.root_element().tag_name().name(),
                "timecycle_keyframe_data" | "timecycle_modifier_data"
            ) {
                Some(format!("citizen/common/data/timecycle/{basename}"))
            } else {
                None
            }
        });
        if let Some(relative) = citizen {
            ensure!(
                matches!(
                    extension,
                    "dat"
                        | "xml"
                        | "meta"
                        | "ymt"
                        | "ytd"
                        | "ydr"
                        | "ydd"
                        | "yft"
                        | "ypt"
                        | "ymap"
                        | "ytyp"
                        | "ybn"
                        | "rpf"
                        | "gfx"
                        | "fxc"
                        | "txt"
                ),
                "Ressource citizen non reconnue : {name}"
            );
            let id = self.pick_installation(
                self.state
                    .installations
                    .iter()
                    .filter(|i| i.game == Game::FiveM)
                    .collect(),
                preferred,
            )?;
            return Ok(Route {
                installation: id,
                relative: paths::relative(&relative)?,
                extra: vec![],
            });
        }
        if file.rule.kind == "Image PNG" {
            return self.layer_route(file, preferred);
        }
        if let Some(game) = file.rule.game {
            let id = self.pick_installation(
                self.state
                    .installations
                    .iter()
                    .filter(|i| i.game == game)
                    .collect(),
                preferred,
            )?;
            return Ok(Route {
                installation: id,
                relative: file
                    .rule
                    .destination
                    .clone()
                    .context("Destination inconnue.")?,
                extra: vec![],
            });
        }
        if file.rule.kind == "Archive RPF" {
            let mut found = Vec::new();
            for i in self
                .state
                .installations
                .iter()
                .filter(|i| i.game != Game::FiveM)
            {
                let probes = [
                    logical.clone(),
                    format!("x64/audio/sfx/{}", name.rsplit('/').next().unwrap()),
                    name.rsplit('/').next().unwrap().to_owned(),
                ];
                for relative in probes {
                    if catalog::manual_destination(&file.rule, i.game, &relative, &name).is_ok()
                        && paths::target(&i.root, &relative)?.is_file()
                    {
                        found.push((i, relative));
                        break;
                    }
                }
            }
            let id = self.pick_installation(found.iter().map(|(i, _)| *i).collect(), preferred)?;
            let relative = found.into_iter().find(|(i, _)| i.id == id).unwrap().1;
            return Ok(Route {
                installation: id,
                relative,
                extra: vec![],
            });
        }
        bail!("{} : destination non déterminable ({}). Les ressources internes d’un RPF nécessitent un conteneur préparé, pas une copie à sa racine.",name,file.rule.kind)
    }
    fn layer_route(&self, file: &Candidate, preferred: &str) -> Result<Route> {
        let mut contexts = Vec::new();
        for i in &self.state.installations {
            if !i.root.is_dir() {
                continue;
            }
            for base in ["plugins", ""] {
                let config = if base.is_empty() {
                    "ReShade.ini".into()
                } else {
                    format!("{base}/ReShade.ini")
                };
                let dll = if base.is_empty() {
                    "dxgi.dll".into()
                } else {
                    format!("{base}/dxgi.dll")
                };
                if paths::target(&i.root, &config)?.is_file()
                    && paths::target(&i.root, &dll)?.is_file()
                    && fs::metadata(paths::target(&i.root, &dll)?)?.len() <= 64 * 1024 * 1024
                    && fs::read(paths::target(&i.root, &dll)?)?.starts_with(b"MZ")
                {
                    contexts.push((i, base.to_owned(), config));
                    break;
                }
            }
        }
        ensure!(!contexts.is_empty(),"ReShade non détecté. Installez une version compatible et son effet Layer ; ModShift ne forcera pas une DLL bloquée par FiveM.");
        let id =
            self.pick_installation(contexts.iter().map(|(i, _, _)| *i).collect(), preferred)?;
        let (i, base, config_rel) = contexts.into_iter().find(|(i, _, _)| i.id == id).unwrap();
        let config = self.original_text(&i.root, &config_rel)?;
        let default_shaders = ".\\reshade-shaders\\Shaders\\**";
        let default_textures = ".\\reshade-shaders\\Textures\\**";
        let shaders =
            get(&config, "GENERAL", "EffectSearchPaths").unwrap_or(default_shaders.into());
        let textures =
            get(&config, "GENERAL", "TextureSearchPaths").unwrap_or(default_textures.into());
        let mut shader = None;
        for raw in shaders.split(',') {
            let dir = config_relative(&i.root, &base, raw)?;
            let path = paths::target(&i.root, &dir)?;
            if !path.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&path)
                .max_depth(5)
                .follow_links(false)
                .into_iter()
                .take(2001)
            {
                let entry = entry?;
                if entry
                    .file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("Layer.fx")
                {
                    paths::root(entry.path())?;
                    let source = read(entry.path())?;
                    if source.contains("LAYER_SOURCE")
                        && source.contains("Layer.png")
                        && source.contains("technique Layer")
                    {
                        shader = Some(());
                        break;
                    }
                }
            }
        }
        ensure!(shader.is_some(),"ReShade est présent, mais aucun Layer.fx compatible (SweetFX Layer.png) n’est installé dans ses chemins configurés.");
        let reader = png::Decoder::new(std::io::BufReader::new(File::open(&file.path)?));
        let mut decoder = reader;
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        decoder.set_limits(png::Limits {
            bytes: 64 * 1024 * 1024,
        });
        let mut image = decoder.read_info()?;
        let size = image.output_buffer_size().context("Image trop grande.")?;
        ensure!(size <= 64 * 1024 * 1024, "Image trop grande.");
        let mut buffer = vec![0; size];
        let frame = image.next_frame(&mut buffer)?;
        let basename = file
            .name
            .rsplit('/')
            .next()
            .unwrap_or(&file.name)
            .to_lowercase();
        let named = ["layer", "crosshair", "reticle"]
            .iter()
            .any(|key| basename.contains(key));
        let stride = match frame.color_type {
            png::ColorType::Rgba => 4,
            png::ColorType::GrayscaleAlpha => 2,
            _ => 0,
        };
        let transparent = if stride > 0 {
            buffer[..frame.buffer_size()]
                .chunks_exact(stride)
                .filter(|pixel| pixel[stride - 1] < 32)
                .count()
        } else {
            0
        };
        ensure!(named || transparent*5 >= frame.width as usize*frame.height as usize*4,"Cette image ne présente pas les indices d’un calque/crosshair. Son emplacement ne peut pas être déduit de l’extension PNG seule.");
        let texture_dir = config_relative(
            &i.root,
            &base,
            textures
                .split(',')
                .next()
                .context("Chemin de textures absent.")?,
        )?;

        let preset_relative = config_relative(
            &i.root,
            &base,
            &get(&config, "GENERAL", "PresetPath").unwrap_or("ReShadePreset.ini".into()),
        )?;

        let preset = self.original_text(&i.root, &preset_relative)?;
        let definitions = get(&preset, "", "PreprocessorDefinitions").unwrap_or_else(|| {
            get(&config, "GENERAL", "PreprocessorDefinitions").unwrap_or_default()
        });
        let image_name = definitions
            .split(',')
            .filter_map(|s| s.split_once('='))
            .find(|(k, _)| k.trim() == "LAYER_SOURCE")
            .map(|(_, v)| v.trim().trim_matches('"'))
            .unwrap_or("Layer.png");
        ensure!(
            image_name.to_lowercase().ends_with(".png"),
            "Le shader Layer attend un format autre que PNG."
        );
        let relative = format!("{texture_dir}/{}", paths::relative(image_name)?);

        let list = get(&preset, "", "Techniques").unwrap_or_default();
        let enabled = if list
            .split(',')
            .any(|t| t.trim() == "Layer@Layer.fx" || t.trim() == "Layer")
        {
            list
        } else {
            format!(
                "{}Layer@Layer.fx",
                if list.is_empty() {
                    String::new()
                } else {
                    list + ","
                }
            )
        };
        let preset = set(&preset, "", "Techniques", &enabled);
        Ok(Route {
            installation: id,
            relative,
            extra: vec![(preset_relative, preset.into_bytes())],
        })
    }
    pub fn recognize_import(&self, preferred: &str) -> Result<Value> {
        let draft = self.draft.as_ref().context("Ajoutez des fichiers.")?;
        let files:Vec<_>=draft.candidates.iter().map(|f|if documentation(&f.name){json!({"name":f.name,"ready":true,"stored":true})}else{match self.route_file(f,preferred){Ok(r)=>json!({"name":f.name,"installation":r.installation,"relative":r.relative,"ready":true}),Err(e)=>json!({"name":f.name,"reason":e.to_string(),"ready":false})}}).collect();
        Ok(
            json!({"ready":files.iter().all(|f|f["ready"]==true)&&files.iter().any(|f|f["installation"].is_string()),"files":files}),
        )
    }
}
