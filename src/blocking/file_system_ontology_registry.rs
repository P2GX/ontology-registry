use crate::RegistryKey;
use crate::enums::{FileType, Version};
use crate::error::OntologyRegistryError;
use crate::traits::{OntologyMetadataProviding, OntologyProviding, OntologyRegistration};
use crate::version_detection::{VERSION_HEADER_BYTES, detect_version, sanitize_version};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, process};

/// Version label used for a `Latest` download whose version could be determined neither from
/// the metadata provider nor from the file itself.
pub const UNVERSIONED_LABEL: &str = "unversioned";

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
/// A registry implementation that manages ontologies as files on the local filesystem.
///
/// This registry acts as a local cache/storage layer. When an ontology is registered,
/// it is fetched from the configured `OntologyProvider` and saved to the `registry_path`.
///
/// # Features
///
/// * **Thread Safety:** Registration is guarded by a mutex to prevent race conditions when
///   multiple threads attempt to download/write the same ontology simultaneously.
/// * **Atomic Writes:** Files are streamed to a temporary location first and then renamed.
///   This ensures that the registry never contains partially written or corrupted ontology files.
/// * **Version Resolution:** `Version::Latest` is resolved with the `OntologyMetadataProvider`
///   when it knows the version, and otherwise from the version recorded inside the downloaded
///   file (`data-version`, `owl:versionIRI`, ...), so ontologies the metadata provider has no
///   version for can still be registered.
///
/// # Type Parameters
///
/// * `MDP`: **OntologyMetadataProvider** - Used to resolve version information (e.g., determining what "Latest" maps to).
/// * `OP`: **OntologyProvider** - Used to fetch the actual ontology content (bytes) from a remote or external source.
pub struct FileSystemOntologyRegistry<MDP, OP> {
    /// The root directory where ontology files will be stored.
    registry_path: PathBuf,
    /// The provider used to fetch ontology data during registration.
    ontology_provider: OP,
    /// The provider used to resolve ontology metadata (versions).
    metadata_provider: MDP,
    /// A lock used to ensure thread-safe file writing operations.
    write_lock: Mutex<()>,
}

impl<MDP, OP> FileSystemOntologyRegistry<MDP, OP> {
    fn create_temp_dir(&self) -> Result<PathBuf, OntologyRegistryError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);

        let pid = process::id();
        let counter = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir_name = format!("tmp_{}_{}_{}", timestamp, pid, counter);
        let tmp_dir = self.registry_path.join(dir_name);
        fs::create_dir_all(&tmp_dir).map_err(|err| OntologyRegistryError::NoRegistry {
            reason: err.to_string(),
        })?;

        Ok(tmp_dir)
    }

    fn path_for(&self, ontology_id: &str, version: &str, file_type: FileType) -> PathBuf {
        let key = RegistryKey::new(
            ontology_id,
            Version::Declared(version.to_string()),
            file_type,
        );
        self.registry_path.join(key.as_file_name())
    }

    /// Hidden file recording that the release the metadata provider calls `version` was
    /// stored under a different label (the version found inside the file).
    fn alias_path(&self, ontology_id: &str, version: &str, file_type: FileType) -> PathBuf {
        let key = RegistryKey::new(
            ontology_id,
            Version::Declared(version.to_string()),
            file_type,
        );
        self.registry_path
            .join(format!(".{}.alias", key.as_file_name()))
    }

    /// The cached file for `version`, directly or through an alias.
    fn cached_file_for(
        &self,
        ontology_id: &str,
        version: &str,
        file_type: FileType,
    ) -> Option<PathBuf> {
        let direct = self.path_for(ontology_id, version, file_type);
        if direct.exists() {
            return Some(direct);
        }
        let label = fs::read_to_string(self.alias_path(ontology_id, version, file_type)).ok()?;
        Some(self.path_for(ontology_id, label.trim(), file_type)).filter(|p| p.exists())
    }

    /// The most recently written cached file for this ontology and file type, if any.
    fn newest_cached(&self, ontology_id: &str, file_type: FileType) -> Option<PathBuf> {
        fs::read_dir(&self.registry_path)
            .ok()?
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = path.file_name()?.to_str()?;
                if name.starts_with('.') || !path.is_file() {
                    return None;
                }
                let key = RegistryKey::from_file_name(name).ok()?;
                if key.ontology_id() != ontology_id || key.file_type() != file_type {
                    return None;
                }
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, path))
            })
            .max_by_key(|(modified, _)| *modified)
            .map(|(_, path)| path)
    }
}

