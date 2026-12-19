//! **Portable Data Folder**: `data\` di sebelah `.exe`, sekaligus sumber aset.

use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gpui::{AssetSource, Result, SharedString};

use crate::settings::{
    Settings, is_background_file_name, is_background_relative_path, is_font_file_name,
    is_font_relative_path,
};

const SUBDIRECTORIES: [&str; 2] = ["backgrounds", "fonts"];
const SETTINGS_FILE: &str = "settings.json";
const SETTINGS_TEMP_FILE: &str = "settings.json.tmp";
const FONT_DIRECTORY: &str = "fonts";
const BACKGROUND_DIRECTORY: &str = "backgrounds";

/// Folder `data\` di sebelah `.exe`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFolder {
    root: PathBuf,
}

/// Font sumber yang sudah lolos validasi dan siap didaftarkan lalu disimpan.
pub(crate) struct PreparedFont {
    pub(crate) relative: String,
    pub(crate) family: String,
    pub(crate) bytes: Vec<u8>,
}

#[derive(Debug)]
pub enum DataFolderError {
    Executable(io::Error),
    Parent(PathBuf),
    Create { path: PathBuf, source: io::Error },
    Read { path: PathBuf, source: io::Error },
    Write { path: PathBuf, source: io::Error },
    Font(String),
    Background(String),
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
            Self::Read { path, source } => {
                write!(f, "berkas {} tidak dapat dibaca: {source}", path.display())
            }
            Self::Write { path, source } => {
                write!(f, "berkas {} tidak dapat ditulis: {source}", path.display())
            }
            Self::Font(message) | Self::Background(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for DataFolderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Executable(source) => Some(source),
            Self::Create { source, .. }
            | Self::Read { source, .. }
            | Self::Write { source, .. } => Some(source),
            Self::Parent(_) | Self::Font(_) | Self::Background(_) => None,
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

    /// Baca `settings.json`; berkas hilang atau korup menghasilkan default.
    pub fn load_settings(&self) -> Result<Settings, DataFolderError> {
        let path = self.root.join(SETTINGS_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Settings::from_json(&text)),
            Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(source) => Err(DataFolderError::Read { path, source }),
        }
    }

    /// Tulis `settings.json` secara atomik: temp file lalu rename.
    pub fn save_settings(&self, settings: &Settings) -> Result<(), DataFolderError> {
        let path = self.root.join(SETTINGS_FILE);
        let temp = self.root.join(SETTINGS_TEMP_FILE);
        let write = || -> io::Result<()> {
            let mut file = fs::File::create(&temp)?;
            io::Write::write_all(&mut file, settings.to_json().as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &path)
        };
        write().map_err(|source| DataFolderError::Write {
            path: path.clone(),
            source,
        })
    }

