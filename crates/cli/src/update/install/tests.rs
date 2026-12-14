use std::time::Duration;

use super::super::tests::{Server, context, version};
use super::*;

const ARCHIVE: &[u8] =
    include_bytes!("../../../tests/fixtures/update/pickcheck-test-target.tar.xz");

fn archive_url() -> String {
    format!("{DOWNLOAD_URL}/v9.9.9/pickcheck-test-target.tar.xz")
}

/// Packs `entry` of `dir` with the system tar, in the archive format of this
/// platform's releases.
fn pack(dir: &Path, archive: &str, entry: &str) -> PathBuf {
    let flag = if archive.ends_with(".zip") {
        "-acf"
    } else {
        "-cJf"
    };
    let status = Command::new(net::system_tool("tar"))
        .current_dir(dir)
        .args([flag, archive, entry])
        .status()
        .unwrap();
    assert!(status.success());
    dir.join(archive)
}

#[test]
fn download_must_match_the_signed_size_and_sha256() {
    let asset = |size, sha256: &str| Asset {
        size,
        sha256: sha256.into(),
    };
    let real = "b1419427875c5b0ae05034e876ec5160681bee1bc9c4b74a0a32b21197c569e0";
    assert!(check_asset(ARCHIVE, &asset(224, real)).is_ok());
    assert!(check_asset(ARCHIVE, &asset(224, &real.to_uppercase())).is_ok());
    let error = check_asset(ARCHIVE, &asset(224, &real.replace('b', "c"))).unwrap_err();
    assert_eq!(error.to_string(), "the download does not match its sha256");
    let error = check_asset(ARCHIVE, &asset(225, real)).unwrap_err();
    assert_eq!(error.to_string(), "the download has the wrong size");
}

#[test]
fn unpack_finds_the_binary_of_this_platform() {
    let dir = tempfile::tempdir().unwrap();
    let (archive, entry, binary) = if cfg!(windows) {
        ("pickcheck-t.zip", "pickcheck.exe", "pickcheck.exe")
    } else {
        ("pickcheck-t.tar.xz", "pickcheck-t", "pickcheck-t/pickcheck")
    };
    let source = dir.path().join(binary);
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, "new").unwrap();
    let archive = pack(dir.path(), archive, entry);
    let staging = Staging::new(dir.path()).unwrap();
    let tar = net::system_tool("tar");
    let unpacked = unpack(&tar, &archive, staging.path(), "t", "talanton").unwrap();
    assert_eq!(fs::read_to_string(&unpacked).unwrap(), "new");
    assert!(unpacked.starts_with(staging.path()));
    let error = unpack(&tar, &archive, staging.path(), "t", "talanton").unwrap_err();
    assert_eq!(error.to_string(), "cannot unpack the release");
}

#[test]
fn unpack_preserves_invoked_alias_in_dual_binary_archive() {
    let dir = tempfile::tempdir().unwrap();
    let (archive_name, entry, talanton_rel, pickcheck_rel) = if cfg!(windows) {
        (
            "pickforge-talanton-t.zip",
            "pickforge-talanton-t",
            "pickforge-talanton-t/talanton.exe",
            "pickforge-talanton-t/pickcheck.exe",
        )
    } else {
        (
            "pickforge-talanton-t.tar.xz",
            "pickforge-talanton-t",
            "pickforge-talanton-t/talanton",
            "pickforge-talanton-t/pickcheck",
        )
    };
    let talanton_src = dir.path().join(talanton_rel);
    let pickcheck_src = dir.path().join(pickcheck_rel);
    fs::create_dir_all(talanton_src.parent().unwrap()).unwrap();
    fs::write(&talanton_src, "talanton-bin").unwrap();
    fs::write(&pickcheck_src, "pickcheck-bin").unwrap();
    let archive = pack(dir.path(), archive_name, entry);
    let tar = net::system_tool("tar");

    let staging_t = Staging::new(dir.path()).unwrap();
    let got_t = unpack(&tar, &archive, staging_t.path(), "t", "talanton").unwrap();
    assert_eq!(fs::read_to_string(&got_t).unwrap(), "talanton-bin");

    let staging_p = Staging::new(dir.path()).unwrap();
    let got_p = unpack(&tar, &archive, staging_p.path(), "t", "pickcheck").unwrap();
    assert_eq!(fs::read_to_string(&got_p).unwrap(), "pickcheck-bin");
}

