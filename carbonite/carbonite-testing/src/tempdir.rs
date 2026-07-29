// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Utilities to create a fake Android tree to be used in unit tests.
//!
//! May panic if an IO error is encountered. Because this crate is only to be used in unit tests,
//! panics is a better choice than returning Results to test code that would realistically only call
//! .unwrap() anyway.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};

fn hash<P: AsRef<Path>>(path: P) -> [u8; 8] {
    let mut hasher = DefaultHasher::new();
    path.as_ref().hash(&mut hasher);
    let h = hasher.finish();
    h.to_be_bytes()
}

/// A builder to create a temporary file system for testing.
pub struct TemporaryFileSystemBuilder {
    root: PathBuf,
    files: HashMap<String, Vec<u8>>,
    zip_files: HashMap<String, Vec<(PathBuf, Vec<u8>)>>,
    git_repos: HashSet<String>,
}

impl TemporaryFileSystemBuilder {
    /// Creates a new builder with the given root directory.
    pub fn new<P: AsRef<Path>>(root: P) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
            files: HashMap::new(),
            zip_files: HashMap::new(),
            git_repos: HashSet::new(),
        }
    }

    /// Adds a file to be created. The path is relative to the root. The contents of the file will
    /// be set to a unique hash.
    pub fn file<P: AsRef<Path>>(self, path: P) -> Self {
        self.file_with_contents(&path, &hash(&path))
    }

    /// Adds a file to be created. The path is relative to the root.
    pub fn file_with_contents<P: AsRef<Path>>(mut self, path: P, contents: &[u8]) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        self.files.insert(path_str, contents.to_vec());
        self
    }

    /// Adds a zip file to be created. The path is relative to the root.
    pub fn zip_file<P: AsRef<Path>>(mut self, path: P, contents: &[(P, &[u8])]) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        let zip_contents =
            contents.iter().map(|(p, data)| (p.as_ref().to_path_buf(), data.to_vec())).collect();
        self.zip_files.insert(path_str, zip_contents);
        self
    }

    /// Creates a git repository at the directory relative to the path.
    pub fn git_repo<P: AsRef<Path>>(mut self, path: P) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        self.git_repos.insert(path_str);
        self
    }

    /// Build the temporary file system, creating all added files and their parent directories.
    /// Returns the path to the root directory.
    pub fn build(self) -> TemporaryFileSystem {
        self.build_internal()
            .unwrap_or_else(|e| panic!("failed to create temporary file system: {}", e))
    }

    fn build_internal(self) -> std::io::Result<TemporaryFileSystem> {
        for (path_str, contents) in &self.files {
            let file_path = self.root.join(path_str);
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(file_path, contents)?;
        }

        let mut files = self.files;

        for (path_str, zip_contents) in &self.zip_files {
            let mut zip_buf = std::io::Cursor::new(Vec::new());
            {
                let mut zip = zip::ZipWriter::new(&mut zip_buf);
                let options = zip::write::FileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored);
                for (inner_path, data) in zip_contents {
                    let inner_path_str =
                        inner_path.to_str().expect("inner path must be valid UTF-8");
                    zip.start_file(inner_path_str, options)?;
                    zip.write_all(data)?;
                }
                zip.finish()?;
            }
            let zip_data = zip_buf.into_inner();

            let file_path = self.root.join(path_str);
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&file_path, &zip_data)?;

            files.insert(path_str.clone(), zip_data);
        }

        for path_str in &self.git_repos {
            let path_str = self.root.join(path_str);
            git(&path_str, &["init"])?;
            git(&path_str, &["add", "."])?;
            git(&path_str, &["commit", "-m", "Initial commit"])?;
            git(&path_str, &["tag", "goog/main"])?;
        }

        Ok(TemporaryFileSystem { root: self.root, files })
    }
}

fn git(path: &Path, args: &[&str]) -> std::io::Result<()> {
    let status = Command::new("git")
        .arg("-c")
        .arg("init.defaultBranch=main")
        .arg("-c")
        .arg("user.email=test@google.com")
        .arg("-c")
        .arg("user.name=Test")
        .arg("-C")
        .arg(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("git {:?} failed in {:?}", args, path)));
    }
    Ok(())
}

/// A temporary file system used for testing. Can be used to create a mini Android tree. Provides
/// functions to show a diff of the files between when the file system was created and now.
pub struct TemporaryFileSystem {
    root: PathBuf,
    files: HashMap<String, Vec<u8>>,
}