    /// Path **Custom Font** relatif yang ada di `data\fonts\`, urut nama.
    pub fn fonts(&self) -> Result<Vec<String>, DataFolderError> {
        let dir = self.root.join(FONT_DIRECTORY);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(DataFolderError::Read { path: dir, source }),
        };
        let mut fonts = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|source| DataFolderError::Read {
                path: dir.clone(),
                source,
            })?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_font_file_name(&name) {
                fonts.push(format!("{FONT_DIRECTORY}/{name}"));
            }
        }
        fonts.sort();
        Ok(fonts)
    }

    /// Baca dan validasi font sumber sebelum berkas apa pun disalin.
    pub(crate) fn prepare_font(&self, source: &Path) -> Result<PreparedFont, DataFolderError> {
        let name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| is_font_file_name(name))
            .ok_or_else(|| DataFolderError::Font("pilih berkas font .ttf atau .otf".into()))?;
        let bytes = fs::read(source).map_err(|error| DataFolderError::Read {
            path: source.to_path_buf(),
            source: error,
        })?;
        let family = font_family(&bytes)?;
        Ok(PreparedFont {
            relative: format!("{FONT_DIRECTORY}/{name}"),
            family,
            bytes,
        })
    }

    /// Salin font yang sudah tervalidasi ke `data\fonts\` secara atomik.
    pub(crate) fn store_font(&self, relative: &str, bytes: &[u8]) -> Result<(), DataFolderError> {
        let name = relative
            .strip_prefix(FONT_DIRECTORY)
            .and_then(|name| name.strip_prefix('/'))
            .filter(|name| is_font_file_name(name))
            .ok_or_else(|| {
                DataFolderError::Font(
                    "path font harus menunjuk berkas TTF/OTF di folder fonts".into(),
                )
            })?;
        let target = self.root.join(relative);
        let temp = self.root.join(FONT_DIRECTORY).join(format!("{name}.tmp"));
        let write = || -> io::Result<()> {
            fs::write(&temp, bytes)?;
            fs::rename(&temp, &target)
        };
        write().map_err(|source| DataFolderError::Write {
            path: target.clone(),
            source,
        })
    }

    /// Salin font TTF/OTF ke `data\fonts\`; file sumber tidak pernah dipakai langsung.
    #[cfg(test)]
    pub fn import_font(&self, source: &Path) -> Result<String, DataFolderError> {
        let font = self.prepare_font(source)?;
        self.store_font(&font.relative, &font.bytes)?;
        Ok(font.relative)
    }

    /// Salin gambar PNG/JPG/JPEG ke `data\backgrounds\`; file sumber tidak pernah
    /// dipakai langsung.
    pub fn import_background(&self, source: &Path) -> Result<String, DataFolderError> {
        let name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| is_background_file_name(name))
            .ok_or_else(|| {
                DataFolderError::Background("pilih berkas gambar .png, .jpg, atau .jpeg".into())
            })?;
        let bytes = fs::read(source).map_err(|error| DataFolderError::Read {
            path: source.to_path_buf(),
            source: error,
        })?;
        let relative = format!("{BACKGROUND_DIRECTORY}/{name}");
        let target = self.root.join(&relative);
        let temp = self
            .root
            .join(BACKGROUND_DIRECTORY)
            .join(format!("{name}.tmp"));
        let write = || -> io::Result<()> {
            fs::write(&temp, &bytes)?;
            fs::rename(&temp, &target)
        };
        write().map_err(|source| DataFolderError::Write {
            path: target,
            source,
        })?;
        Ok(relative)
    }

    /// Background hanya boleh dibaca dari `data\backgrounds\`.
    pub fn read_background(&self, relative: &str) -> Result<Vec<u8>, DataFolderError> {
        if !is_background_relative_path(relative) {
            return Err(DataFolderError::Background(
                "path background harus menunjuk berkas PNG/JPG/JPEG di folder backgrounds".into(),
            ));
        }
        let path = self.root.join(relative);
        fs::read(&path).map_err(|source| DataFolderError::Read { path, source })
    }

    /// Baca font hanya dari `data\fonts\`; path di luar boundary ditolak sebelum IO.
    pub fn read_font(&self, relative: &str) -> Result<Vec<u8>, DataFolderError> {
        if !is_font_relative_path(relative) {
            return Err(DataFolderError::Font(
                "path font harus menunjuk berkas TTF/OTF di folder fonts".to_string(),
            ));
        }
        let path = self.root.join(relative);
        fs::read(&path).map_err(|source| DataFolderError::Read { path, source })
    }
}

fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]))
}

fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *bytes.get(at)?,
        *bytes.get(at + 1)?,
        *bytes.get(at + 2)?,
        *bytes.get(at + 3)?,
    ]))
}