#[test]
fn windows_zip_prefers_the_invoked_command_at_the_archive_root() {
    let dir = Path::new("unpacked");
    for (program, other) in [("talanton", "pickcheck"), ("pickcheck", "talanton")] {
        let paths = unpack_candidates(dir, "win", true, program);
        assert_eq!(paths[0], dir.join(format!("{program}.exe")));
        assert_eq!(paths[3], dir.join(format!("{other}.exe")));
    }
}

#[test]
fn unpack_refuses_an_archive_without_the_binary() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("README.md"), "text").unwrap();
    let name = if cfg!(windows) {
        "pickcheck-t.zip"
    } else {
        "pickcheck-t.tar.xz"
    };
    let archive = pack(dir.path(), name, "README.md");
    let staging = Staging::new(dir.path()).unwrap();
    let tar = net::system_tool("tar");
    let error = unpack(&tar, &archive, staging.path(), "t", "talanton").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the release archive has no talanton binary"
    );
}

#[test]
fn unpack_reports_a_tar_failure() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("pickcheck-t.tar.xz");
    fs::write(&archive, "not an archive").unwrap();
    let staging = Staging::new(dir.path()).unwrap();
    let tar = net::system_tool("tar");
    let error = unpack(&tar, &archive, staging.path(), "t", "talanton").unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("cannot unpack the release with tar (it needs xz): "),
        "{error}"
    );
    fs::remove_dir(staging.path().join("unpacked")).unwrap();
    let missing = OsStr::new("pickcheck-no-such-tar");
    let error = unpack(missing, &archive, staging.path(), "t", "talanton").unwrap_err();
    assert_eq!(error.to_string(), "cannot run tar to unpack the release");
}

#[test]
fn replace_keeps_the_previous_binary() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("pickcheck");
    fs::write(&binary, "one").unwrap();
    for (new, old) in [("two", "one"), ("three", "two")] {
        let staging = Staging::new(dir.path()).unwrap();
        let fresh = staging.path().join("pickcheck");
        fs::write(&fresh, new).unwrap();
        let previous = replace(&binary, &fresh, staging.path()).unwrap();
        assert_eq!(previous, dir.path().join("pickcheck.prev"));
        assert_eq!(fs::read_to_string(&binary).unwrap(), new);
        assert_eq!(fs::read_to_string(&previous).unwrap(), old);
    }
    let staging = Staging::new(dir.path()).unwrap();
    let error = replace(&binary, &staging.path().join("missing"), staging.path()).unwrap_err();
    assert!(error.to_string().starts_with("cannot replace "));
    assert!(binary.exists());
}

#[test]
fn swap_with_rollback_preserves_earlier_prev_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("talanton");
    let previous = dir.path().join("talanton.prev");
    let backup = earlier_backup_path(&previous);
    fs::write(&binary, "v2").unwrap();
    fs::write(&previous, "v1").unwrap();

    // Failing to move the missing new binary restores both `binary` and `previous`,
    // leaving no leftover `.bak` file behind.
    let staging = Staging::new(dir.path()).unwrap();
    let missing = staging.path().join("missing");
    assert!(swap_with_rollback(&binary, &missing, &previous, 1, Duration::from_millis(1)).is_err());
    assert_eq!(fs::read_to_string(&binary).unwrap(), "v2");
    assert_eq!(fs::read_to_string(&previous).unwrap(), "v1");
    assert!(!backup.exists());

    // A successful swap replaces `binary`, rotates `previous`, and removes `.bak`.
    let fresh = staging.path().join("fresh");
    fs::write(&fresh, "v3").unwrap();
    swap_with_rollback(&binary, &fresh, &previous, 1, Duration::from_millis(1)).unwrap();
    assert_eq!(fs::read_to_string(&binary).unwrap(), "v3");
    assert_eq!(fs::read_to_string(&previous).unwrap(), "v2");
    assert!(!backup.exists());
}

