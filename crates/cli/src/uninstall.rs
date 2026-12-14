use anyhow::{Context, Result, ensure};
use clap::Args;
use std::{
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

use crate::{
    native::{self, Receipt, digest},
    setup, update,
};

#[derive(Args)]
pub struct Options {
    /// Show what would be removed without changing anything.
    #[arg(long, conflicts_with = "yes")]
    dry_run: bool,
    /// Confirm removal without prompting. Required in scripts.
    #[arg(short, long)]
    yes: bool,
    /// Remove only the integrations in this setup --home directory.
    /// The installed commands stay in place.
    #[arg(long, value_name = "DIR")]
    home: Option<PathBuf>,
}

#[derive(Default)]
pub(crate) struct Plan {
    edits: Vec<setup::Change>,
    files: Vec<(PathBuf, String)>,
}

impl Plan {
    fn is_empty(&self) -> bool {
        self.files.is_empty() && self.edits.is_empty()
    }

    pub(crate) fn edit(&mut self, change: setup::Change) {
        println!(
            "remove unchanged Talanton hooks from {}",
            change.path.display()
        );
        self.edits.push(change);
    }

    pub(crate) fn keep(&self, path: &Path) {
        println!("keep modified or unrecognized file {}", path.display());
    }

    pub(crate) fn remove(&mut self, path: &Path, bytes: &[u8]) {
        self.schedule(path, native::hash(bytes));
    }

    fn schedule(&mut self, path: &Path, hash: String) {
        println!("remove {}", path.display());
        self.files.push((path.to_owned(), hash));
    }

    fn installation(&mut self, binary: &Path, running: bool) -> Result<bool> {
        let Some(owned) = Receipt::load(binary)? else {
            if binary.try_exists()? {
                self.keep(binary);
            }
            return Ok(false);
        };
        let found = digest(binary).is_ok_and(|v| v.as_ref() == Some(&owned.current));
        if !found {
            self.keep(binary);
            if running {
                return Ok(false);
            }
        }
        let prev = native::backup(binary);
        match digest(&prev) {
            Ok(Some(hash)) if hash == owned.previous => self.schedule(&prev, hash),
            Ok(None) => {}
            _ => self.keep(&prev),
        }
        if found {
            self.schedule(binary, owned.current);
        }
        self.remove(&owned.path, owned.text.as_bytes());
        Ok(found)
    }

    fn commands(&mut self, binary: &Path) -> Result<bool> {
        let names = native::executables(binary);
        let mut primary = Plan::default();
        if !names.iter().any(|path| path == binary) || !primary.installation(binary, true)? {
            return Ok(false);
        }
        for other in names.iter().filter(|p| *p != binary) {
            if let Err(error) = self.installation(other, false) {
                println!("keep {}. {error}", other.display());
            }
        }
        println!(
            "keep update lock {}",
            binary.with_file_name(update::UPDATE_LOCK).display()
        );
        self.files.extend(primary.files);
        Ok(true)
    }

    fn apply(self, binary: &Path) -> Result<()> {
        for change in self.edits {
            change
                .apply()
                .with_context(|| format!("cannot edit {}", change.path.display()))?;
        }
        for (path, expected) in self.files {
            ensure!(
                digest(&path)?.as_ref() == Some(&expected),
                "file changed during uninstall: {}",
                path.display()
            );
            if path == binary {
                remove_running(&path)?;
            } else {
                fs::remove_file(&path)
                    .with_context(|| format!("cannot remove {}", path.display()))?;
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
fn remove_running(path: &Path) -> Result<()> {
    Ok(fs::remove_file(path)?)
}

#[cfg(windows)]
fn powershell() -> Result<PathBuf> {
    let shell = PathBuf::from(update::system_tool("WindowsPowerShell/v1.0/powershell"));
    ensure!(
        shell.is_absolute() && shell.is_file(),
        "cannot locate Windows PowerShell"
    );
    Ok(shell)
}

// Windows allows renaming a running executable. Retire it to a unique
// directory before starting the helper so a reinstall cannot be deleted.
#[cfg(windows)]
fn remove_running(path: &Path) -> Result<()> {
    use std::process::{Command, Stdio};
    let shell = powershell()?;
    let dir = tempfile::tempdir_in(path.parent().context("missing bin directory")?)?;
    let retired = dir.path().join("retired.exe");
    fs::rename(path, &retired)?;
    let result = Command::new(shell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"Wait-Process -Id $env:TALANTON_PID -Timeout 30 -ErrorAction SilentlyContinue
for ($i = 0; $i -lt 20; $i++) {
    try {
        [IO.File]::Delete($env:TALANTON_RETIRED)
        [IO.Directory]::Delete([IO.Path]::GetDirectoryName($env:TALANTON_RETIRED))
        break
    } catch { Start-Sleep -Milliseconds 100 }
}"#,
        ])
        .env("TALANTON_RETIRED", &retired)
        .env("TALANTON_PID", std::process::id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(error) = result {
        fs::rename(&retired, path)?;
        return Err(error.into());
    }
    let _ = dir.keep();
    Ok(())
}

fn confirm() -> Result<bool> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "nothing removed. Use --yes to confirm or --dry-run to preview"
    );
    eprint!("Remove these files and hooks? [y/N] ");
    io::stderr().flush()?;
    let mut reply = String::new();
    io::stdin().read_line(&mut reply)?;
    Ok(matches!(
        reply.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

pub fn run(options: Options) -> Result<u8> {
    let binary = update::current_binary()?;
    native::standalone(&binary)?;
    let use_env = options.home.is_none();
    let home = options
        .home
        .or_else(dirs::home_dir)
        .context("cannot locate home. Pass --home DIR")?;
    ensure!(home.is_absolute(), "use an absolute home directory");
    let mut plan = Plan::default();
    setup::removals(&home, use_env, &mut plan)?;
    let owned = if use_env {
        plan.commands(&binary)?
    } else {
        println!("keep executable {}", binary.display());
        false
    };
    println!("Keep project files, session data and PATH settings.");
    if options.dry_run || plan.is_empty() || !(options.yes || confirm()?) {
        println!("Nothing removed.");
        return Ok(0);
    }
    let _lock = if owned {
        #[cfg(windows)]
        powershell()?;
        Some(update::installation_lock(&binary)?)
    } else {
        None
    };
    plan.apply(&binary)?;
    Ok(0)
}