/// Nama keluarga font dari tabel `name` sfnt (TTF/OTF), dipakai sebagai
/// `font_family` global. Koleksi font (`ttcf`) ditolak karena ambigu.
pub fn font_family(bytes: &[u8]) -> Result<String, DataFolderError> {
    let invalid = || DataFolderError::Font("berkas font tidak valid".to_string());
    let magic = bytes.get(0..4).ok_or_else(invalid)?;
    if magic != [0x00, 0x01, 0x00, 0x00] && magic != b"OTTO" && magic != b"true" {
        return Err(invalid());
    }
    let tables = be_u16(bytes, 4).ok_or_else(invalid)? as usize;
    let mut name_table = None;
    for index in 0..tables {
        let record = 12 + index * 16;
        if bytes.get(record..record + 4) == Some(b"name") {
            name_table = Some((be_u32(bytes, record + 8).ok_or_else(invalid)? as usize, 0));
            break;
        }
    }
    let (start, _) = name_table.ok_or_else(invalid)?;
    let count = be_u16(bytes, start + 2).ok_or_else(invalid)? as usize;
    let storage = start + be_u16(bytes, start + 4).ok_or_else(invalid)? as usize;
    let mut fallback = None;
    for index in 0..count {
        let record = start + 6 + index * 12;
        let (platform, encoding, name_id, length, offset) = (
            be_u16(bytes, record).ok_or_else(invalid)?,
            be_u16(bytes, record + 2).ok_or_else(invalid)?,
            be_u16(bytes, record + 6).ok_or_else(invalid)?,
            be_u16(bytes, record + 8).ok_or_else(invalid)? as usize,
            be_u16(bytes, record + 10).ok_or_else(invalid)? as usize,
        );
        if name_id != 1 {
            continue;
        }
        let from = storage + offset;
        let raw = bytes.get(from..from + length).ok_or_else(invalid)?;
        let family = if platform == 3 && (encoding == 1 || encoding == 10) {
            let units = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>();
            String::from_utf16(&units).map_err(|_| invalid())?
        } else if platform == 1 {
            raw.iter().map(|byte| char::from(*byte)).collect()
        } else {
            continue;
        };
        if platform == 3 {
            return Ok(family);
        }
        fallback.get_or_insert(family);
    }
    fallback.ok_or_else(invalid)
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
    fn settings_are_saved_atomically_and_round_trip() {
        let root = temp_root("settings-atomic");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        let mut settings = Settings::default();
        settings.set_label("Sesi latihan");
        settings
            .set_font(Some("fonts/Latin Modern.otf"))
            .expect("path font valid");

        folder.save_settings(&settings).expect("settings disimpan");

        assert_eq!(folder.load_settings().expect("settings dimuat"), settings);
        assert!(root.join(SETTINGS_FILE).is_file());
        assert!(!root.join(SETTINGS_TEMP_FILE).exists());
    }

    #[test]
    fn missing_corrupt_and_invalid_settings_fall_back_to_defaults() {
        let root = temp_root("settings-fallback");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");

        assert_eq!(
            folder.load_settings().expect("berkas hilang"),
            Settings::default()
        );

        for text in [
            "{bukan json",
            r#"{"schema_version":2,"label":"x","font":null}"#,
            r#"{"schema_version":1,"label":7,"font":null}"#,
            r#"{"schema_version":1,"label":"x","font":"../rahasia.ttf"}"#,
        ] {
            fs::write(root.join(SETTINGS_FILE), text).expect("settings uji");
            assert_eq!(
                folder.load_settings().expect("settings dimuat"),
                Settings::default()
            );
        }
    }

    #[test]
    fn deleting_the_data_folder_restores_default_settings() {
        let root = temp_root("settings-delete");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        let mut settings = Settings::default();
        settings.set_label("Sesi lama");
        folder.save_settings(&settings).expect("settings disimpan");

        fs::remove_dir_all(&root).expect("data folder dihapus");
        let recreated = DataFolder::at(root).expect("data folder dibuat ulang");

        assert_eq!(
            recreated.load_settings().expect("settings dimuat"),
            Settings::default()
        );
    }

    #[test]
    fn font_import_validates_copies_and_lists_the_font() {
        let root = temp_root("font-import");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        let source = root.join("source.ttf");
        fs::write(
            &source,
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
        )
        .expect("font sumber");

        let relative = folder.import_font(&source).expect("font diimpor");

        assert_eq!(relative, "fonts/source.ttf");
        assert_eq!(folder.fonts().expect("daftar font"), vec![relative.clone()]);
        assert_eq!(
            folder.read_font(&relative).expect("font disalin"),
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")
        );
        assert_eq!(
            font_family(&folder.read_font(&relative).expect("font disalin"))
                .expect("keluarga font"),
            "JetBrains Mono"
        );
    }

    #[test]
    fn read_font_rejects_paths_outside_the_fonts_folder() {
        let root = temp_root("font-boundary");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        fs::write(root.join("rahasia.ttf"), b"rahasia").expect("berkas uji");

        for relative in [
            "rahasia.ttf",
            "../rahasia.ttf",
            "fonts/../rahasia.ttf",
            "fonts/sub/a.ttf",
            "fonts/a.txt",
            r"C:\Windows\Fonts\a.ttf",
        ] {
            let error = folder.read_font(relative).expect_err(relative);
            assert!(error.to_string().contains("folder fonts"), "{relative}");
        }
    }

    #[test]
    fn invalid_font_import_reports_an_error_without_copying() {
        let root = temp_root("font-invalid");
        let folder = DataFolder::at(root.clone()).expect("data folder dibuat");
        let source = root.join("rusak.ttf");
        fs::write(&source, b"bukan font").expect("font sumber");

        let error = folder.import_font(&source).expect_err("font harus ditolak");

        assert_eq!(error.to_string(), "berkas font tidak valid");
        assert!(folder.fonts().expect("daftar font").is_empty());
        assert!(!root.join("fonts").join("rusak.ttf").exists());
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