#[test]
fn staging_is_removed_and_names_a_folder_it_cannot_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = Staging::new(dir.path()).unwrap().path().to_owned();
    assert!(!path.exists());
    let plain = dir.path().join("plain");
    fs::write(&plain, "").unwrap();
    let error = Staging::new(&plain).err().unwrap().to_string();
    assert_eq!(error, format!("cannot write {}", plain.display()));
}

#[test]
fn outcome_is_one_line() {
    assert_eq!(
        Outcome::Current(version("0.5.2")).line("talanton"),
        "talanton 0.5.2 is up to date"
    );
    let updated = |previous: &str| Outcome::Updated {
        from: version("0.5.0"),
        version: version("9.9.9"),
        previous: PathBuf::from(previous),
    };
    assert_eq!(
        updated("bin/pickcheck.prev").line("talanton"),
        "updated talanton 0.5.0 to 9.9.9; the previous binary is bin/pickcheck.prev"
    );
    assert_eq!(
        updated("bin/pickcheck.prev").line("pickcheck"),
        "updated pickcheck 0.5.0 to 9.9.9; the previous binary is bin/pickcheck.prev"
    );
}

#[test]
fn npm_migration_is_explicit_and_offline() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir
        .path()
        .join("lib/node_modules/@pickforge/pickcheck/vendor/pickcheck");
    let server = Server::new();
    let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
    let error = install(&context(&fetch, "0.5.0"), &binary, &dir.path().join("lock")).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("pickforge.dev/talanton/install.")
    );
    assert_eq!(server.requests(), 0);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn running_binary_is_a_real_file_with_a_plain_path() {
    assert!(current_binary().unwrap().is_file());
    let plain = |path: &str| without_verbatim_prefix(PathBuf::from(path));
    assert_eq!(
        plain(r"\\?\C:\bin\pickcheck.exe"),
        Path::new(r"C:\bin\pickcheck.exe")
    );
    // A network path has no plain form with a drive letter.
    let network = r"\\?\UNC\server\share\pickcheck.exe";
    assert_eq!(plain(network), Path::new(network));
    assert_eq!(plain("/usr/bin/pickcheck"), Path::new("/usr/bin/pickcheck"));
}

#[test]
fn source_build_never_replaces_itself() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("pickcheck");
    fs::write(&binary, "old").unwrap();
    let server = Server::new();
    let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
    let mut context = context(&fetch, "0.5.0");
    context.release = false;
    let error = install(&context, &binary, &dir.path().join("lock")).unwrap_err();
    assert_eq!(error.to_string(), from_source_message("talanton"));
    assert_eq!(server.requests(), 0);
}

#[test]
fn current_version_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("pickcheck");
    fs::write(&binary, "old").unwrap();
    let server = Server::new();
    let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
    let lock = tempfile::tempdir().unwrap();
    let lock = lock.path().join("lock");
    let outcome = install(&context(&fetch, "9.9.9"), &binary, &lock).unwrap();
    assert_eq!(outcome, Outcome::Current(version("9.9.9")));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    // A second update at the same time stops before any request.
    let held = super::super::lock(&lock).unwrap().unwrap();
    let error = install(&context(&fetch, "0.5.0"), &binary, &lock).unwrap_err();
    assert_eq!(error.to_string(), "another talanton update is running");
    assert_eq!(server.requests(), 2);
    drop(held);
}

