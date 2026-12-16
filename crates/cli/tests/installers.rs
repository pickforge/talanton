//! End-to-end tests for the standalone native installers (`scripts/install.sh`
//! on Linux/macOS and `scripts/install.ps1` on Windows).

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use sha2::{Digest, Sha256};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(unix)]
mod unix {
    use std::{
        os::unix::fs::PermissionsExt,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::*;

    fn host_target() -> &'static str {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
            ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
            ("macos", "aarch64") => "aarch64-apple-darwin",
            ("macos", "x86_64") => "x86_64-apple-darwin",
            (os, arch) => panic!("unsupported test host {os}/{arch}"),
        }
    }

    fn write_script(path: &Path, body: &str) {
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn build_fixture(root: &Path, version: &str, expires: u64) -> (String, Option<String>) {
        let target = host_target();
        let archive_name = format!("pickforge-talanton-{target}.tar.xz");
        let stage = root.join("stage");
        let pkg = stage.join(format!("pickforge-talanton-{target}"));
        fs::create_dir_all(&pkg).unwrap();
        let help = if version == "0.7.0" {
            ""
        } else {
            "  uninstall  Remove"
        };
        write_script(
            &pkg.join("talanton"),
            &format!(
                r#"if [ "$1" = --help ]; then echo '{help}'; else echo 'talanton {version}'; fi"#
            ),
        );
        write_script(
            &pkg.join("pickcheck"),
            &format!("echo 'pickcheck {version}'"),
        );

        let tag_dir = root.join("releases").join("download").join(format!("v{version}"));
        let latest_dir = root.join("releases").join("latest").join("download");
        fs::create_dir_all(&tag_dir).unwrap();
        fs::create_dir_all(&latest_dir).unwrap();

        let archive_path = tag_dir.join(&archive_name);
        let status = Command::new("tar")
            .current_dir(&stage)
            .args([
                "-cJf",
                archive_path.to_str().unwrap(),
                &format!("pickforge-talanton-{target}"),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "tar -cJf failed");

        let archive_bytes = fs::read(&archive_path).unwrap();
        let manifest = format!(
            "{{\n  \"version\": \"{version}\",\n  \"expires\": {expires},\n  \"assets\": {{\n    \"{archive_name}\": {{\n      \"size\": {},\n      \"sha256\": \"{}\"\n    }}\n  }}\n}}\n",
            archive_bytes.len(),
            sha256_hex(&archive_bytes)
        );
        let tag_manifest = tag_dir.join("update.json");
        let latest_manifest = latest_dir.join("update.json");
        fs::write(&tag_manifest, &manifest).unwrap();
        fs::write(&latest_manifest, &manifest).unwrap();

        let pub_key = maybe_sign(&root.join("keys"), &tag_manifest);
        if pub_key.is_none() {
            fs::write(tag_dir.join("update.json.minisig"), "unsigned-test\n").unwrap();
        }
        (
            format!("file://{}", root.join("releases").display()),
            pub_key,
        )
    }

    fn maybe_sign(key_dir: &Path, manifest: &Path) -> Option<String> {
        fs::create_dir_all(key_dir).unwrap();
        let pub_path = key_dir.join("pub");
        let sec_path = key_dir.join("sec");
        let generated = Command::new("minisign")
            .args(["-G", "-W", "-p"])
            .arg(&pub_path)
            .arg("-s")
            .arg(&sec_path)
            .output()
            .ok()?;
        if !generated.status.success() {
            return None;
        }
        let sign = Command::new("minisign")
            .args(["-S", "-s"])
            .arg(&sec_path)
            .arg("-m")
            .arg(manifest)
            .args(["-t", "talanton test"])
            .output()
            .ok()?;
        assert!(sign.status.success(), "minisign -S failed");
        let pub_text = fs::read_to_string(&pub_path).unwrap();
        pub_text.lines().nth(1).map(str::to_owned)
    }

    #[test]
    fn install_sh_installs_verifies_rotates_prev_and_rejects_expired() {
        let dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let (base_url, pub_key) = build_fixture(dir.path(), "9.9.9", now + 3600);
        let bin_dir = dir.path().join("bin");
        let script = repo_root().join("scripts/install.sh");

        let run_installer = |extra: &[&str]| {
            let mut cmd = Command::new("/bin/sh");
            cmd.arg(&script)
                .args(["--bin-dir", bin_dir.to_str().unwrap()])
                .args(["--release-base-url", &base_url]);
            if let Some(key) = &pub_key {
                cmd.args(["--public-key", key, "--require-signature"]);
            }
            cmd.args(extra);
            cmd.output().unwrap()
        };

        let first = run_installer(&[]);
        assert!(
            first.status.success(),
            "install.sh failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&first.stdout),
            String::from_utf8_lossy(&first.stderr)
        );
        let talanton_out = Command::new(bin_dir.join("talanton"))
            .arg("--version")
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&talanton_out.stdout).trim(), "talanton 9.9.9");
        let pickcheck_out = Command::new(bin_dir.join("pickcheck"))
            .arg("--version")
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&pickcheck_out.stdout).trim(),
            "pickcheck 9.9.9"
        );

        // Re-installing rotates the previous binary into `.prev`.
        let second = run_installer(&["--version", "9.9.9"]);
        assert!(second.status.success());
        assert!(bin_dir.join("talanton.prev").is_file());
        assert!(bin_dir.join("pickcheck.prev").is_file());

        fs::remove_file(bin_dir.join("talanton.prev")).unwrap();
        assert!(run_installer(&[]).status.success());

        // A custom alias must block the default reinstall before either swap.
        fs::write(bin_dir.join("pickcheck"), "custom").unwrap();
        assert!(!run_installer(&[]).status.success());
        assert_eq!(
            fs::read_to_string(bin_dir.join("pickcheck")).unwrap(),
            "custom"
        );
        assert!(run_installer(&["--migrate"]).status.success());
        let saved = fs::read_dir(&bin_dir)
            .unwrap()
            .flatten()
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("talanton-originals.")
            })
            .unwrap()
            .path();
        assert_eq!(
            fs::read_to_string(saved.join("pickcheck")).unwrap(),
            "custom"
        );
        assert!(saved.join("talanton.prev").is_file());

        // Expired manifest is rejected for `latest` installs.
        let expired_dir = tempfile::tempdir().unwrap();
        let (expired_url, expired_key) = build_fixture(expired_dir.path(), "0.7.0", 100);
        let mut expired_cmd = Command::new("/bin/sh");
        expired_cmd
            .arg(&script)
            .args(["--bin-dir", expired_dir.path().join("bin").to_str().unwrap()])
            .args(["--release-base-url", &expired_url]);
        if let Some(key) = &expired_key {
            expired_cmd.args(["--public-key", key, "--require-signature"]);
        }
        let expired = expired_cmd.output().unwrap();
        assert!(!expired.status.success());
        assert!(
            String::from_utf8_lossy(&expired.stderr).contains("expired"),
            "stderr: {}",
            String::from_utf8_lossy(&expired.stderr)
        );

        // Older updaters must not inherit a receipt they cannot refresh.
        let mut pinned_cmd = Command::new("/bin/sh");
        pinned_cmd
            .arg(&script)
            .args(["--version", "0.7.0"])
            .args(["--bin-dir", expired_dir.path().join("pinned-bin").to_str().unwrap()])
            .args(["--release-base-url", &expired_url]);
        if let Some(key) = &expired_key {
            pinned_cmd.args(["--public-key", key, "--require-signature"]);
        }
        let pinned = pinned_cmd.output().unwrap();
        assert!(
            !expired_dir
                .path()
                .join("pinned-bin/.talanton.install")
                .exists()
        );
        assert!(
            !expired_dir
                .path()
                .join("pinned-bin/.pickcheck.install")
                .exists()
        );
        assert!(
            pinned.status.success(),
            "pinned historical install failed:\nstderr: {}",
            String::from_utf8_lossy(&pinned.stderr)
        );
    }

    #[test]
    fn install_sh_renders_adaptive_signature_across_40_80_and_120_cols() {
        let dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let (base_url, pub_key) = build_fixture(dir.path(), "9.9.9", now + 3600);
        let script = repo_root().join("scripts/install.sh");
        let helper = r#"
import os, pty, select, subprocess, sys
cols = sys.argv[1]
script_path = sys.argv[2]
args = sys.argv[3:]
m, s = pty.openpty()
env = dict(os.environ)
env["COLUMNS"] = cols
env["NO_COLOR"] = "1"
env.pop("CI", None)
with open(script_path, "rb") as fin:
    p = subprocess.Popen(
        ["/bin/sh", "-s", "--"] + args,
        stdin=fin,
        stdout=s,
        stderr=s,
        env=env,
        close_fds=True,
    )
os.close(s)
buf = bytearray()
while True:
    r, _, _ = select.select([m], [], [], 0.2)
    if r:
        try:
            chunk = os.read(m, 4096)
            if not chunk:
                break
            buf.extend(chunk)
        except OSError:
            break
    elif p.poll() is not None:
        break
os.close(m)
sys.stdout.buffer.write(buf)
sys.exit(p.wait())
"#;
        for cols in [40usize, 80, 120] {
            let bin_dir = dir.path().join(format!("bin-{cols}"));
            let mut cmd = Command::new("python3");
            cmd.args(["-c", helper, &cols.to_string()])
                .arg(&script)
                .args(["--bin-dir", bin_dir.to_str().unwrap()])
                .args(["--release-base-url", &base_url]);
            if let Some(key) = &pub_key {
                cmd.args(["--public-key", key, "--require-signature"]);
            }
            let out = cmd.output().unwrap();
            assert!(
                out.status.success(),
                "piped PTY install at {cols} cols failed: {}",
                String::from_utf8_lossy(&out.stdout)
            );
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(text.contains("Pickforge"), "missing signature at {cols} cols:\n{text}");
            assert!(text.contains("[1/4] Checking release"), "missing stage at {cols} cols:\n{text}");
            assert!(text.contains("Next: talanton setup"), "missing next command at {cols} cols:\n{text}");
            assert!(!text.contains('\x1b'), "NO_COLOR must suppress ANSI:\n{text}");
            // Wide ASCII banner only appears at >= 80 cols; 40 cols stays narrow/one-line.
            if cols >= 80 {
                assert!(text.contains("/_  __/"), "expected wide ASCII at {cols} cols:\n{text}");
            } else {
                assert!(!text.contains("/_  __/"), "wide ASCII must not render at {cols} cols:\n{text}");
            }
        }
    }

    #[test]
    fn talanton_first_interactive_launch_prints_signature_once_and_skips_alias_and_json() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let talanton_bin = env!("CARGO_BIN_EXE_talanton");
        let pickcheck_bin = env!("CARGO_BIN_EXE_pickcheck");
        let pty_run = r#"
