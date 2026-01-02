//! RAM Filesystem implementation.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A file in the RAM filesystem
#[derive(Clone)]
pub struct File {
    pub content: Vec<u8>,
}

/// A directory in the RAM filesystem
#[derive(Clone)]
pub struct Directory {
    pub files: BTreeMap<String, File>,
    pub subdirs: BTreeMap<String, Directory>,
}

impl Directory {
    pub fn new() -> Self {
        Self {
            files: BTreeMap::new(),
            subdirs: BTreeMap::new(),
        }
    }
}

impl Default for Directory {
    fn default() -> Self {
        Self::new()
    }
}

/// RAM Filesystem
pub struct RamFs {
    root: Directory,
}

impl RamFs {
    /// Create a new empty filesystem
    pub fn new() -> Self {
        Self {
            root: Directory::new(),
        }
    }

    /// Create a file at the given path
    pub fn create_file(&mut self, path: &str, content: &[u8]) {
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        if parts.is_empty() {
            return;
        }

        let filename = parts[parts.len() - 1];
        let dir_parts = &parts[..parts.len() - 1];

        // Navigate/create directories
        let mut current = &mut self.root;
        for part in dir_parts {
            if !current.subdirs.contains_key(*part) {
                current.subdirs.insert(String::from(*part), Directory::new());
            }
            current = current.subdirs.get_mut(*part).unwrap();
        }

        // Create file
        current.files.insert(
            String::from(filename),
            File {
                content: content.to_vec(),
            },
        );
    }

    /// Read a file at the given path
    pub fn read_file(&self, path: &str) -> Option<&[u8]> {
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        if parts.is_empty() {
            return None;
        }

        let filename = parts[parts.len() - 1];
        let dir_parts = &parts[..parts.len() - 1];

        // Navigate directories
        let mut current = &self.root;
        for part in dir_parts {
            current = current.subdirs.get(*part)?;
        }

        // Get file
        current.files.get(filename).map(|f| f.content.as_slice())
    }

    /// List files and directories in a path
    pub fn list_dir(&self, path: &str) -> Vec<String> {
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();

        // Navigate to directory
        let mut current = &self.root;
        for part in &parts {
            if let Some(dir) = current.subdirs.get(*part) {
                current = dir;
            } else {
                return Vec::new();
            }
        }

        // Collect entries
        let mut entries = Vec::new();
        for name in current.subdirs.keys() {
            entries.push(format!("{}/", name));
        }
        for name in current.files.keys() {
            entries.push(name.clone());
        }
        entries
    }

    /// Write to a file (update content)
    pub fn write_file(&mut self, path: &str, content: &[u8]) -> bool {
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        if parts.is_empty() {
            return false;
        }

        let filename = parts[parts.len() - 1];
        let dir_parts = &parts[..parts.len() - 1];

        // Navigate directories
        let mut current = &mut self.root;
        for part in dir_parts {
            if let Some(dir) = current.subdirs.get_mut(*part) {
                current = dir;
            } else {
                return false;
            }
        }

        // Update or create file
        if let Some(file) = current.files.get_mut(filename) {
            file.content = content.to_vec();
            true
        } else {
            current.files.insert(
                String::from(filename),
                File {
                    content: content.to_vec(),
                },
            );
            true
        }
    }
}

impl Default for RamFs {
    fn default() -> Self {
        Self::new()
    }
}