#[test]
fn changed_download_never_reaches_the_binary() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("pickcheck");
    fs::write(&binary, "old").unwrap();
    let mut changed = ARCHIVE.to_vec();
    changed[100] ^= 1;
    let server = Server::new().with(&archive_url(), &changed);
    let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
    let lock = tempfile::tempdir().unwrap();
    let error = install(
        &context(&fetch, "0.5.0"),
        &binary,
        &lock.path().join("lock"),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "the download does not match its sha256");
    assert_eq!(fs::read_to_string(&binary).unwrap(), "old");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
mod unix {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn script(path: &Path, body: &str) {
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn update_installs_the_signed_release_and_keeps_the_old_binary() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("pickcheck");
        script(&binary, "echo 'pickcheck 0.5.0'");
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o4750)).unwrap();
        let server = Server::new().with(&archive_url(), ARCHIVE);
        let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
        let lock = tempfile::tempdir().unwrap();
        let lock = lock.path().join("lock");
        let outcome = install(&context(&fetch, "0.5.0"), &binary, &lock).unwrap();
        let previous = dir.path().join("pickcheck.prev");
        assert_eq!(
            outcome,
            Outcome::Updated {
                from: version("0.5.0"),
                version: version("9.9.9"),
                previous: previous.clone(),
            }
        );
        // The new binary keeps the permission bits of the old one, which has
        // the same owner and group here, and not its setuid bit.
        let mode = fs::metadata(&binary).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o750);
        let run = |path: &Path| {
            let output = Command::new(path).output().unwrap();
            String::from_utf8(output.stdout).unwrap()
        };
        assert_eq!(run(&binary), "pickcheck 9.9.9\n");
        assert_eq!(run(&previous), "pickcheck 0.5.0\n");
        // Nothing else is left behind.
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert_eq!(server.asked.borrow().last(), Some(&archive_url()));
    }

    /// A process that started as 0.5.0 never undoes an update that another
    /// process installed in the meantime.
    #[test]
    fn version_on_disk_wins_over_the_version_of_this_process() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("pickcheck");
        script(&binary, "echo 'pickcheck 9.9.9'");
        let server = Server::new().with(&archive_url(), ARCHIVE);
        let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
        let lock = tempfile::tempdir().unwrap();
        let outcome = install(
            &context(&fetch, "0.5.0"),
            &binary,
            &lock.path().join("lock"),
        )
        .unwrap();
        assert_eq!(outcome, Outcome::Current(version("9.9.9")));
        assert_eq!(server.requests(), 2);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn new_binary_must_run_and_name_the_release() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("pickcheck");
        let release = version("9.9.9");
        script(&binary, "echo 'pickcheck 9.9.9'");
        assert!(check_runs(&binary, &release).is_ok());
        for body in ["echo 'pickcheck 9.9.8'", "echo 'pickcheck 9.9.9'; exit 1"] {
            script(&binary, body);
            let error = check_runs(&binary, &release).unwrap_err();
            assert_eq!(
                error.to_string(),
                "the new binary does not start on this system"
            );
        }
        // Linux refuses to start this file. macOS runs it as a shell script,
        // which fails.
        fs::write(&binary, "not a program").unwrap();
        let error = check_runs(&binary, &release).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("the new binary does not start")
        );
        let error = check_runs(&dir.path().join("missing"), &release).unwrap_err();
        assert_eq!(error.to_string(), "cannot prepare the new binary");
    }

    #[test]
    fn version_probe_times_out_for_hung_binary_or_leaked_stdout() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("talanton");
        script(&binary, "sleep 30");
        let error = version_of_with_timeout(&binary, Duration::from_millis(80)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);

        // Even when the direct child exits immediately, a background descendant
        // keeping stdout open must still respect the deadline.
        script(&binary, "sleep 2 & echo 'talanton 9.9.9'");
        let error = version_of_with_timeout(&binary, Duration::from_millis(120)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }

    #[test]
    fn copy_fallback_strips_setuid_and_setgid_bits() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("talanton");
        let dst = dir.path().join("talanton.prev");
        script(&src, "echo 'talanton 0.6.0'");
        fs::set_permissions(&src, fs::Permissions::from_mode(0o4750)).unwrap();
        copy_without_special_bits(&src, &dst).unwrap();
        let mode = fs::metadata(&dst).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o750);
    }

    #[test]
    fn folder_without_write_access_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("bin");
        fs::create_dir(&folder).unwrap();
        let binary = folder.join("pickcheck");
        fs::write(&binary, "old").unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(folder.join("probe"), "").is_ok() {
            // Root ignores the mode, so the case cannot happen here.
            return;
        }
        let server = Server::new().with(&archive_url(), ARCHIVE);
        let fetch = |url: &str, limit: u64, _: Duration| server.fetch(url, limit);
        let error =
            install(&context(&fetch, "0.5.0"), &binary, &dir.path().join("lock")).unwrap_err();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            error.to_string(),
            format!("cannot write {}", folder.display())
        );
        assert_eq!(fs::read_to_string(&binary).unwrap(), "old");
    }
}

