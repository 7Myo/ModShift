use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Offer {
    pub version: String,
    pub url: String,
    pub digest: String,
    pub size: u64,
}

fn version(input: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<_> = input
        .strip_prefix('v')
        .unwrap_or(input)
        .split('.')
        .collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ))
}

pub fn release(value: &serde_json::Value, current: &str) -> Result<Option<Offer>> {
    ensure!(
        value["draft"] == false && value["prerelease"] == false,
        "Version non publique."
    );
    let tag = value["tag_name"].as_str().context("Version absente.")?;
    let latest = version(tag).context("Version invalide.")?;
    if latest <= version(current).context("Version locale invalide.")? {
        return Ok(None);
    }
    let number = tag.strip_prefix('v').context("Tag invalide.")?;
    let name = format!("ModShift_{number}_x64-setup.exe");
    let asset = value["assets"]
        .as_array()
        .context("Fichiers absents.")?
        .iter()
        .find(|a| a["name"] == name)
        .context("Installateur non disponible.")?;
    let url = format!("https://github.com/7Myo/ModShift/releases/download/{tag}/{name}");
    ensure!(
        asset["browser_download_url"].as_str() == Some(&url),
        "Origine de l’installateur invalide."
    );
    let digest = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .context("Empreinte GitHub absente.")?;
    ensure!(
        digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()),
        "Empreinte invalide."
    );
    let size = asset["size"].as_u64().context("Taille absente.")?;
    ensure!(
        size > 0 && size <= 100 * 1024 * 1024,
        "Taille de mise à jour invalide."
    );
    Ok(Some(Offer {
        version: number.into(),
        url,
        digest: digest.to_lowercase(),
        size,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest() -> serde_json::Value {
        serde_json::json!({"draft":false,"prerelease":false,"tag_name":"v1.0.2","assets":[{"name":"ModShift_1.0.2_x64-setup.exe","size":123,"digest":format!("sha256:{}", "a".repeat(64)),"browser_download_url":"https://github.com/7Myo/ModShift/releases/download/v1.0.2/ModShift_1.0.2_x64-setup.exe"}]})
    }
    #[test]
    fn offers_only_newer_complete_stable_releases() {
        assert!(release(&manifest(), "1.0.1").unwrap().is_some());
        assert!(release(&manifest(), "1.0.2").unwrap().is_none());
        assert!(release(&manifest(), "2.0.0").unwrap().is_none());
        let mut m = manifest();
        m["prerelease"] = true.into();
        assert!(release(&m, "1.0.1").is_err());
    }
    #[test]
    fn rejects_missing_hash_untrusted_url_and_oversized_download() {
        for (field, value) in [
            ("digest", serde_json::Value::Null),
            (
                "browser_download_url",
                "https://example.com/evil.exe".into(),
            ),
            ("size", (101_u64 * 1024 * 1024).into()),
        ] {
            let mut m = manifest();
            m["assets"][0][field] = value;
            assert!(release(&m, "1.0.1").is_err());
        }
    }
}
