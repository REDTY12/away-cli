use std::{
    collections::{BTreeMap, HashMap},
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub(crate) fn read_text(path: &Path, limit: u64) -> io::Result<String> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file, not a link",
        ));
    }
    if meta.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file exceeds size limit",
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file exceeds size limit",
        ));
    }
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is not UTF-8"))
}

struct Directory {
    exact: BTreeMap<OsString, fs::FileType>,
    folded: BTreeMap<String, Option<OsString>>,
}
pub(crate) struct CaseMatch {
    pub path: PathBuf,
    pub mismatch: bool,
    pub is_file: bool,
}
/// A scan-local cache of actual directory names, independent of host case behavior.
pub(crate) struct CaseResolver {
    root: PathBuf,
    directories: HashMap<PathBuf, Directory>,
}
impl CaseResolver {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            directories: HashMap::new(),
        }
    }
    pub fn resolve(&mut self, candidate: &str) -> std::io::Result<Option<CaseMatch>> {
        let mut path = self.root.clone();
        let mut mismatch = false;
        let mut parts = candidate.split('/').filter(|p| !p.is_empty()).peekable();
        let mut is_file = false;
        while let Some(part) = parts.next() {
            let directory = if let Some(directory) = self.directories.get(&path) {
                directory
            } else {
                let directory = read_directory(&path)?;
                self.directories.entry(path.clone()).or_insert(directory)
            };
            let (name, kind) = if let Some(entry) = directory.exact.get_key_value(OsStr::new(part))
            {
                entry
            } else if let Some(Some(name)) = directory.folded.get(&part.to_ascii_lowercase()) {
                mismatch = true;
                let Some(entry) = directory.exact.get_key_value(name) else {
                    return Ok(None);
                };
                entry
            } else {
                return Ok(None);
            };
            if kind.is_symlink() || (parts.peek().is_some() && !kind.is_dir()) {
                return Ok(None);
            }
            is_file = kind.is_file();
            path.push(name);
        }
        Ok(Some(CaseMatch {
            path,
            mismatch,
            is_file,
        }))
    }
}
fn read_directory(path: &Path) -> std::io::Result<Directory> {
    let mut exact = BTreeMap::new();
    let mut folded = BTreeMap::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if let Some(text) = name.to_str() {
            folded
                .entry(text.to_ascii_lowercase())
                .and_modify(|name| *name = None)
                .or_insert(Some(name.clone()));
        }
        exact.insert(name, kind);
    }
    Ok(Directory { exact, folded })
}