fn open_registered(path: &Path) -> Result<File, OntologyRegistryError> {
    File::open(path).map_err(|e| OntologyRegistryError::UnableToRegister {
        reason: format!("Unable to open file '{}': {}", path.display(), e),
    })
}

fn read_header(path: &Path) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    File::open(path)
        .ok()?
        .take(VERSION_HEADER_BYTES as u64)
        .read_to_end(&mut buf)
        .ok()?;
    Some(buf)
}

impl<MDP: OntologyMetadataProviding, OP: OntologyProviding> FileSystemOntologyRegistry<MDP, OP> {
    /// Creates a new `FileSystemOntologyRegistry`.
    ///
    /// # Arguments
    ///
    /// * `registry_path` - The directory path where ontologies will be saved.
    /// * `metadata_provider` - The service to query for ontology version metadata.
    /// * `ontology_provider` - The service to download ontology content from.
    pub fn new(registry_path: PathBuf, metadata_provider: MDP, ontology_provider: OP) -> Self {
        FileSystemOntologyRegistry {
            registry_path,
            metadata_provider,
            ontology_provider,
            write_lock: Mutex::new(()),
        }
    }

    /// The latest version according to the metadata provider, normalised to a file-name-safe
    /// label. `None` if the provider fails or reports no usable version.
    fn latest_version_hint(&self, ontology_id: &str) -> Option<String> {
        self.metadata_provider
            .provide_metadata(ontology_id)
            .ok()
            .and_then(|metadata| sanitize_version(&metadata.version))
    }

    /// Path of an already registered file for `registry_key`, if there is one.
    ///
    /// For `Version::Latest` this is the file for the version the metadata provider reports;
    /// if the provider cannot be reached or reports no version, or that file is not cached
    /// (e.g. because it was registered under the version found inside the file), the most
    /// recently registered file of this ontology and file type is used.
    fn resolve_existing(&self, registry_key: &RegistryKey) -> Option<PathBuf> {
        let (id, file_type) = (registry_key.ontology_id(), registry_key.file_type());
        match registry_key.version() {
            Version::Declared(v) => Some(self.path_for(id, v, file_type)).filter(|p| p.exists()),
            Version::Latest => self
                .latest_version_hint(id)
                .and_then(|v| self.cached_file_for(id, &v, file_type))
                .or_else(|| self.newest_cached(id, file_type)),
        }
    }

    /// Streams one download attempt into `temp_path`.
    fn download_to(
        &self,
        ontology_id: &str,
        file_name: &str,
        version: &Version,
        temp_path: &Path,
    ) -> Result<(), OntologyRegistryError> {
        let mut reader =
            self.ontology_provider
                .provide_ontology(ontology_id, file_name, version)?;
        let mut temp_file =
            File::create(temp_path).map_err(|err| OntologyRegistryError::UnableToRegister {
                reason: format!(
                    "Unable to create temporary file '{}': {}",
                    temp_path.display(),
                    err
                ),
            })?;
        io::copy(&mut reader, &mut temp_file).map_err(|err| {
            OntologyRegistryError::UnableToRegister {
                reason: format!("Download of '{file_name}' ({version}) was interrupted: {err}"),
            }
        })?;
        temp_file
            .sync_all()
            .map_err(|err| OntologyRegistryError::UnableToRegister {
                reason: err.to_string(),
            })
    }

