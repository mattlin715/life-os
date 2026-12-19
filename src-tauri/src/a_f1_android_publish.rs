//! Android-compatible atomic no-replace publication; no overwrite fallback.
use super::*;
use std::ffi::CString;
use std::os::{
    fd::AsRawFd,
    raw::{c_char, c_int, c_uint, c_void},
};
type Rename = unsafe extern "C" fn(c_int, *const c_char, c_int, *const c_char, c_uint) -> c_int;
#[derive(Clone, Copy)]
pub(super) struct Publisher(Rename);

pub(super) fn io(stage: &str, e: std::io::Error) -> MigrationError {
    let tag = match e.raw_os_error() {
        Some(n) if (0..=4095).contains(&n) => format!("e{n}"),
        _ => "io".into(),
    };
    fail(&format!("a_publish_preserved:{stage}:{tag}"))
}
impl Publisher {
    pub(super) fn system() -> Result<Self, MigrationError> {
        #[cfg(any(
            target_os = "linux",
            all(target_os = "android", target_pointer_width = "64")
        ))]
        {
            #[link(name = "dl")]
            unsafe extern "C" {
                fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
            }
            // Bionic exports renameat2 from API30. Resolve at runtime to keep
            // minSDK24 loadable; absence refuses, never links a newer API stub.
            // SAFETY: RTLD_DEFAULT and a static nul-terminated system symbol;
            // only a non-null libc renameat2 pointer is cast to its NDK ABI.
            let p = unsafe { dlsym(std::ptr::null_mut(), c"renameat2".as_ptr()) };
            if p.is_null() {
                return Err(fail("a_publish_preserved:platform_unavailable"));
            }
            Ok(Self(unsafe {
                std::mem::transmute::<*mut c_void, Rename>(p)
            }))
        }
        #[cfg(not(any(
            target_os = "linux",
            all(target_os = "android", target_pointer_width = "64")
        )))]
        {
            Err(fail("a_publish_preserved:platform_unavailable"))
        }
    }
    pub(super) fn move_name(&self, dir: &File, from: &str, to: &str) -> std::io::Result<()> {
        let name = |s: &str| {
            if s.is_empty() || s.len() > 128 || s.contains('/') || s == "." || s == ".." {
                return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
            }
            CString::new(s).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))
        };
        let from = name(from)?;
        let to = name(to)?;
        // SAFETY: both C strings and the owned same-directory fd remain live.
        // RENAME_NOREPLACE=1 (locked NDK stdio.h); libc retains neither pointer.
        if unsafe {
            (self.0)(
                dir.as_raw_fd(),
                from.as_ptr(),
                dir.as_raw_fd(),
                to.as_ptr(),
                1,
            )
        } == 0
        {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
    pub(super) fn probe(&self, path: &Path) -> Result<(), MigrationError> {
        let mut from = OpenOptions::new()
            .write(true)
            .read(true)
            .create_new(true)
            .mode(0o600)
            .open(path.join("probe-from"))
            .map_err(|e| io("probe_create", e))?;
        from.write_all(b"native-no-replace-source")
            .map_err(|e| io("probe_write", e))?;
        from.sync_all().map_err(|e| io("probe_sync", e))?;
        let mut collision = OpenOptions::new()
            .write(true)
            .read(true)
            .create_new(true)
            .mode(0o600)
            .open(path.join("probe-collision"))
            .map_err(|e| io("probe_create", e))?;
        collision
            .write_all(b"preserve-collision")
            .map_err(|e| io("probe_write", e))?;
        collision.sync_all().map_err(|e| io("probe_sync", e))?;
        let before = file_identity(&path.join("probe-from"))?;
        let dir = File::open(path).map_err(|e| io("probe_directory", e))?;
        match self.move_name(&dir, "probe-from", "probe-collision") {
            Err(e) if e.raw_os_error() == Some(17) => {}
            Err(e) => return Err(io("probe_conflict", e)),
            Ok(()) => return Err(fail("a_publish_preserved:probe_overwrite")),
        }
        if fs::read(path.join("probe-from")).map_err(|e| io("probe_read", e))?
            != b"native-no-replace-source"
            || fs::read(path.join("probe-collision")).map_err(|e| io("probe_read", e))?
                != b"preserve-collision"
        {
            return Err(fail("a_publish_preserved:probe_changed"));
        }
        self.move_name(&dir, "probe-from", "probe-to")
            .map_err(|e| io("probe_move", e))?;
        if path.join("probe-from").exists()
            || file_identity(&path.join("probe-to"))? != before
            || fs::read(path.join("probe-to")).map_err(|e| io("probe_read", e))?
                != b"native-no-replace-source"
        {
            return Err(fail("a_publish_preserved:probe_changed"));
        }
        dir.sync_all().map_err(|e| io("probe_directory_sync", e))
    }
}
