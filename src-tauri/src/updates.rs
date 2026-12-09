#[cfg(target_os = "windows")]
use crate::SharedEngine;
use anyhow::{ensure, Result};
use modshift_engine::updates::Offer;
use serde::Serialize;
#[cfg(target_os = "windows")]
use sha2::{Digest, Sha256};
#[cfg(target_os = "windows")]
use std::io::Write;
use std::{sync::Mutex, time::Duration};
use tauri::Manager;

pub type PendingUpdate = Mutex<Option<Offer>>;

fn client(seconds: u64) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .https_only(true)
        .user_agent("ModShift desktop updater")
        .timeout(Duration::from_secs(seconds))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()?)
}

async fn metadata(path: &str) -> Result<serde_json::Value> {
    let mut response = client(15)?
        .get(format!("https://api.github.com/repos/7Myo/ModShift/{path}"))
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 1024 * 1024,
            "Réponse GitHub trop volumineuse."
        );
        bytes.extend(chunk);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

#[derive(Serialize)]
pub struct Availability {
    version: Option<String>,
    code_changed: bool,
}

#[tauri::command]
pub async fn check_updates(app: tauri::AppHandle) -> Result<Availability, String> {
    let manifest = metadata("releases/latest").await;
    let offer = manifest
        .and_then(|m| modshift_engine::updates::release(&m, env!("CARGO_PKG_VERSION")))
        .ok()
        .flatten();
    let version = offer.as_ref().map(|o| o.version.clone());
    *app.state::<PendingUpdate>()
        .lock()
        .map_err(|e| e.to_string())? = offer;
    let code_changed = metadata("commits/main")
        .await
        .ok()
        .and_then(|v| v["sha"].as_str().map(str::to_owned))
        .is_some_and(|sha| {
            !env!("MODSHIFT_SOURCE_SHA").is_empty() && sha != env!("MODSHIFT_SOURCE_SHA")
        });
    Ok(Availability {
        version,
        code_changed,
    })
}

#[tauri::command]
pub async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        return Err("Mise à jour automatique disponible sous Windows x64.".into());
    }
    #[cfg(target_os = "windows")]
    {
        let offer = app
            .state::<PendingUpdate>()
            .lock()
            .map_err(|e| e.to_string())?
            .take()
            .ok_or("Vérifiez les mises à jour à nouveau.")?;
        let mut response = client(120)
            .map_err(|e| e.to_string())?
            .get(&offer.url)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        let mut temp = tempfile::Builder::new()
            .prefix("ModShift-update-")
            .suffix(".exe")
            .tempfile()
            .map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut size = 0_u64;
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            size += chunk.len() as u64;
            if size > offer.size {
                return Err("Taille inattendue : mise à jour refusée.".into());
            }
            hash.update(&chunk);
            temp.write_all(&chunk).map_err(|e| e.to_string())?;
        }
        if size != offer.size || format!("{:x}", hash.finalize()) != offer.digest {
            return Err("Empreinte invalide : mise à jour refusée.".into());
        }
        temp.as_file().sync_all().map_err(|e| e.to_string())?;
        tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
            let state = app.state::<SharedEngine>();
            let guard = state.lock().map_err(|e| e.to_string())?;
            let engine = guard.as_ref().map_err(Clone::clone)?;
            let snapshot = serde_json::to_value(engine.snapshot()).map_err(|e| e.to_string())?;
            if snapshot["pending"] == true {
                return Err("Terminez la récupération avant la mise à jour.".into());
            }
            let (_, path) = temp.keep().map_err(|e| e.to_string())?;
            match std::process::Command::new(&path)
                .args(["/S", "/UPDATE", "/R"])
                .spawn()
            {
                Ok(_) => {
                    app.exit(0);
                    Ok(())
                }
                Err(error) => {
                    let _ = std::fs::remove_file(path);
                    Err(error.to_string())
                }
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
}
