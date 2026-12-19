//! Nonblocking native owner lock. No lock-file deletion, retry or lock bypass.
use std::{fs::{File, TryLockError}, io};

#[cfg(any(target_os = "android", target_os = "linux"))]
pub(super) fn try_lock(file: &File) -> Result<(), TryLockError> {
    use std::os::{fd::AsRawFd, raw::c_int};
    unsafe extern "C" { fn flock(fd: c_int, operation: c_int) -> c_int; }
    // NDK r30 sys/file.h + asm-generic/fcntl.h: LOCK_EX=2, LOCK_NB=4.
    // Same flock owner/last-open-description lifetime as std on Linux.
    // SAFETY: File owns a live fd for this call; flock takes only integer
    // arguments and neither closes nor retains the fd. No pointer crosses FFI.
    if unsafe { flock(file.as_raw_fd(), 2 | 4) } == 0 { return Ok(()); }
    let error=io::Error::last_os_error();
    if error.kind()==io::ErrorKind::WouldBlock { Err(TryLockError::WouldBlock) }
    else { Err(TryLockError::Error(error)) }
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
pub(super) fn try_lock(file: &File) -> Result<(), TryLockError> {
    file.try_lock()
}

pub(super) fn code(error: TryLockError) -> &'static str {
    match error {
        TryLockError::WouldBlock => "storage_busy_preserved",
        TryLockError::Error(e) if e.kind()==io::ErrorKind::Unsupported => "a_os_lock_unsupported_preserved",
        TryLockError::Error(_) => "a_os_lock_io_preserved",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;

    #[test]
    fn unsupported_is_not_contention() {
        assert_eq!(code(TryLockError::Error(io::Error::from(io::ErrorKind::Unsupported))), "a_os_lock_unsupported_preserved");
    }
    #[test]
    fn io_failure_is_not_contention() {
        assert_eq!(code(TryLockError::Error(io::Error::from(io::ErrorKind::PermissionDenied))), "a_os_lock_io_preserved");
    }
    #[test]
    fn contention_remains_busy() {
        assert_eq!(code(TryLockError::WouldBlock), "storage_busy_preserved");
    }
    #[test]
    fn separate_open_blocks_until_last_owner_clone_closes() {
        let path = std::env::temp_dir().join(format!("life-os-native-lock-{}", std::process::id()));
        let owner=OpenOptions::new().create_new(true).read(true).write(true).open(&path).unwrap();
        let other=OpenOptions::new().read(true).write(true).open(&path).unwrap();
        let before=std::fs::read(&path).unwrap();
        try_lock(&owner).unwrap();
        let clone=owner.try_clone().unwrap();
        assert!(matches!(try_lock(&other),Err(TryLockError::WouldBlock)));
        drop(owner);
        assert!(matches!(try_lock(&other),Err(TryLockError::WouldBlock)));
        drop(clone);
        try_lock(&other).unwrap();
        assert_eq!(before,std::fs::read(&path).unwrap());
        drop(other);std::fs::remove_file(path).unwrap();
    }
    #[cfg(target_os="linux")]
    #[test]
    fn native_and_std_locks_interoperate_both_directions() {
        let path=std::env::temp_dir().join(format!("life-os-lock-interop-{}",std::process::id()));
        let one=OpenOptions::new().create_new(true).read(true).write(true).open(&path).unwrap();
        let two=OpenOptions::new().read(true).write(true).open(&path).unwrap();
        one.try_lock().unwrap();
        assert!(matches!(try_lock(&two),Err(TryLockError::WouldBlock)));
        drop(one);try_lock(&two).unwrap();
        let three=OpenOptions::new().read(true).write(true).open(&path).unwrap();
        assert!(matches!(three.try_lock(),Err(TryLockError::WouldBlock)));
        drop(two);three.try_lock().unwrap();drop(three);std::fs::remove_file(path).unwrap();
    }
}