    fn register_inner(
        &self,
        registry_key: &RegistryKey,
        temp_path: &Path,
    ) -> Result<File, OntologyRegistryError> {
        let ontology_id = registry_key.ontology_id();
        let file_type = registry_key.file_type();
        let file_name = format!("{}{}", ontology_id, file_type.as_file_ending());

        let hint = match registry_key.version() {
            Version::Declared(v) => Some(v.clone()),
            Version::Latest => self.latest_version_hint(ontology_id),
        };

        if let Some(v) = &hint {
            let cached = match registry_key.version() {
                Version::Latest => self.cached_file_for(ontology_id, v, file_type),
                Version::Declared(_) => Some(self.path_for(ontology_id, v, file_type)),
            };
            if let Some(cached) = cached.filter(|p| p.exists()) {
                return open_registered(&cached);
            }
        }

        // Declared: only that release. Latest: the exact release the metadata provider
        // names (so the label is certain), then whatever is currently published.
        let mut attempts = Vec::new();
        if let Some(v) = &hint {
            attempts.push(Version::Declared(v.clone()));
        }
        if registry_key.version() == &Version::Latest {
            attempts.push(Version::Latest);
        }

        let mut errors = Vec::new();
        let mut downloaded = None;
        for attempt in attempts {
            match self.download_to(ontology_id, &file_name, &attempt, temp_path) {
                Ok(()) => {
                    downloaded = Some(attempt);
                    break;
                }
                Err(err) => errors.push(err.to_string()),
            }
        }
        let Some(downloaded) = downloaded else {
            // Offline or upstream outage: an earlier copy is better than nothing.
            if registry_key.version() == &Version::Latest
                && let Some(path) = self.newest_cached(ontology_id, file_type)
            {
                return open_registered(&path);
            }
            return Err(OntologyRegistryError::ProvidingOntology {
                reason: errors.join(" | "),
            });
        };

        let label = match downloaded {
            Version::Declared(v) => v,
            Version::Latest => {
                let detected = read_header(temp_path).and_then(|header| detect_version(&header));
                if let (Some(found), Some(v)) = (&detected, &hint)
                    && found != v
                {
                    // Remember where the metadata provider's "latest" went, so the next
                    // register/get finds it without downloading again.
                    let _ = fs::write(self.alias_path(ontology_id, v, file_type), found);
                }
                detected
                    .or(hint)
                    .unwrap_or_else(|| UNVERSIONED_LABEL.to_string())
            }
        };
        let out_path = self.path_for(ontology_id, &label, file_type);

        let _guard = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());

        if out_path.exists() && label != UNVERSIONED_LABEL {
            return open_registered(&out_path);
        }

        fs::rename(temp_path, &out_path).map_err(|err| {
            OntologyRegistryError::UnableToRegister {
                reason: format!(
                    "Unable to rename temporary file '{}'. Error: {}",
                    temp_path.display(),
                    err
                ),
            }
        })?;

        open_registered(&out_path)
    }
}

