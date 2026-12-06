use anyhow::{bail, ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, Metadata},
    io,
    path::{Path, PathBuf},
};

pub(crate) fn relative(raw: &str) -> Result<String> {
    let path = raw.replace('\\', "/");
    ensure!(path.len() <= 512, "Chemin trop long : {raw}");
    for name in path.split('/') {
        let stem = name
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "NUL" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
        ensure!(
            !name.is_empty()
                && name.len() <= 255
                && !name.ends_with(['.', ' '])
                && !device
                && !name.contains([':', '*', '?', '"', '<', '>', '|', '~'])
                && !name.chars().any(char::is_control),
            "Chemin refusé : {raw}"
        );
    }
    Ok(path)
}

pub(crate) fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes junctions and other reparse points, even when not symlinks.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    meta.file_type().is_symlink()
}

pub(crate) fn require_plain(meta: &Metadata, path: &Path) -> Result<()> {
    ensure!(
        !is_link(meta),
        "Lien ou point de jonction refusé : {}",
        path.display()
    );
    Ok(())
}

pub(crate) fn root(path: &Path) -> Result<PathBuf> {
    ensure!(path.is_absolute(), "Sélectionnez un chemin absolu.");
    let mut components: Vec<_> = path.ancestors().collect();
    components.reverse();
    for ancestor in components {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        let metadata = fs::symlink_metadata(ancestor)
            .with_context(|| format!("Dossier inaccessible : {}", ancestor.display()))?;
        require_plain(&metadata, ancestor)?;
    }
    Ok(dunce_canonicalize(path)?)
}

// Keep regular drive paths suitable for display and Windows shell dialogs.
fn dunce_canonicalize(path: &Path) -> io::Result<PathBuf> {
    let canonical = fs::canonicalize(path)?;
    #[cfg(windows)]
    if let Some(short) = canonical
        .to_str()
        .and_then(|s| s.strip_prefix(r"\\?\"))
        .filter(|s| s.as_bytes().get(1) == Some(&b':'))
    {
        return Ok(PathBuf::from(short));
    }
    Ok(canonical)
}

pub(crate) fn target(base: &Path, rel: &str) -> Result<PathBuf> {
    let safe = relative(rel)?;
    let base = root(base)?;
    ensure!(base.is_dir(), "Dossier d’installation inaccessible.");
    let mut current = base;
    let mut parts = safe.split('/').peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                require_plain(&meta, &current)?;
                if parts.peek().is_some() && !meta.is_dir() {
                    bail!("Un fichier bloque le chemin : {}", current.display());
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).with_context(|| current.display().to_string()),
        }
    }
    Ok(current)
}

pub(crate) fn hash(path: &Path) -> Result<Option<String>> {
    let result: Result<Option<String>> = match fs::symlink_metadata(path) {
        Ok(meta) => {
            require_plain(&meta, path)?;
            ensure!(meta.is_file(), "Fichier attendu : {}", path.display());
            let mut digest = Sha256::new();
            io::copy(&mut File::open(path)?, &mut digest)?;
            Ok(Some(format!("{:x}", digest.finalize())))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    };
    result.with_context(|| format!("Vérification de {}", path.display()))
}

pub(crate) fn equivalent(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

pub(crate) fn overlap(a: &Path, b: &Path) -> bool {
    let a = a.to_string_lossy().to_lowercase();
    let b = b.to_string_lossy().to_lowercase();
    let a = Path::new(&a);
    let b = Path::new(&b);
    a.starts_with(b) || b.starts_with(a)
}