import os, pty, select, subprocess, sys
m, s = pty.openpty()
env = dict(os.environ)
env["COLUMNS"] = "80"
env["NO_COLOR"] = "1"
env.pop("CI", None)
p = subprocess.Popen(sys.argv[1:], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=s, env=env, close_fds=True)
os.close(s)
err = bytearray()
while True:
    r, _, _ = select.select([m], [], [], 0.2)
    if r:
        try:
            chunk = os.read(m, 4096)
            if not chunk:
                break
            err.extend(chunk)
        except OSError:
            break
    elif p.poll() is not None:
        break
os.close(m)
out = p.stdout.read()
sys.stdout.buffer.write(out)
sys.stderr.buffer.write(err)
sys.exit(p.wait())
"#;
        let run = |bin: &str, args: &[&str]| {
            Command::new("python3")
                .args(["-c", pty_run, bin])
                .args(args)
                .env("TALANTON_HOME", &state)
                .output()
                .unwrap()
        };

        // Alias and JSON structured runs never claim or print first launch.
        let alias = run(pickcheck_bin, &["--version"]);
        assert!(alias.status.success());
        assert!(!String::from_utf8_lossy(&alias.stderr).contains("Pickforge"));
        let json = run(talanton_bin, &["check", "--format", "json", dir.path().to_str().unwrap()]);
        assert!(json.status.success());
        assert!(!String::from_utf8_lossy(&json.stderr).contains("Pickforge"));
        assert!(!state.join("first-launch-seen").exists());

        // First interactive talanton run prints the signature once on stderr and records state.
        let first = run(talanton_bin, &["doctor"]);
        assert!(first.status.success());
        let first_err = String::from_utf8_lossy(&first.stderr);
        assert!(first_err.contains("Pickforge"), "expected signature on first launch:\n{first_err}");
        assert!(state.join("first-launch-seen").exists());

        // Repeat interactive run stays compact.
        let second = run(talanton_bin, &["doctor"]);
        assert!(second.status.success());
        assert!(!String::from_utf8_lossy(&second.stderr).contains("Pickforge"));
    }
}