#[test]
#[cfg(unix)]
fn managed_update_rotates_both_records_and_keeps_modified_aliases() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let staging = Staging::new(dir.path()).unwrap();
    let binary = dir.path().join("talanton");
    let new = staging.path().join("talanton");
    let alias = dir.path().join("pickcheck");
    for name in ["talanton", "pickcheck"] {
        let installed = dir.path().join(name);
        fs::write(&installed, "old").unwrap();
        fs::set_permissions(&installed, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(
            dir.path().join(format!(".{name}.install")),
            format!("talanton-v1 {} -\n", native::hash(b"old")),
        )
        .unwrap();
        fs::write(
            staging.path().join(name),
            format!("#!/bin/sh\necho '{name} 9.9.9'\n"),
        )
        .unwrap();
    }
    install_pair(&binary, &new, staging.path(), &version("9.9.9"), true).unwrap();
    for path in [&binary, &alias] {
        assert_eq!(version_of(path).unwrap(), Some(version("9.9.9")));
        let saved = Receipt::check(path).unwrap().unwrap();
        assert_eq!(saved.previous, native::hash(b"old"));
    }
    fs::write(&alias, "user wrapper").unwrap();
    fs::write(&new, "newer").unwrap();
    let backup = native::backup(&binary);
    fs::write(&backup, "user backup").unwrap();
    let err = install_pair(&binary, &new, staging.path(), &version("10.0.0"), true).unwrap_err();
    assert!(err.to_string().contains("unrecognized backup"));
    assert_eq!(fs::read_to_string(&backup).unwrap(), "user backup");
    assert_eq!(version_of(&binary).unwrap(), Some(version("9.9.9")));
    fs::write(&backup, "old").unwrap();
    install_pair(&binary, &new, staging.path(), &version("10.0.0"), true).unwrap();
    assert_eq!(fs::read_to_string(&alias).unwrap(), "user wrapper");
    assert_eq!(fs::read_to_string(&binary).unwrap(), "newer");
}

#[test]
fn manual_updates_keep_unrecorded_backups() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("talanton");
    let old = native::backup(&binary);
    fs::write(&old, "personal backup").unwrap();
    fs::write(&binary, "one").unwrap();
    for (current, next) in [("one", "two"), ("two", "three")] {
        let staging = Staging::new(dir.path()).unwrap();
        let new = staging.path().join("new");
        fs::write(&new, next).unwrap();
        let prev = install_pair(&binary, &new, staging.path(), &version("0.7.1"), false).unwrap();
        assert_eq!(fs::read_to_string(prev).unwrap(), current);
        assert_eq!(fs::read_to_string(&old).unwrap(), "personal backup");
        assert_eq!(fs::read_to_string(&binary).unwrap(), next);
    }
}
