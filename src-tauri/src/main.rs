#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use modshift_engine::{Engine, Selection};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Request {
    Snapshot,
    EditProfile {
        id: Option<String>,
        name: String,
        folder: Option<PathBuf>,
        duplicate: bool,
    },
    SelectProfile {
        id: String,
    },
    DeleteProfile {
        id: String,
    },
    InstallDirect {
        id: String,
        replace: bool,
    },
    UndoDirect,
    Detect,
    SetInstallation {
        id: Option<String>,
        path: PathBuf,
    },
    CreateProfile {
        name: String,
    },
    RemoveEntry {
        profile: String,
        entry: String,
    },
    PreviewImport {
        sources: Vec<PathBuf>,
    },
    CancelImport,
    CommitImport {
        profile: String,
        selections: Vec<Selection>,
        replace: bool,
    },
    Activate {
        profile: Option<String>,
    },
    Recover,
    PreviewClean {
        installation: String,
        reference: Option<PathBuf>,
    },
    CommitClean {
        token: String,
        selection: Vec<String>,
    },
    RestoreQuarantine {
        id: String,
    },
}

fn dispatch(engine: &mut Engine, request: Request) -> anyhow::Result<Value> {
    match request {
        Request::Snapshot => {}
        Request::EditProfile {
            id,
            name,
            folder,
            duplicate,
        } => engine.edit_profile(id.as_deref(), &name, folder.as_deref(), duplicate)?,
        Request::SelectProfile { id } => engine.select_profile(&id)?,
        Request::DeleteProfile { id } => engine.delete_profile(&id)?,
        Request::InstallDirect { id, replace } => {
            return Ok(
                json!({"result": engine.install_direct(&id, replace)?, "state": engine.snapshot()}),
            )
        }
        Request::UndoDirect => engine.undo_direct()?,
        Request::Detect => engine.detect()?,
        Request::SetInstallation { id, path } => engine.set_installation(id.as_deref(), &path)?,
        Request::CreateProfile { name } => {
            return Ok(json!({
                "profile": engine.create_profile(&name)?,
                "state": engine.snapshot()
            }))
        }
        Request::RemoveEntry { profile, entry } => engine.remove_entry(&profile, &entry)?,
        Request::PreviewImport { sources } => {
            return Ok(serde_json::to_value(engine.preview_import(&sources)?)?)
        }
        Request::CancelImport => engine.cancel_import(),
        Request::CommitImport {
            profile,
            selections,
            replace,
        } => {
            return Ok(json!({
                "result": engine.commit_import(&profile, &selections, replace)?,
                "state": engine.snapshot(),
            }));
        }
        Request::Activate { profile } => engine.activate(profile.as_deref())?,
        Request::Recover => engine.recover()?,
        Request::PreviewClean {
            installation,
            reference,
        } => {
            return Ok(serde_json::to_value(
                engine.preview_clean(&installation, reference.as_deref())?,
            )?);
        }
        Request::CommitClean { token, selection } => engine.commit_clean(&token, &selection)?,
        Request::RestoreQuarantine { id } => engine.restore_quarantine(&id)?,
    }
    Ok(serde_json::to_value(engine.snapshot())?)
}

type SharedEngine = Mutex<Result<Engine, String>>;

#[tauri::command]
async fn modshift(app: tauri::AppHandle, request: Request) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let engine: State<SharedEngine> = app.state();
        let mut engine = engine
            .lock()
            .map_err(|_| "Moteur indisponible. Relancez ModShift.".to_owned())?;
        let engine = engine.as_mut().map_err(|error| error.clone())?;
        dispatch(engine, request).map_err(|error| format!("{error:#}"))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum OfficialLink {
    Github,
    Reshade,
    Rockstar,
    Steam,
    Epic,
    FiveM,
}

#[tauri::command]
fn open_official(app: tauri::AppHandle, link: OfficialLink) -> Result<(), String> {
    let url = match link {
        OfficialLink::Github => "https://github.com/7Myo",
        OfficialLink::Reshade => "https://reshade.me/",
        OfficialLink::Rockstar => "https://support.rockstargames.com/articles/1LPrvXoriD2629aSKW2gnQ/how-to-verify-game-files-in-the-rockstar-games-launcher",
        OfficialLink::Steam => "https://help.steampowered.com/en/faqs/view/0C48-FCBD-DA71-93EB",
        OfficialLink::Epic => "https://www.epicgames.com/help/c-32735058/c-36403860/a17813569",
        OfficialLink::FiveM => "https://docs.fivem.net/docs/server-manual/server-commands/#sv_purelevel-level",
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn open_profile_folder(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let path = {
        let engine: State<SharedEngine> = app.state();
        let guard = engine.lock().map_err(|e| e.to_string())?;
        guard
            .as_ref()
            .map_err(|e| e.clone())?
            .profile_folder(&id)
            .map_err(|e| e.to_string())?
    };
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn native_material(window: tauri::WebviewWindow) -> bool {
    #[cfg(target_os = "windows")]
    {
        use tauri::window::{Effect, EffectsBuilder};
        return window
            .set_effects(EffectsBuilder::new().effect(Effect::Mica).build())
            .is_ok();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        false
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let path = app.path().app_local_data_dir()?;
            #[cfg(debug_assertions)]
            let path = std::env::var_os("MODSHIFT_TEST_HOME")
                .map(PathBuf::from)
                .unwrap_or(path);
            let store = Engine::open(&path).map_err(|error| format!("{error:#}"));
            app.manage(Mutex::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            modshift,
            native_material,
            open_official,
            open_profile_folder
        ])
        .run(tauri::generate_context!())
        .expect("Impossible de lancer ModShift");
}