#[cfg(windows)]
mod windows {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn install_ps1_installs_verifies_and_rotates_prev() {
        let dir = tempfile::tempdir().unwrap();
        let version = env!("CARGO_PKG_VERSION");
        let target = "x86_64-pc-windows-msvc";
        let archive_name = format!("pickforge-talanton-{target}.zip");
        let stage = dir.path().join("stage");
        fs::create_dir_all(&stage).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_talanton"), stage.join("talanton.exe")).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_pickcheck"), stage.join("pickcheck.exe")).unwrap();

        let tag_dir = dir
            .path()
            .join("releases")
            .join("download")
            .join(format!("v{version}"));
        let latest_dir = dir.path().join("releases").join("latest").join("download");
        fs::create_dir_all(&tag_dir).unwrap();
        fs::create_dir_all(&latest_dir).unwrap();

        let archive_path = tag_dir.join(&archive_name);
        let zip_status = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::CreateFromDirectory('{}', '{}')",
                    stage.display(),
                    archive_path.display()
                ),
            ])
            .status()
            .unwrap();
        assert!(zip_status.success(), "ZipFile::CreateFromDirectory failed");

        let archive_bytes = fs::read(&archive_path).unwrap();
        let expires = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 3600;
        let manifest = format!(
            "{{\n  \"version\": \"{version}\",\n  \"expires\": {expires},\n  \"assets\": {{\n    \"{archive_name}\": {{\n      \"size\": {},\n      \"sha256\": \"{}\"\n    }}\n  }}\n}}\n",
            archive_bytes.len(),
            sha256_hex(&archive_bytes)
        );
        fs::write(tag_dir.join("update.json"), &manifest).unwrap();
        fs::write(latest_dir.join("update.json"), &manifest).unwrap();
        fs::write(tag_dir.join("update.json.minisig"), "unsigned-test\n").unwrap();

        let base_url = format!(
            "file:///{}",
            dir.path()
                .join("releases")
                .display()
                .to_string()
                .replace('\\', "/")
        );
        let bin_dir = dir.path().join("bin");
        let script = repo_root().join("scripts/install.ps1");

        let run_ps = || {
            Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    script.to_str().unwrap(),
                    "-BinDir",
                    bin_dir.to_str().unwrap(),
                    "-ReleaseBaseUrl",
                    &base_url,
                    "-NoPathUpdate",
                ])
                .output()
                .unwrap()
        };

        let first = run_ps();
        assert!(
            first.status.success(),
            "install.ps1 failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&first.stdout),
            String::from_utf8_lossy(&first.stderr)
        );
        let talanton_out = Command::new(bin_dir.join("talanton.exe"))
            .arg("--version")
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&talanton_out.stdout).trim(),
            format!("talanton {version}")
        );
        let pickcheck_out = Command::new(bin_dir.join("pickcheck.exe"))
            .arg("--version")
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&pickcheck_out.stdout).trim(),
            format!("pickcheck {version}")
        );

        let second = run_ps();
        assert!(second.status.success());
        assert!(bin_dir.join("talanton.exe.prev").is_file());
        assert!(bin_dir.join("pickcheck.exe.prev").is_file());
    }
}

