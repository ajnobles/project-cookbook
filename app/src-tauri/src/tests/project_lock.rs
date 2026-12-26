//! Tests for project\project_lock.rs.

use super::*;
use crate::support::TempDir;
use std::fs::File;

#[test]
fn second_lock_fails_until_the_first_is_dropped() {
    let tmp = TempDir::new("lock");
    let song = tmp.0.join("Song");
    let other = tmp.0.join("Other");
    fs::create_dir_all(&song).unwrap();
    fs::create_dir_all(&other).unwrap();

    let first = ProjectLock::try_acquire(&song).unwrap();
    assert!(song.join(LOCK_FILE).is_file());
    assert!(ProjectLock::try_acquire(&song).is_err());
    let _other = ProjectLock::try_acquire(&other).unwrap(); // other projects aren't blocked
    drop(first);
    assert!(!song.join(LOCK_FILE).exists()); // cleaned up
    assert!(ProjectLock::try_acquire(&song).is_ok());
}

#[test]
fn stale_lock_is_cleared() {
    let tmp = TempDir::new("stale-lock");
    let lock_file = tmp.0.join(LOCK_FILE);
    let file = File::create(&lock_file).unwrap();

    file.set_modified(SystemTime::now() - Duration::from_secs(60))
        .unwrap();
    assert!(ProjectLock::try_acquire(&tmp.0).is_err()); // a minute old: still held

    file.set_modified(SystemTime::now() - STALE_AFTER - Duration::from_secs(1))
        .unwrap();
    drop(file);
    let lock = ProjectLock::try_acquire(&tmp.0).unwrap();
    drop(lock);
    assert!(!lock_file.exists());
}

// TODO: the same test on Linux and macOS. There, a file can be deleted while it's open; a
// folder without write permission blocks it instead (unless the tests run as root).
#[cfg(windows)]
#[test]
fn stale_lock_that_cant_be_removed_says_so() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmp = TempDir::new("stuck-lock");
    let lock_file = tmp.0.join(LOCK_FILE);
    // share_mode without FILE_SHARE_DELETE: while this is open, Windows refuses to delete it
    const FILE_SHARE_READ: u32 = 1;
    let held = OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(FILE_SHARE_READ)
        .open(&lock_file)
        .unwrap();
    held.set_modified(SystemTime::now() - STALE_AFTER - Duration::from_secs(1))
        .unwrap();

    let error = ProjectLock::try_acquire(&tmp.0).err().unwrap();
    // the OS's reason follows the colon, unlike the "Try again." of a lock that's held
    let expected = format!("Unable to acquire lock for {}: ", tmp.0.display());
    assert!(error.starts_with(&expected), "{error}");
    drop(held);
    assert!(ProjectLock::try_acquire(&tmp.0).is_ok()); // removable again
}
