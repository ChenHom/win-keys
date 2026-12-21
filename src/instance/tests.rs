use super::lock_in;
use std::{
    env, fs,
    io::{self, BufRead, Read},
    os::unix::fs::{MetadataExt, symlink},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    sync::{Barrier, Mutex},
    thread,
};

// A concurrent spawn can temporarily hold another test's open file
// description until exec closes it. Keep spawn outside the lock/relock
// interval, without serializing the eight competing owners themselves.
static SPAWN_GUARD: Mutex<()> = Mutex::new(());

// Tests never contend with a real service or need keyboard permissions.
fn scratch(name: &str, test: impl FnOnce(&Path)) {
    let path = env::temp_dir().join(format!("win-keys-{}-{name}", process::id()));
    fs::create_dir(&path).unwrap();
    test(&path);
    fs::remove_dir_all(path).unwrap();
}

#[test]
fn concurrent_first_start_has_one_owner_and_can_restart() {
    scratch("race", |dir| {
        let _guard = SPAWN_GUARD.lock().unwrap();
        let start = Barrier::new(8);
        let owners = thread::scope(|scope| {
            let threads: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        lock_in(dir)
                    })
                })
                .collect();
            // Retain the winning file until all contenders have returned.
            threads
                .into_iter()
                .map(|t| t.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert_eq!(owners.iter().filter(|r| r.is_ok()).count(), 1);
        for err in owners.iter().filter_map(|r| r.as_ref().err()) {
            assert_eq!(*err, "already running");
        }
        let metadata = dir.join("win-keys.run.lock").metadata().unwrap();
        assert_eq!(metadata.mode() & 0o077, 0);
        assert_eq!(metadata.len(), 0);
        drop(owners);
        assert_eq!(
            lock_in(dir).unwrap().metadata().unwrap().ino(),
            metadata.ino()
        );
    });
}

#[test]
fn killed_owner_releases_lock() {
    const CHILD: &str = "WIN_KEYS_TEST_CHILD_DIR";
    if let Some(path) = env::var_os(CHILD) {
        let _lock = lock_in(&PathBuf::from(path)).unwrap();
        println!("locked");
        // EOF also releases the child if the parent exits early.
        let _ = io::stdin().read(&mut [0u8]);
        return;
    }
    scratch("kill", |dir| {
        let guard = SPAWN_GUARD.lock().unwrap();
        let mut child = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "instance::tests::killed_owner_releases_lock",
                "--nocapture",
            ])
            .env(CHILD, dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        drop(guard);
        let output = io::BufReader::new(child.stdout.take().unwrap());
        assert!(output.lines().any(|line| line.unwrap().ends_with("locked")));
        assert_eq!(lock_in(dir).unwrap_err(), "already running");
        child.kill().unwrap();
        child.wait().unwrap();
        drop(lock_in(dir).unwrap());
    });
}

#[test]
fn unsafe_or_missing_paths_fail_closed_without_touching_the_target() {
    scratch("errors", |dir| {
        let target = dir.join("target");
        fs::write(&target, "preserve").unwrap();
        symlink(&target, dir.join("win-keys.run.lock")).unwrap();
        for path in [dir, &dir.join("missing")] {
            assert!(lock_in(path).unwrap_err().contains("cannot open"));
        }
        assert_eq!(fs::read(target).unwrap(), b"preserve");
    });
}
