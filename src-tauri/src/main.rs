#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod picker;
mod updates;

use modshift_engine::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Request {
    Snapshot,
    LocateCacheInstallation {
        folder: PathBuf,
    },
    PreviewCaches {
        installation: String,
    },
    ClearCaches {
        token: String,
    },
    RecognizeImport {
        preferred: String,
    },
    SavePackage {
        id: Option<String>,
        name: String,
        installation: String,
    },
    PackageSources {
        id: String,
    },
    PreviewPackage {
        id: String,
    },
    ApplyPackage {
        token: String,
    },
    ProfileDetails {
        id: String,
    },
    FolderBase {
        folder: PathBuf,
    },
    BaseView {
        id: String,
    },
    SetBaseReference {
        id: String,
        path: PathBuf,
    },
    CaptureInstallation {
        id: String,
        name: String,
    },
    CaptureCurrent {
        id: String,
        name: String,
    },
    PreviewConfiguration {
        id: String,
    },
    CommitConfiguration {
        token: String,
    },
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
        #[serde(default)]
        updating: bool,
    },
    UndoDirect,
    PreviewImport {
        sources: Vec<PathBuf>,
    },
    CancelImport,
    Recover,
    RestoreLegacy,
}

fn dispatch(engine: &mut Engine, request: Request) -> anyhow::Result<Value> {
    match request {
        Request::Snapshot => {}
        Request::LocateCacheInstallation { folder } => {
            return Ok(
                json!({"id":engine.locate_cache_installation(&folder)?,"state":engine.snapshot()}),
            )
        }
        Request::PreviewCaches { installation } => {
            return Ok(json!(engine.preview_caches(&installation)?))
        }
        Request::ClearCaches { token } => return Ok(json!(engine.clear_caches(&token)?)),
        Request::RecognizeImport { preferred } => return engine.recognize_import(&preferred),
        Request::SavePackage {
            id,
            name,
            installation,
        } => {
            let id = engine.save_package(id.as_deref(), &name, &installation)?;
            return Ok(json!({"id":id,"state":engine.snapshot()}));
        }
        Request::PackageSources { id } => return Ok(json!(engine.package_sources(&id)?)),
        Request::PreviewPackage { id } => return engine.preview_package(&id),
        Request::ApplyPackage { token } => engine.apply_package(&token)?,
        Request::ProfileDetails { id } => {
            return Ok(serde_json::to_value(engine.profile_details(&id)?)?)
        }
        Request::FolderBase { folder } => {
            return Ok(
                json!({"base":engine.discover_folder_base(&folder)?,"state":engine.snapshot()}),
            )
        }
        Request::BaseView { id } => return Ok(serde_json::to_value(engine.base_view(&id)?)?),
        Request::SetBaseReference { id, path } => engine.set_base_reference(&id, &path)?,
        Request::CaptureInstallation { id, name } => {
            return Ok(
                json!({"id":engine.capture_installation(&id,&name)?,"state":engine.snapshot()}),
            )
        }
        Request::CaptureCurrent { id, name } => {
            return Ok(json!({"id":engine.capture_current(&id,&name)?,"state":engine.snapshot()}))
        }
        Request::PreviewConfiguration { id } => {
            return Ok(serde_json::to_value(engine.preview_configuration(&id)?)?)
        }
        Request::CommitConfiguration { token } => engine.commit_configuration(&token)?,
        Request::EditProfile {
            id,
            name,
            folder,
            duplicate,
        } => {
            if id.is_none() && !duplicate {
                engine.create_desktop_profile(
                    &name,
                    folder
                        .as_deref()
                        .ok_or_else(|| anyhow::anyhow!("Choisissez un dossier."))?,
                )?;
            } else {
                engine.edit_profile(id.as_deref(), &name, folder.as_deref(), duplicate)?;
            }
        }
        Request::SelectProfile { id } => engine.select_profile(&id)?,
        Request::DeleteProfile { id } => engine.delete_profile(&id)?,
        Request::InstallDirect {
            id,
            replace,
            updating,
        } => {
            return Ok(
                json!({"result": engine.install_desktop(&id, replace, updating)?, "state": engine.snapshot()}),
            )
        }
        Request::UndoDirect => engine.undo_direct()?,
        Request::PreviewImport { sources } => {
            return Ok(serde_json::to_value(engine.preview_import(&sources)?)?)
        }
        Request::CancelImport => engine.cancel_import(),
        Request::Recover => engine.recover()?,
        Request::RestoreLegacy => engine.activate(None)?,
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
    Repository,
    SteamHelp,
    EpicHelp,
    RockstarHelp,
    FiveMHelp,
}

#[tauri::command]
fn open_official(app: tauri::AppHandle, link: OfficialLink) -> Result<(), String> {
    let url = match link {
        OfficialLink::Github => "https://github.com/7Myo",
        OfficialLink::Reshade => "https://reshade.me/",
        OfficialLink::Repository => "https://github.com/7Myo/ModShift/commits/main",
        OfficialLink::SteamHelp => "https://help.steampowered.com/en/faqs/view/0C48-FCBD-DA71-93EB",
        OfficialLink::EpicHelp => "https://www.epicgames.com/help/en-US/c-Category_EpicGamesStore/c-EpicGamesStore_LauncherSupport/how-do-i-verify-game-files-in-the-epic-games-launcher-a000084923",
        OfficialLink::RockstarHelp => "https://support.rockstargames.com/articles/1LPrvXoriD2629aSKW2gnQ/how-to-verify-game-files-in-the-rockstar-games-launcher",
        OfficialLink::FiveMHelp => "https://docs.fivem.net/docs/client-manual/installing-fivem/",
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
            let store = Engine::open(&path)
                .and_then(|mut engine| {
                    engine.refresh_base_profiles()?;
                    Ok(engine)
                })
                .map_err(|error| format!("{error:#}"));
            app.manage(Mutex::new(store));
            app.manage(updates::PendingUpdate::new(None));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            modshift,
            picker::pick_sources,
            updates::check_updates,
            updates::install_update,
            native_material,
            open_official,
            open_profile_folder
        ])
        .run(tauri::generate_context!())
        .expect("Impossible de lancer ModShift");
}
