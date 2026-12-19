//! **Portable Data Folder**: `data\` di sebelah `.exe`, sekaligus sumber aset.

use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gpui::{AssetSource, Result, SharedString};

const SUBDIRECTORIES: [&str; 2] = ["backgrounds", "fonts"];

/// Folder `data\` di sebelah `.exe`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFolder {
    root: PathBuf,
}

#[derive(Debug)]
pub enum DataFolderError {
    Executable(io::Error),
    Parent(PathBuf),
    Create { path: PathBuf, source: io::Error },
}

impl fmt::Display for DataFolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Executable(source) => {
                write!(f, "lokasi .exe tidak dapat dibaca: {source}")
            }
            Self::Parent(path) => write!(f, "{} tidak punya folder induk", path.display()),
            Self::Create { path, source } => {
                write!(f, "folder {} tidak dapat dibuat: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for DataFolderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Executable(source) => Some(source),
            Self::Create { source, .. } => Some(source),
            Self::Parent(_) => None,
        }
    }
}

/// `current_exe()` bisa mengembalikan prefix verbatim `\\?\`; dibuang agar path
/// yang ditampilkan ke user dan dipakai sebagai base aset tetap normal.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|raw| raw.strip_prefix(r"\\?\")) {
        Some(stripped) => PathBuf::from(stripped),
        None => path,
    }
}

impl DataFolder {
    /// Resolve `<dir exe>\data` lalu buat foldernya bila belum ada.
    pub fn resolve() -> Result<Self, DataFolderError> {
        let exe = std::env::current_exe().map_err(DataFolderError::Executable)?;
        let dir = exe
            .parent()
            .ok_or_else(|| DataFolderError::Parent(exe.clone()))?;
        Self::at(strip_verbatim(dir.join("data")))
    }

    pub fn at(root: PathBuf) -> Result<Self, DataFolderError> {
        for sub in std::iter::once("").chain(SUBDIRECTORIES) {
            let path = root.join(sub);
            fs::create_dir_all(&path).map_err(|source| DataFolderError::Create {
                path: path.clone(),
                source,
            })?;
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl AssetSource for DataFolder {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match fs::read(self.root.join(path)) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let dir = self.root.join(path);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(err.into()),
        };

        let mut names = Vec::new();
        for entry in entries {
            names.push(SharedString::from(
                entry?.file_name().to_string_lossy().into_owned(),
            ));
        }
        names.sort();
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("custom-stopwatch-{name}"));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn resolve_creates_data_folder_and_subdirectories() {
        let root = temp_root("creates");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");

        assert_eq!(folder.root(), root.as_path());
        for sub in SUBDIRECTORIES {
            assert!(root.join(sub).is_dir(), "{sub} harus dibuat");
        }
    }

    #[test]
    fn resolve_reports_the_failing_path() {
        let root = temp_root("blocked");
        fs::create_dir_all(&root).expect("folder uji");
        let blocker = root.join("blocked");
        fs::write(&blocker, b"bukan folder").expect("berkas penghalang");

        let error = DataFolder::at(blocker.clone()).expect_err("harus gagal");
        let message = error.to_string();

        assert!(message.contains("tidak dapat dibuat"), "{message}");
        assert!(
            message.contains(&blocker.display().to_string()),
            "{message}"
        );
    }

    #[test]
    fn asset_source_reads_relative_paths_and_reports_missing_as_none() {
        let root = temp_root("assets");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        fs::write(root.join("backgrounds").join("a.png"), b"png").expect("berkas uji");

        assert_eq!(
            folder.load("backgrounds/a.png").expect("baca"),
            Some(Cow::Owned(b"png".to_vec()))
        );
        assert_eq!(folder.load("backgrounds/hilang.png").expect("baca"), None);
        assert_eq!(
            folder.list("backgrounds").expect("list"),
            vec![SharedString::from("a.png")]
        );
        assert!(folder.list("tidak-ada").expect("list").is_empty());
    }

    #[test]
    fn strip_verbatim_removes_the_extended_length_prefix() {
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\C:\app\data")),
            PathBuf::from(r"C:\app\data")
        );
        assert_eq!(
            strip_verbatim(PathBuf::from(r"C:\app\data")),
            PathBuf::from(r"C:\app\data")
        );
    }
}
