//! `generate`: never overwrites, private mode, thresholds; `--version` / `--help` exit 0.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use fs_tool_tuf_publish::generate_keys;

const DAY: Duration = Duration::from_secs(86_400);

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_fs-tool-tuf-publish"))
}

fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

#[test]
fn second_generate_fails_and_leaves_files_byte_identical() {
    let d = tempfile::tempdir().unwrap();
    generate_keys(d.path(), 2, 1, DAY).unwrap();
    let before = snapshot(d.path());
    let e = generate_keys(d.path(), 2, 1, DAY).unwrap_err();
    assert!(e.to_string().contains("already exists"), "{e}");
    assert_eq!(before, snapshot(d.path()));
    let out = bin()
        .args(["generate"])
        .arg(d.path())
        .args(["--root-keys", "2", "--threshold", "1"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(before, snapshot(d.path()));
}

#[cfg(unix)]
#[test]
fn key_files_are_mode_0600() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    generate_keys(d.path(), 2, 1, DAY).unwrap();
    for n in ["root-1", "root-2", "targets", "snapshot", "timestamp"] {
        let m = std::fs::metadata(d.path().join(format!("{n}.pk8")))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(m & 0o777, 0o600, "{n}");
    }
}

#[cfg(unix)]
#[test]
fn a_symlink_is_not_followed() {
    let d = tempfile::tempdir().unwrap();
    let victim = d.path().join("victim.txt");
    std::fs::write(&victim, b"keep").unwrap();
    let keys = d.path().join("keys");
    std::fs::create_dir(&keys).unwrap();
    std::os::unix::fs::symlink(&victim, keys.join("snapshot.pk8")).unwrap();
    assert!(generate_keys(&keys, 1, 1, DAY).is_err());
    assert_eq!(std::fs::read(&victim).unwrap(), b"keep");
    assert!(
        !keys.join("targets.pk8").exists(),
        "nothing is written before the check"
    );
}

#[test]
fn threshold_must_not_exceed_the_root_keys() {
    let d = tempfile::tempdir().unwrap();
    assert!(generate_keys(d.path(), 1, 2, DAY).is_err());
    assert!(generate_keys(d.path(), 2, 0, DAY).is_err());
    assert_eq!(snapshot(d.path()).len(), 0);
}

#[test]
fn the_root_threshold_is_the_asked_one() {
    let d = tempfile::tempdir().unwrap();
    generate_keys(d.path(), 3, 2, DAY).unwrap();
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(d.path().join("root.json")).unwrap()).unwrap();
    assert_eq!(json["signed"]["roles"]["root"]["threshold"], 2);
    assert_eq!(
        json["signed"]["roles"]["root"]["keyids"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(json["signed"]["roles"]["targets"]["threshold"], 1);
}

#[test]
fn version_and_help_exit_zero_on_stdout() {
    let v = bin().arg("--version").output().unwrap();
    assert!(v.status.success());
    assert_eq!(
        String::from_utf8_lossy(&v.stdout).trim(),
        concat!("fs-tool-tuf-publish ", env!("CARGO_PKG_VERSION"))
    );
    let h = bin().arg("--help").output().unwrap();
    assert!(h.status.success());
    assert!(String::from_utf8_lossy(&h.stdout).contains("usage:"));
}
