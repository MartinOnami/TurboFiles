//! The [`RemoteFs`] trait implemented by every protocol client.

use std::path::Path;

use crate::error::Result;
use crate::models::{DirEntry, EntryKind};

/// Progress callback: `(bytes_transferred_so_far, total_bytes) -> keep_going`.
///
/// Returning `false` asks the in-progress transfer to abort as soon as possible
/// (used to honour mid-stream cancellation).
pub type ProgressFn<'a> = dyn FnMut(u64, u64) -> bool + Send + 'a;

/// A connected remote filesystem. All methods are blocking.
pub trait RemoteFs: Send {
    /// The initial working directory after login.
    fn cwd(&mut self) -> Result<String>;

    /// List the entries of `path`.
    fn list(&mut self, path: &str) -> Result<Vec<DirEntry>>;

    /// Download `remote` to the local `dest` file, reporting progress.
    ///
    /// When `resume` is true and a partial `dest` already exists, the transfer
    /// continues from the existing file's length instead of starting over.
    fn download(
        &mut self,
        remote: &str,
        dest: &Path,
        resume: bool,
        progress: &mut ProgressFn,
    ) -> Result<()>;

    /// Upload the local `src` file to `remote`, reporting progress.
    ///
    /// When `resume` is true and a partial remote file already exists, the
    /// transfer continues from the remote file's length instead of restarting.
    fn upload(
        &mut self,
        src: &Path,
        remote: &str,
        resume: bool,
        progress: &mut ProgressFn,
    ) -> Result<()>;

    /// Delete a file or empty directory at `path`.
    fn delete(&mut self, _path: &str) -> Result<()> {
        Err(crate::error::Error::Remote(
            "delete not supported by this protocol".into(),
        ))
    }

    /// Delete a directory and everything under it, depth-first (FileZilla's
    /// "delete folder"). Only `Directory` entries are descended into, so a
    /// symlink is removed itself and its target is never touched.
    fn delete_tree(&mut self, path: &str) -> Result<()> {
        for e in self.list(path)? {
            if matches!(e.kind, EntryKind::Directory) {
                self.delete_tree(&e.path)?;
            } else {
                self.delete(&e.path)?;
            }
        }
        self.delete(path)
    }

    /// Change permission bits (e.g. `0o755`).
    fn chmod(&mut self, _path: &str, _mode: u32) -> Result<()> {
        Err(crate::error::Error::Remote(
            "changing permissions is not supported by this protocol".into(),
        ))
    }

    /// chmod a folder and its contents, depth-first: children before the folder,
    /// so a restrictive mode can't lock the walk out. `files` / `dirs` pick what
    /// gets the mode (FileZilla's "apply to"). Symlinks are skipped, never followed.
    fn chmod_tree(&mut self, path: &str, mode: u32, files: bool, dirs: bool) -> Result<()> {
        for e in self.list(path)? {
            match e.kind {
                EntryKind::Directory => self.chmod_tree(&e.path, mode, files, dirs)?,
                EntryKind::File if files => self.chmod(&e.path, mode)?,
                _ => {}
            }
        }
        if dirs {
            self.chmod(path, mode)?;
        }
        Ok(())
    }

    /// Create an empty file, without truncating an existing one.
    fn create_file(&mut self, _path: &str) -> Result<()> {
        Err(crate::error::Error::Remote(
            "creating files is not supported by this protocol".into(),
        ))
    }

    /// Rename / move `from` to `to`.
    fn rename(&mut self, _from: &str, _to: &str) -> Result<()> {
        Err(crate::error::Error::Remote(
            "rename not supported by this protocol".into(),
        ))
    }

    /// Create a directory at `path`.
    fn mkdir(&mut self, _path: &str) -> Result<()> {
        Err(crate::error::Error::Remote(
            "mkdir not supported by this protocol".into(),
        ))
    }

    /// Send a lightweight keep-alive (e.g. FTP `NOOP`) to stop an idle control
    /// connection from being dropped by the server. Default is a no-op.
    fn keep_alive(&mut self) -> Result<()> {
        Ok(())
    }

    /// Gracefully close the connection. Default is a no-op.
    fn disconnect(&mut self) -> Result<()> {
        Ok(())
    }

    /// The server's SSH host-key fingerprint, if this protocol has one (SFTP).
    /// Used to persist trust-on-first-use after a successful connect.
    fn host_key_fingerprint(&self) -> Option<String> {
        None
    }
}