impl TemporaryFileSystem {
    /// Verify that the temporary file system has been changed in the expected way since it was
    /// first created.
    pub fn check_expected(&self, expected: &ExpectedFileSystemDiff) -> Result<(), String> {
        let actual_files: HashMap<String, Diff> = self
            .diff()
            .into_iter()
            .filter(|(_, diff)| !matches!(diff, Diff::NotChanged(_)))
            .collect();
        if actual_files != expected.files {
            let mut errors = Vec::new();

            let actual_keys: HashSet<&String> = actual_files.keys().collect();
            let expected_keys: HashSet<&String> = expected.files.keys().collect();

            // 1. which keys (paths) are only in the actual set
            let mut keys_only_in_actual: Vec<&&String> =
                actual_keys.difference(&expected_keys).collect();
            keys_only_in_actual.sort();
            for key in keys_only_in_actual {
                errors.push(format!("Key only in actual: {}", key));
            }

            // 2. which keys (paths) are only in the expected set
            let mut keys_only_in_expected: Vec<&&String> =
                expected_keys.difference(&actual_keys).collect();
            keys_only_in_expected.sort();
            for key in keys_only_in_expected {
                errors.push(format!("Key only in expected: {}", key));
            }

            // 3 & 4. common keys
            let mut common_keys: Vec<&&String> = actual_keys.intersection(&expected_keys).collect();
            common_keys.sort();

            let variant_name = |diff: &Diff| match diff {
                Diff::NotChanged(_) => "NotChanged",
                Diff::Changed(_) => "Changed",
                Diff::Added(_) => "Added",
                Diff::Removed(_) => "Removed",
            };

            for key in common_keys {
                let actual_val = &actual_files[*key];
                let expected_val = &expected.files[*key];

                if std::mem::discriminant(actual_val) != std::mem::discriminant(expected_val) {
                    // 3. different Diff value type
                    errors.push(format!(
                        "Key '{}' has different Diff value type: actual {}, expected {}",
                        key,
                        variant_name(actual_val),
                        variant_name(expected_val)
                    ));
                } else if actual_val != expected_val {
                    // 4. same type, but different Vec<u8> data
                    errors.push(format!(
                        "Key '{}' has same Diff type ({}) but different data",
                        key,
                        variant_name(actual_val),
                    ));
                }
            }

            return Err(errors.join("\n"));
        }
        Ok(())
    }

    fn diff(&self) -> HashMap<String, Diff> {
        let disk_files = if self.root.exists() {
            list_files_recursive(&self.root, &self.root).expect("failed to list files")
        } else {
            Vec::new()
        };
        let disk_files_set: HashSet<&String> = disk_files.iter().collect();

        let mut diffs = HashMap::new();

        // Check in-memory files
        for (path, mem_content) in &self.files {
            if disk_files_set.contains(path) {
                let file_path = self.root.join(path);
                let disk_content = fs::read(&file_path).unwrap_or_else(|e| {
                    panic!("failed to read file {}: {}", file_path.display(), e)
                });
                if mem_content == &disk_content {
                    diffs.insert(path.clone(), Diff::NotChanged(mem_content.clone()));
                } else {
                    diffs.insert(path.clone(), Diff::Changed(disk_content));
                }
            } else {
                diffs.insert(path.clone(), Diff::Removed(mem_content.clone()));
            }
        }

        // Check disk files for additions
        for path in &disk_files {
            if !self.files.contains_key(path) {
                let file_path = self.root.join(path);
                let disk_content = fs::read(&file_path).unwrap_or_else(|e| {
                    panic!("failed to read file {}: {}", file_path.display(), e)
                });
                diffs.insert(path.clone(), Diff::Added(disk_content));
            }
        }

        diffs
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Diff {
    NotChanged(Vec<u8>),
    Changed(Vec<u8>),
    Added(Vec<u8>),
    Removed(Vec<u8>),
}

/// A builder to create a set of expected changes to a TemporaryFileSystem.
pub struct ExpectedFileSystemDiffBuilder {
    files: HashMap<String, Diff>,
}

impl Default for ExpectedFileSystemDiffBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ExpectedFileSystemDiffBuilder {
    /// Create a new ExpectedFileSystemDiffBuilder
    pub fn new() -> Self {
        ExpectedFileSystemDiffBuilder { files: HashMap::new() }
    }

    /// Add an expectation that the given file has been added. The contents of the file will be set
    /// to a unique hash (same as TemporaryFileSystemBuilder.file).
    pub fn added<P: AsRef<Path>>(self, path: P) -> Self {
        self.added_with_contents(&path, &hash(&path))
    }

    /// Add an expectation that the given file has been added.
    pub fn added_with_contents<P: AsRef<Path>>(mut self, path: P, contents: &[u8]) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        self.files.insert(path_str, Diff::Added(contents.to_vec()));
        self
    }

    /// Add an expectation that the given file has been changed and the new file contents are
    /// `contents`.
    pub fn changed<P: AsRef<Path>>(mut self, path: P, contents: &[u8]) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        self.files.insert(path_str, Diff::Changed(contents.to_vec()));
        self
    }

    /// Add an expectation that the given file has been removed. The contents of the file will be
    /// expected to have been a unique hash.
    pub fn removed<P: AsRef<Path>>(self, path: P) -> Self {
        self.removed_with_contents(&path, &hash(&path))
    }

