use super::feed::{self, Package};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

pub struct Download {
    folder: TempDir,
    package: Package,
}

fn transfer(mut input: impl Read, mut output: impl Write, package: &Package) -> io::Result<()> {
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut bytes = 0u64;
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > package.size {
            return Err(io::Error::other("Unexpected download size."));
        }
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n])?;
    }
    if bytes != package.size || format!("{:x}", hasher.finalize()) != package.hash {
        return Err(io::Error::other(
            "Package verification failed. Installation blocked.",
        ));
    }
    Ok(())
}

pub fn download(package: Package) -> Result<Download, String> {
    let url = format!(
        "{}/releases/download/{}/{}",
        feed::REPO,
        package.tag,
        package.name
    );
    let body = feed::request(&url, 300)?;
    let base = std::env::temp_dir();
    let folder = tempfile::Builder::new()
        .prefix("RaveMP-")
        .tempdir_in(base)
        .map_err(|e| e.to_string())?;
    let file = File::create_new(folder.path().join(&package.name)).map_err(|e| e.to_string())?;
    transfer(body.into_reader(), file, &package).map_err(|e| e.to_string())?;
    Ok(Download { folder, package })
}

pub enum Outcome {
    Installer,
    Portable(PathBuf),
}

impl Download {
    pub fn install(self, portable_root: Option<PathBuf>) -> io::Result<Outcome> {
        let path = self.folder.path().join(&self.package.name);
        // Permit reads only during the second verification and handoff.
        let mut file = OpenOptions::new().read(true).share_mode(1).open(&path)?;
        transfer(&mut file, io::sink(), &self.package)?;
        if let Some(root) = portable_root {
            file.rewind()?;
            let dest = expand(file, &root, &self.package.tag)?;
            return Ok(Outcome::Portable(dest));
        }
        let system = std::env::var_os("SystemRoot")
            .ok_or_else(|| io::Error::other("Missing Windows folder."))?;
        Command::new(PathBuf::from(system).join(r"System32\msiexec.exe"))
            .arg("/i")
            .arg(path)
            .spawn()?;
        // Windows Installer must be able to open the MSI after we exit.
        let _ = self.folder.keep();
        Ok(Outcome::Installer)
    }
}

// Never replace the running portable app or let archive entries populate Data.
fn expand(file: File, root: &Path, tag: &str) -> io::Result<PathBuf> {
    let parent = root.parent().unwrap_or(root);
    let dest = parent.join(format!("RAVE MP {tag}"));
    if dest.try_exists()? {
        return Err(io::Error::other("The new version folder already exists."));
    }
    let temp = tempfile::Builder::new()
        .prefix("RaveMP-")
        .tempdir_in(parent)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut budget = 2_000_000_000u64;
    if archive.len() > 10000 {
        return Err(io::Error::other("Too many archive entries."));
    }
    for n in 0..archive.len() {
        let mut entry = archive.by_index(n)?;
        let path = entry
            .enclosed_name()
            .ok_or_else(|| io::Error::other("Invalid ZIP path."))?;
        if entry.is_symlink()
            || entry.name()?.contains(':')
            || path
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
            || path
                .components()
                .next()
                .is_none_or(|c| c.as_os_str().eq_ignore_ascii_case("Data"))
        {
            return Err(io::Error::other("Unsafe ZIP entry."));
        }
        if entry.is_dir() {
            continue;
        }
        let dest = temp.path().join(path);
        fs::create_dir_all(dest.parent().unwrap())?;
        let mut output = File::create_new(dest)?;
        let bytes = io::copy(&mut entry.by_ref().take(budget + 1), &mut output)?;
        budget = budget
            .checked_sub(bytes)
            .ok_or_else(|| io::Error::other("Archive too large."))?;
    }
    if !temp.path().join("portable.txt").is_file() || !temp.path().join("bin/RAVE MP.exe").is_file()
    {
        return Err(io::Error::other("Incomplete portable update."));
    }
    fs::create_dir(temp.path().join("Data"))?;
    for name in ["settings.json", "playlists.json"] {
        let source = root.join("Data").join(name);
        if source.try_exists()? {
            fs::copy(source, temp.path().join("Data").join(name))?;
        }
    }
    fs::rename(temp.path(), &dest)?;
    let _ = temp.keep();
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifies_size_and_digest_before_install() {
        let p = Package {
            tag: "v1.0.0".into(),
            name: "test.msi".into(),
            size: 3,
            hash: format!("{:x}", Sha256::digest(b"abc")),
        };
        assert!(transfer(&b"abc"[..], io::sink(), &p).is_ok());
        for data in ["abd", "ab", "abcd"] {
            assert!(transfer(data.as_bytes(), io::sink(), &p).is_err());
        }
    }
    #[test]
    fn portable_update_is_side_by_side() {
        let tmp = tempfile::tempdir().unwrap();
        let old = tmp.path().join("old");
        fs::create_dir_all(old.join("Data")).unwrap();
        fs::write(old.join("Data/playlists.json"), b"saved").unwrap();
        let archive = |name: &str| {
            let file = tempfile::tempfile().unwrap();
            let mut zip = zip::ZipWriter::new(file);
            for path in ["portable.txt", "bin/RAVE MP.exe", name] {
                zip.start_file(path, zip::write::SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(b"fixture").unwrap();
            }
            zip.finish().unwrap()
        };
        for bad in ["../escaped", "Data/playlists.json"] {
            assert!(expand(archive(bad), &old, "v2").is_err());
        }
        let new = expand(archive("README.md"), &old, "v2").unwrap();
        assert!(expand(archive("README.md"), &old, "v2").is_err());
        for root in [new, old] {
            assert_eq!(
                fs::read(root.join("Data/playlists.json")).unwrap(),
                b"saved"
            );
        }
    }
}
