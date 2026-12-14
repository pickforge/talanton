//! Standalone installers write one receipt per executable. The receipt
//! contains only hashes. Paths always come from the running executable.
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[cfg(windows)]
const INSTALL_HINT: &str = "irm https://pickforge.dev/talanton/install.ps1 | iex";
#[cfg(not(windows))]
const INSTALL_HINT: &str = "curl -fsSL https://pickforge.dev/talanton/install.sh | sh";

pub(crate) fn standalone(path: &Path) -> Result<()> {
    ensure!(
        !path
            .components()
            .any(|part| part.as_os_str().eq_ignore_ascii_case("node_modules")),
        "legacy npm installation at {}. Install standalone Talanton with {INSTALL_HINT}. Verify its path, then remove only the old package with its package manager",
        path.display()
    );
    Ok(())
}

pub(crate) fn hash(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn digest(path: &Path) -> Result<Option<String>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => ensure!(
            meta.is_file(),
            "expected a regular file at {}",
            path.display()
        ),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let mut hasher = Sha256::new();
    let mut file = fs::File::open(path)?;
    let mut buffer = [0; 16384];
    loop {
        let len = file.read(&mut buffer)?;
        if len == 0 {
            break;
        }
        hasher.update(&buffer[..len]);
    }
    Ok(Some(hex(&hasher.finalize())))
}

pub(crate) struct Receipt {
    pub(crate) path: PathBuf,
    pub(crate) text: String,
    pub(crate) current: String,
    pub(crate) previous: String,
}

pub(crate) fn backup(binary: &Path) -> PathBuf {
    let mut path = binary.as_os_str().to_owned();
    path.push(".prev");
    PathBuf::from(path)
}

impl Receipt {
    pub(crate) fn load(binary: &Path) -> Result<Option<Self>> {
        let name = binary
            .file_name()
            .context("missing executable name")?
            .to_string_lossy();
        let path = binary.with_file_name(format!(".{name}.install"));
        if digest(&path)?.is_none() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path)?;
        let Some((current, previous)) = text
            .trim_end()
            .strip_prefix("talanton-v1 ")
            .and_then(|s| s.split_once(' '))
        else {
            anyhow::bail!("invalid installation record {}", path.display());
        };
        let valid = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
        ensure!(
            valid(current) && (previous == "-" || valid(previous)),
            "invalid installation record {}",
            path.display()
        );
        Ok(Some(Self {
            path,
            current: current.into(),
            previous: previous.into(),
            text,
        }))
    }

    pub(crate) fn check(binary: &Path) -> Result<Option<Self>> {
        let Some(saved) = Self::load(binary)? else {
            return Ok(None);
        };
        ensure!(
            digest(binary)?.as_ref() == Some(&saved.current),
            "modified binary {}. Review {} or reinstall with the migration option",
            binary.display(),
            saved.path.display()
        );
        let prev = backup(binary);
        if let Some(hash) = digest(&prev)? {
            ensure!(
                saved.previous == hash,
                "preserving unrecognized backup {}. Reinstall with the migration option",
                prev.display()
            );
        }
        Ok(Some(saved))
    }

    pub(crate) fn refresh(&self, new: &str) -> Result<()> {
        let mut temp = NamedTempFile::new_in(self.path.parent().context("missing bin directory")?)?;
        writeln!(temp, "talanton-v1 {new} {}", self.current)?;
        temp.as_file().sync_all()?;
        ensure!(
            fs::read_to_string(&self.path)? == self.text,
            "installation record changed"
        );
        temp.persist(&self.path)?;
        Ok(())
    }
}

pub(crate) fn executables(binary: &Path) -> [PathBuf; 2] {
    ["talanton", "pickcheck"]
        .map(|name| binary.with_file_name(format!("{name}{}", env::consts::EXE_SUFFIX)))
}