    /// Add an expectation that the given file has been removed.
    pub fn removed_with_contents<P: AsRef<Path>>(mut self, path: P, contents: &[u8]) -> Self {
        let path_str = path.as_ref().to_str().expect("path must be valid UTF-8").to_string();
        self.files.insert(path_str, Diff::Removed(contents.to_vec()));
        self
    }

    /// Build the ExpectedFileSystemDiff
    pub fn build(self) -> ExpectedFileSystemDiff {
        ExpectedFileSystemDiff { files: self.files }
    }
}

/// A set of expected changes to a TemporaryFileSystem. Used in unit tests to verify that a
/// TemporaryFileSystem has been changed in the expected ways after some commands have been run
/// (e.g. `carbonite finalize-module-sdks ...`).
pub struct ExpectedFileSystemDiff {
    files: HashMap<String, Diff>,
}

fn list_files_recursive(dir: &Path, root: &Path) -> std::io::Result<Vec<String>> {
    let mut files = Vec::new();
    list_files_recursive_helper(dir, root, &mut files)?;
    Ok(files)
}

fn list_files_recursive_helper(
    dir: &Path,
    root: &Path,
    files: &mut Vec<String>,
) -> std::io::Result<()> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.file_name() == Some(OsStr::new(".git")) {
                continue;
            }
            if path.is_dir() {
                list_files_recursive_helper(&path, root, files)?;
            } else {
                let relative = path.strip_prefix(root).map_err(std::io::Error::other)?;
                let relative_str = relative
                    .to_str()
                    .ok_or_else(|| std::io::Error::other("Invalid UTF-8 path"))?
                    .to_string();
                files.push(relative_str);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn test_temporary_file_system_builder() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let _ = TemporaryFileSystemBuilder::new(root)
            .file_with_contents("foo.txt", b"hello")
            .file_with_contents("bar/baz.txt", b"world")
            .zip_file("test.zip", &[("file1.txt", b"content1"), ("dir/file2.txt", b"content2")])
            .build();

        assert!(root.exists());
        assert!(root.join("foo.txt").exists());
        assert!(root.join("bar/baz.txt").exists());
        assert!(root.join("test.zip").exists());

        assert_eq!(fs::read_to_string(root.join("foo.txt")).unwrap(), "hello");
        assert_eq!(fs::read_to_string(root.join("bar/baz.txt")).unwrap(), "world");
        let file = fs::File::open(root.join("test.zip")).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        assert_eq!(archive.len(), 2);
        {
            let mut file1 = archive.by_name("file1.txt").unwrap();
            let mut contents1 = String::new();
            file1.read_to_string(&mut contents1).unwrap();
            assert_eq!(contents1, "content1");
        }
        {
            let mut file2 = archive.by_name("dir/file2.txt").unwrap();
            let mut contents2 = String::new();
            file2.read_to_string(&mut contents2).unwrap();
            assert_eq!(contents2, "content2");
        }
    }

    #[test]
    fn test_temporary_file_system_diff() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let fs = TemporaryFileSystemBuilder::new(root)
            .file_with_contents("stable.txt", b"same")
            .file_with_contents("changed.txt", b"before")
            .file_with_contents("removed.txt", b"gone")
            .build();

        fs::write(root.join("changed.txt"), b"after").unwrap();
        fs::remove_file(root.join("removed.txt")).unwrap();
        fs::write(root.join("added.txt"), b"new").unwrap();

        let diffs = fs.diff();

        let expected: HashMap<String, Diff> = [
            ("stable.txt".to_string(), Diff::NotChanged(b"same".to_vec())),
            ("changed.txt".to_string(), Diff::Changed(b"after".to_vec())),
            ("removed.txt".to_string(), Diff::Removed(b"gone".to_vec())),
            ("added.txt".to_string(), Diff::Added(b"new".to_vec())),
        ]
        .into_iter()
        .collect();

        assert_eq!(diffs, expected);
    }

    #[test]
    fn test_check_expected_mismatch() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let fs = TemporaryFileSystemBuilder::new(root).build();

        std::fs::write(root.join("only_in_actual.txt"), b"actual_content").unwrap();
        std::fs::write(root.join("diff_type.txt"), b"contents").unwrap();
        std::fs::write(root.join("diff_data.txt"), b"actual_data").unwrap();

        let expected = ExpectedFileSystemDiffBuilder::new()
            .added_with_contents("only_in_expected.txt", b"expected_content")
            .changed("diff_type.txt", b"changed_content")
            .added_with_contents("diff_data.txt", b"expected_data")
            .build();

        let err = fs.check_expected(&expected).unwrap_err();

        let expected_err_lines = vec![
            "Key only in actual: only_in_actual.txt",
            "Key only in expected: only_in_expected.txt",
            "Key 'diff_data.txt' has same Diff type (Added) but different data",
            "Key 'diff_type.txt' has different Diff value type: actual Added, expected Changed",
        ];

        let actual_err_lines: Vec<&str> = err.split('\n').collect();

        assert_eq!(actual_err_lines, expected_err_lines);
    }
}