impl<MDP: OntologyMetadataProviding, OP: OntologyProviding> OntologyRegistration
    for FileSystemOntologyRegistry<MDP, OP>
{
    /// Registers an ontology by downloading it and saving it to the local filesystem.
    ///
    /// # Behavior
    ///
    /// 1.  For `Version::Latest`, asks the metadata provider for the current version. If that
    ///     version is already cached, the cached file is returned without any download.
    /// 2.  Downloads the file: a declared version from its release location; `Latest` first
    ///     from the release the metadata provider names, then from the ontology's current
    ///     (unversioned) location.
    /// 3.  A `Latest` download from the current location is stored under the version found
    ///     inside the file, falling back to the metadata provider's version.
    /// 4.  **Atomic Write:** Streams content to a temporary file, then renames it to the final
    ///     destination. This prevents other threads/processes from reading incomplete files.
    ///
    /// If every download attempt for `Latest` fails (e.g. offline), the most recently
    /// registered copy of the ontology is returned when there is one.
    ///
    /// # Errors
    ///
    /// Returns `OntologyRegistryError` if:
    /// * The registry directory cannot be created.
    /// * The ontology provider fails to return data for every attempted location.
    /// * File I/O operations (creation, writing, renaming) fail.
    fn register(&self, registry_key: RegistryKey) -> Result<File, OntologyRegistryError> {
        if !self.registry_path.exists() {
            fs::create_dir_all(&self.registry_path).map_err(|err| {
                OntologyRegistryError::NoRegistry {
                    reason: err.to_string(),
                }
            })?;
        }

        let temp_dir = self.create_temp_dir()?;
        let temp_path = temp_dir.join(format!("{}.tmp", registry_key.as_file_name()));
        let result = self.register_inner(&registry_key, &temp_path);
        let _ = fs::remove_dir_all(&temp_dir);
        result
    }

    /// Removes an ontology from the local filesystem registry.
    ///
    /// For `Version::Latest` the file removed is the one [`OntologyRegistration::get`] would
    /// return. Removing an ontology that is not registered is not an error.
    /// This operation is thread-safe regarding the `write_lock`.
    fn unregister(&self, registry_key: RegistryKey) -> Result<(), OntologyRegistryError> {
        let Some(file_path) = self.resolve_existing(&registry_key) else {
            return Ok(());
        };

        let _guard = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());

        if file_path.exists() {
            fs::remove_file(&file_path).map_err(|err| {
                OntologyRegistryError::UnableToUnregister {
                    reason: format!("Unable to remove '{}': {}", file_path.display(), err),
                }
            })?;
        }

        Ok(())
    }

    /// Retrieves a previously registered ontology.
    ///
    /// For `Version::Latest`, returns the file for the version the metadata provider reports;
    /// if that is unknown or not cached, the most recently registered copy of the ontology in
    /// that file type. Returns `None` if nothing suitable is registered.
    fn get(&self, registry_key: RegistryKey) -> Option<File> {
        File::open(self.resolve_existing(&registry_key)?).ok()
    }

    /// Lists all files currently stored in the registry directory.
    ///
    /// Returns a vector of strings representing the absolute paths of the files.
    fn list(&self) -> Result<Vec<RegistryKey>, OntologyRegistryError> {
        let mut files = Vec::new();

        if let Ok(entries) = fs::read_dir(self.registry_path.clone()) {
            for entry in entries.flatten() {
                let path = entry.path();

                if path.is_file()
                    && let Some(file_name) = path.file_name()
                    && let Some(file_name_str) = file_name.to_str()
                    // Ignoring hidden files
                    && !file_name_str.starts_with('.')
                {
                    files.push(RegistryKey::from_file_name(file_name_str)?);
                }
            }
        }

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileType;
    use crate::ontology_metadata::OntologyMetadata;
    use std::collections::HashMap;
    use std::io::Cursor;
    use std::sync::Arc;
    use tempfile::tempdir;

    #[derive(Clone, Debug)]
    struct MockMetadataProvider {
        data: HashMap<String, String>,
    }

    impl MockMetadataProvider {
        fn new() -> Self {
            Self {
                data: HashMap::new(),
            }
        }
        fn with_version(mut self, id: &str, version: &str) -> Self {
            self.data.insert(id.to_string(), version.to_string());
            self
        }
    }

    impl OntologyMetadataProviding for MockMetadataProvider {
        fn provide_metadata(
            &self,
            ontology_id: &str,
        ) -> Result<OntologyMetadata, OntologyRegistryError> {
            match self.data.get(ontology_id) {
                Some(v) => Ok(OntologyMetadata {
                    ontology_id: "".to_string(),
                    version: v.clone(),
                    json_file_location: None,
                    owl_file_location: None,
                    obo_file_location: None,
                    title: None,
                }),
                None => Err(OntologyRegistryError::UnableToRegister {
                    reason: "Metadata not found".into(),
                }),
            }
        }
    }

    #[derive(Clone, Debug)]
    struct MockOntologyProvider {
        content: HashMap<String, String>,
    }

    impl MockOntologyProvider {
        fn new() -> Self {
            Self {
                content: HashMap::new(),
            }
        }
        fn with_content(mut self, id: &str, content: &str) -> Self {
            self.content.insert(id.to_string(), content.to_string());
            self
        }
    }

    impl OntologyProviding for MockOntologyProvider {
        fn provide_ontology(
            &self,
            ontology_id: &str,
            _file_name: &str,
            _version: &Version,
        ) -> Result<impl Read, OntologyRegistryError> {
            Ok(Cursor::new(
                self.content
                    .get(ontology_id)
                    .cloned()
                    .ok_or(OntologyRegistryError::UnableToRegister {
                        reason: "Content not found".into(),
                    })?
                    .into_bytes(),
            ))
        }
    }

    #[test]
    fn test_register_declared_version_success() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();

        let content = "<rdf>content</rdf>";
        let metadata_mock = MockMetadataProvider::new();
        let ontology_mock = MockOntologyProvider::new().with_content("my_ontology", content);

        let registry =
            FileSystemOntologyRegistry::new(registry_path.clone(), metadata_mock, ontology_mock);
        let reg_key = RegistryKey::new(
            "my_ontology",
            Version::Declared("1.0".to_string()),
            FileType::Json,
        );
        let result = registry.register(reg_key);

        assert!(result.is_ok());
        let mut file = result.unwrap();
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();

        assert_eq!(content, "<rdf>content</rdf>");
    }

    #[test]
    fn test_register_latest_version_resolution() {
        let temp_dir = tempdir().unwrap();
        let content = "latest_context";
        let metadata_mock = MockMetadataProvider::new().with_version("my_ontology", "2024-05-05");
        let ontology_mock = MockOntologyProvider::new().with_content("my_ontology", content);

        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            metadata_mock,
            ontology_mock,
        );

        let reg_key = RegistryKey::new("my_ontology", Version::Latest, FileType::Json);
        let result = registry.register(reg_key);

        assert!(result.is_ok());
        let mut file = result.unwrap();
        let mut loaded_content = String::new();
        file.read_to_string(&mut loaded_content).unwrap();

        assert_eq!(loaded_content, content);
    }

    #[test]
    fn test_register_skips_existing_file() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();

        let existing_file_path = registry_path.join("test_ont_1.0.rdf");
        fs::write(&existing_file_path, "old_content").unwrap();

        let metadata_mock = MockMetadataProvider::new();
        let ontology_mock = MockOntologyProvider::new().with_content("test_ont", "new_content");

        let registry = FileSystemOntologyRegistry::new(registry_path, metadata_mock, ontology_mock);

        let reg_key = RegistryKey::new(
            "test_ont",
            Version::Declared("1.0".to_string()),
            FileType::Json,
        );
        let result = registry.register(reg_key);

        assert!(result.is_ok());

        let content = fs::read_to_string(existing_file_path).unwrap();
        assert_eq!(content, "old_content");
    }

    #[test]
    fn test_get_existing_ontology() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();
        let target_path = registry_path.join("findme@2024-05-05.json");

        let content = "data";
        fs::write(&target_path, content).unwrap();

        let registry = FileSystemOntologyRegistry::new(
            registry_path,
            MockMetadataProvider::new(),
            MockOntologyProvider::new(),
        );

        let reg_key = RegistryKey::new(
            "findme",
            Version::Declared("2024-05-05".to_string()),
            FileType::Json,
        );

        let result = registry.get(reg_key);

        let mut file = result.unwrap();
        let mut loaded_content = String::new();
        file.read_to_string(&mut loaded_content).unwrap();

        assert_eq!(loaded_content, content);
    }

    #[test]
    fn test_get_non_existent_ontology() {
        let temp_dir = tempdir().unwrap();
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new(),
            MockOntologyProvider::new(),
        );
        let reg_key = RegistryKey::new(
            "missing",
            Version::Declared("9.9".to_string()),
            FileType::Obo,
        );
        let result = registry.get(reg_key);

        assert!(result.is_none());
    }

    #[test]
    fn test_unregister_removes_file() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();
        let target_path = registry_path.join("todelete@2024-05-05.json");
        fs::write(&target_path, "delete_me").unwrap();

        let registry = FileSystemOntologyRegistry::new(
            registry_path,
            MockMetadataProvider::new(),
            MockOntologyProvider::new(),
        );

        assert!(target_path.exists());

        let reg_key = RegistryKey::new(
            "todelete",
            Version::Declared("2024-05-05".to_string()),
            FileType::Json,
        );

        registry.unregister(reg_key).unwrap();

        assert!(!target_path.exists());
    }

    #[test]
    fn test_list_files() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();

        fs::write(registry_path.join("A@1.0.json"), "").unwrap();
        fs::write(registry_path.join("B@2.0.obo"), "").unwrap();
        fs::create_dir(registry_path.join("subdir")).unwrap();

        let registry = FileSystemOntologyRegistry::new(
            registry_path,
            MockMetadataProvider::new(),
            MockOntologyProvider::new(),
        );

        let files = registry.list().unwrap();

        assert_eq!(files.len(), 2);
        assert!(
            files.iter().any(|f| *f
                == RegistryKey::new("A", Version::Declared("1.0".to_string()), FileType::Json))
        );
        assert!(
            files.iter().any(|f| *f
                == RegistryKey::new("B", Version::Declared("2.0".to_string()), FileType::Obo))
        );
    }

    #[test]
    fn test_list_files_ignore_hidden_files() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();

        fs::write(registry_path.join("A@1.0.json"), "").unwrap();
        fs::write(registry_path.join(".DS_Store"), "").unwrap();

        let registry = FileSystemOntologyRegistry::new(
            registry_path,
            MockMetadataProvider::new(),
            MockOntologyProvider::new(),
        );

        let files = registry.list().unwrap();

        assert_eq!(files.len(), 1);
        assert!(
            files.iter().any(|f| *f
                == RegistryKey::new("A", Version::Declared("1.0".to_string()), FileType::Json))
        );
    }

    #[test]
    fn test_concurrency_locks() {
        let temp_dir = tempdir().unwrap();
        let registry_path = temp_dir.path().to_path_buf();

        let metadata = MockMetadataProvider::new();
        let ontology = MockOntologyProvider::new().with_content("shared", "content");

        let registry = Arc::new(FileSystemOntologyRegistry::new(
            registry_path,
            metadata,
            ontology,
        ));

        let mut handles = vec![];

        for _ in 0..5 {
            let reg_clone = registry.clone();
            handles.push(std::thread::spawn(move || {
                let reg_key = RegistryKey::new(
                    "shared",
                    Version::Declared("1.0".to_string()),
                    FileType::Json,
                );
                reg_clone.register(reg_key).map(|_| ())
            }));
        }

        for handle in handles {
            let res = handle.join().unwrap();
            assert!(res.is_ok());
        }
    }

    /// Serves `latest` for `Version::Latest` and `declared[v]` for `Version::Declared(v)`.
    #[derive(Clone, Debug, Default)]
    struct VersionAwareProvider {
        latest: Option<String>,
        declared: HashMap<String, String>,
    }

    impl OntologyProviding for VersionAwareProvider {
        fn provide_ontology(
            &self,
            _ontology_id: &str,
            _file_name: &str,
            version: &Version,
        ) -> Result<impl Read, OntologyRegistryError> {
            let content = match version {
                Version::Latest => self.latest.clone(),
                Version::Declared(v) => self.declared.get(v).cloned(),
            };
            content.map(|c| Cursor::new(c.into_bytes())).ok_or(
                OntologyRegistryError::ProvidingOntology {
                    reason: format!("no file for {version}"),
                },
            )
        }
    }

    fn read_file(mut f: File) -> String {
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn test_latest_without_metadata_uses_version_from_file() {
        let temp_dir = tempdir().unwrap();
        let content = "format-version: 1.2\ndata-version: releases/2025-02-03\n";
        let provider = VersionAwareProvider {
            latest: Some(content.to_string()),
            ..Default::default()
        };
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new(),
            provider,
        );

        let key = RegistryKey::new("nomen", Version::Latest, FileType::Obo);
        assert_eq!(read_file(registry.register(key.clone()).unwrap()), content);
        assert!(temp_dir.path().join("nomen@2025-02-03.obo").exists());
        assert_eq!(read_file(registry.get(key).unwrap()), content);
        assert_eq!(
            registry.list().unwrap().len(),
            1,
            "temp files must be cleaned up"
        );
    }

    #[test]
    fn test_latest_prefers_exact_release_named_by_metadata() {
        let temp_dir = tempdir().unwrap();
        let provider = VersionAwareProvider {
            latest: Some("current".to_string()),
            declared: HashMap::from([("2024-05-05".to_string(), "release".to_string())]),
        };
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new().with_version("hp", "2024-05-05"),
            provider,
        );

        let key = RegistryKey::new("hp", Version::Latest, FileType::Owl);
        assert_eq!(read_file(registry.register(key).unwrap()), "release");
        assert!(temp_dir.path().join("hp@2024-05-05.owl").exists());
    }

    #[test]
    fn test_latest_falls_back_to_current_file_when_release_missing() {
        let temp_dir = tempdir().unwrap();
        let content = r#"<owl:versionIRI rdf:resource="http://purl.obolibrary.org/obo/cob/releases/2025-12-15/cob.owl"/>"#;
        let provider = VersionAwareProvider {
            latest: Some(content.to_string()),
            ..Default::default()
        };
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            // metadata lags behind what is published
            MockMetadataProvider::new().with_version("cob", "2025-01-01"),
            provider,
        );

        let key = RegistryKey::new("cob", Version::Latest, FileType::Owl);
        assert_eq!(read_file(registry.register(key.clone()).unwrap()), content);
        assert!(temp_dir.path().join("cob@2025-12-15.owl").exists());
        assert!(registry.get(key).is_some());
    }

    #[test]
    fn test_metadata_version_is_sanitized() {
        let temp_dir = tempdir().unwrap();
        let provider = VersionAwareProvider {
            declared: HashMap::from([("0.5.8".to_string(), "bmont".to_string())]),
            ..Default::default()
        };
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new().with_version("bmont", "Version Release: 0.5.8"),
            provider,
        );

        let key = RegistryKey::new("bmont", Version::Latest, FileType::Owl);
        registry.register(key).unwrap();
        assert!(temp_dir.path().join("bmont@0.5.8.owl").exists());
    }

    #[test]
    fn test_latest_without_any_version_is_unversioned() {
        let temp_dir = tempdir().unwrap();
        let provider = VersionAwareProvider {
            latest: Some("<rdf:RDF/>".to_string()),
            ..Default::default()
        };
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new(),
            provider,
        );

        let key = RegistryKey::new("x", Version::Latest, FileType::Owl);
        registry.register(key.clone()).unwrap();
        assert!(
            temp_dir
                .path()
                .join(format!("x@{UNVERSIONED_LABEL}.owl"))
                .exists()
        );
        registry.unregister(key).unwrap();
        assert!(registry.list().unwrap().is_empty());
    }

    #[test]
    fn test_latest_uses_cached_copy_when_download_fails() {
        let temp_dir = tempdir().unwrap();
        fs::write(temp_dir.path().join("go@2024-01-01.obo"), "cached").unwrap();
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new(),
            VersionAwareProvider::default(),
        );

        let key = RegistryKey::new("go", Version::Latest, FileType::Obo);
        assert_eq!(read_file(registry.register(key.clone()).unwrap()), "cached");
        assert_eq!(read_file(registry.get(key).unwrap()), "cached");
    }

    #[test]
    fn test_declared_version_failure_is_an_error() {
        let temp_dir = tempdir().unwrap();
        fs::write(temp_dir.path().join("go@2024-01-01.obo"), "cached").unwrap();
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new(),
            VersionAwareProvider::default(),
        );

        let key = RegistryKey::new("go", Version::from("2025-01-01"), FileType::Obo);
        assert!(registry.register(key).is_err());
        assert_eq!(registry.list().unwrap().len(), 1);
    }

    #[test]
    fn test_relabelled_latest_is_found_again_without_download() {
        let temp_dir = tempdir().unwrap();
        let content = r#"<owl:versionIRI rdf:resource="http://purl.obolibrary.org/obo/cob/releases/2025-12-15/cob.owl"/>"#;
        let registry = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new().with_version("cob", "2025-01-01"),
            VersionAwareProvider {
                latest: Some(content.to_string()),
                ..Default::default()
            },
        );
        let key = RegistryKey::new("cob", Version::Latest, FileType::Owl);
        registry.register(key.clone()).unwrap();

        // Same metadata, but the upstream file is gone: must be served from the cache via the alias.
        let offline = FileSystemOntologyRegistry::new(
            temp_dir.path().to_path_buf(),
            MockMetadataProvider::new().with_version("cob", "2025-01-01"),
            VersionAwareProvider::default(),
        );
        assert_eq!(read_file(offline.register(key.clone()).unwrap()), content);
        assert_eq!(read_file(offline.get(key.clone()).unwrap()), content);
        assert_eq!(
            offline.list().unwrap().len(),
            1,
            "alias files are not listed"
        );
        offline.unregister(key).unwrap();
        assert!(offline.list().unwrap().is_empty());
    }
}
