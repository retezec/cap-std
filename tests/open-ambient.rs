#[macro_use]
mod sys_common;

use cap_std::ambient_authority;
use cap_std::fs::{Dir, File};

#[test]
fn test_open_ambient() {
    let _ = File::open_ambient("Cargo.toml", ambient_authority()).unwrap();
}

#[test]
fn test_create_ambient() {
    let dir = tempfile::tempdir().unwrap();
    let foo_path = dir.path().join("foo");
    let _ = File::create_ambient(&foo_path, ambient_authority()).unwrap();
    let _ = File::open_ambient(&foo_path, ambient_authority()).unwrap();
    let _ = File::create_ambient(&foo_path, ambient_authority()).unwrap();
}

#[test]
fn test_create_dir_ambient() {
    let dir = tempfile::tempdir().unwrap();
    let foo_path = dir.path().join("foo");
    Dir::create_ambient_dir_all(&foo_path, ambient_authority()).unwrap();
    let foo = Dir::open_ambient_dir(&foo_path, ambient_authority()).unwrap();
    let base = foo.open_parent_dir(ambient_authority()).unwrap();
    let _foo_again = base.open_dir("foo").unwrap();
}

#[cfg(windows)]
#[test]
fn open_long_parent_directory() {
    use std::os::windows::ffi::OsStrExt;

    let temp = tempfile::tempdir().unwrap();
    let mut parent = temp.path().to_owned();
    while parent.as_os_str().encode_wide().count() < 270 {
        parent.push("long directory name");
    }
    let child = parent.join("child");
    std::fs::create_dir_all(&child).unwrap();
    std::fs::write(parent.join("marker"), b"parent").unwrap();
    let dir = Dir::open_ambient_dir(&child, ambient_authority()).unwrap();
    let up = dir.open_parent_dir(ambient_authority()).unwrap();
    assert_eq!(up.read("marker").unwrap(), b"parent");
}

#[cfg(windows)]
#[test]
fn open_parent_keeps_verbatim_name() {
    // A trailing dot distinguishes the two parents even on hosts that
    // accept unprefixed paths longer than MAX_PATH.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let plain = root.join("project");
    let exact = root.join("project.");
    let child = exact.join("child");
    std::fs::create_dir(&plain).unwrap();
    std::fs::create_dir(&exact).unwrap();
    std::fs::create_dir(&child).unwrap();
    std::fs::write(plain.join("marker"), b"plain").unwrap();
    std::fs::write(exact.join("marker"), b"exact").unwrap();
    let dir = Dir::open_ambient_dir(&child, ambient_authority()).unwrap();
    let up = dir.open_parent_dir(ambient_authority()).unwrap();
    assert_eq!(up.read("marker").unwrap(), b"exact");
}