#[test]
fn standalone_uninstall_only_removes_recorded_binaries_and_backups() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let bin = root.join(format!("talanton{}", std::env::consts::EXE_SUFFIX));
    let alias = root.join(format!("pickcheck{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_talanton"), &bin).unwrap();
    let record = |path: &Path, previous: &[u8]| {
        let name = path.file_name().unwrap().to_str().unwrap();
        fs::write(
            root.join(format!(".{name}.install")),
            format!(
                "talanton-v1 {} {}\n",
                sha256_hex(&fs::read(path).unwrap()),
                sha256_hex(previous)
            ),
        )
        .unwrap();
        let prev = root.join(format!("{name}.prev"));
        fs::write(&prev, previous).unwrap();
        prev
    };
    let prev = record(&bin, b"older");
    fs::write(&alias, "alias").unwrap();
    let alias_prev = record(&alias, b"old alias");
    fs::write(&alias, "replacement").unwrap();
    fs::write(&prev, "my backup").unwrap();
    let run = |flag: &str| {
        Command::new(&bin)
            .env("TALANTON_HOME", root.join("state"))
            .args(["uninstall", flag])
            .output()
            .unwrap()
    };
    // A manual replacement of the running executable must protect the entire pair.
    let receipt = root.join(format!(".talanton{}.install", std::env::consts::EXE_SUFFIX));
    let original = fs::read(&receipt).unwrap();
    fs::write(&receipt, "talanton-v1 truncated").unwrap();
    let invalid = run("--yes");
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("invalid installation record"));
    assert!(bin.exists() && alias_prev.exists());
    fs::write(
        &receipt,
        format!("talanton-v1 {} -\n", sha256_hex(b"other")),
    )
    .unwrap();
    let protected = run("--yes");
    assert!(protected.status.success(), "{protected:?}");
    assert!(bin.exists() && alias_prev.exists() && receipt.exists());
    fs::write(&receipt, original).unwrap();

    let preview = run("--dry-run");
    assert!(preview.status.success(), "{preview:?}");
    assert!(alias_prev.exists());
    let isolated = Command::new(&bin)
        .args(["uninstall", "--yes", "--home"])
        .arg(root)
        .output()
        .unwrap();
    assert!(isolated.status.success());
    assert!(bin.exists() && alias_prev.exists());
    let removed = run("--yes");
    assert!(removed.status.success(), "{removed:?}");
    assert!(!bin.exists());
    assert!(!alias_prev.exists());
    assert_eq!(fs::read_to_string(&alias).unwrap(), "replacement");
    assert_eq!(fs::read_to_string(&prev).unwrap(), "my backup");
}
