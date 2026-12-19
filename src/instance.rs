//! A foreground run and a launchd job must contend for the same file.
use std::{
    ffi::{OsStr, c_char, c_int},
    fs::{File, TryLockError},
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::Path,
};

// Darwin unistd.h and sys/fcntl.h.
const CS_DARWIN_USER_CACHE_DIR: c_int = 65538;
const O_NOFOLLOW: c_int = 0x0100;
const O_NONBLOCK: c_int = 0x0004;

unsafe extern "C" {
    fn confstr(name: c_int, buf: *mut c_char, len: usize) -> usize;
}

pub fn acquire() -> Result<File, &'static str> {
    // The OS supplies a private, local directory independent of HOME, TMPDIR
    // and the installation path. confstr includes the NUL in the required size.
    let mut buf = [0u8; 1024];
    let len = unsafe { confstr(CS_DARWIN_USER_CACHE_DIR, buf.as_mut_ptr().cast(), buf.len()) };
    if len <= 1 || len > buf.len() {
        return Err("cannot locate the macOS user cache directory");
    }
    let dir = Path::new(OsStr::from_bytes(&buf[..len - 1]));
    lock_in(dir)
}

fn lock_in(dir: &Path) -> Result<File, &'static str> {
    // Never truncate or unlink the file. Replacing its inode could let a new
    // process lock a different file while the original owner is still running.
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(dir.join("win-keys.run.lock"))
        .map_err(|_| "cannot open win-keys.run.lock in the macOS user cache directory")?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("win-keys.run.lock must be a regular file");
    }
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err("already running"),
        Err(TryLockError::Error(_)) => Err("cannot lock win-keys.run.lock"),
    }
}

#[cfg(test)]
mod tests;
