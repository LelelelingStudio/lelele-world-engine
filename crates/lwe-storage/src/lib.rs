//! Local save/load envelope for Lelele World Engine.
//! Copyright (c) 2026 Leleleling Studio. Licensed under Apache-2.0.

use lwe_core::{ComponentRegistry, World, WorldError, WorldSnapshot};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

const FORMAT_VERSION: u32 = 1;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct SaveEnvelope {
    format_version: u32,
    world: WorldSnapshot,
}

#[derive(Debug)]
#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Json(serde_json::Error),
    UnsupportedVersion(u32),
    World(WorldError),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "save I/O error: {e}"),
            Self::Json(e) => write!(f, "save format error: {e}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported save format version: {v}"),
            Self::World(e) => write!(f, "invalid world snapshot: {e}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

impl From<WorldError> for StorageError {
    fn from(e: WorldError) -> Self {
        Self::World(e)
    }
}

fn create_temp_file(path: &Path) -> Result<(std::path::PathBuf, fs::File), StorageError> {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_else(|| "world-save".into());
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temp = path.with_file_name(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            sequence
        ));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(StorageError::Io(error)),
        }
    }
    Err(StorageError::Io(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique temporary save file",
    )))
}

pub fn save_world(world: &World, path: impl AsRef<Path>) -> Result<(), StorageError> {
    let path = path.as_ref();
    let envelope = SaveEnvelope {
        format_version: FORMAT_VERSION,
        world: world.snapshot()?,
    };
    let bytes = serde_json::to_vec_pretty(&envelope)?;
    let (temp, mut file) = create_temp_file(path)?;

    let write_result = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp);
        return Err(StorageError::Io(error));
    }

    // Validate the complete temporary file before replacing the previous save.
    let result = (|| {
        let check: SaveEnvelope = serde_json::from_slice(&fs::read(&temp)?)?;
        if check.format_version != FORMAT_VERSION {
            return Err(StorageError::UnsupportedVersion(check.format_version));
        }
        World::from_snapshot(check.world, &world.component_registry())?;
        fs::rename(&temp, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn load_world(
    path: impl AsRef<Path>,
    registry: &ComponentRegistry,
) -> Result<World, StorageError> {
    let envelope: SaveEnvelope = serde_json::from_slice(&fs::read(path)?)?;
    if envelope.format_version != FORMAT_VERSION {
        return Err(StorageError::UnsupportedVersion(envelope.format_version));
    }
    Ok(World::from_snapshot(envelope.world, registry)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lwe_core::EventRegistry;
    use serde::{Deserialize, Serialize, Serializer};
    use std::{
        path::PathBuf,
        sync::{
            atomic::{AtomicU64, AtomicUsize, Ordering},
            Arc,
        },
    };

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn test_path(label: &str) -> PathBuf {
        let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "lwe-{label}-{}-{sequence}.save",
            std::process::id()
        ))
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Position {
        x: i32,
        y: i32,
    }

    #[derive(Clone)]
    struct FailsOnSecondSerialize(Arc<AtomicUsize>);

    impl Serialize for FailsOnSecondSerialize {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                serializer.serialize_u8(1)
            } else {
                Err(<S::Error as serde::ser::Error>::custom(
                    "intentional test serialization failure",
                ))
            }
        }
    }

    impl<'de> Deserialize<'de> for FailsOnSecondSerialize {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let _ = u8::deserialize(deserializer)?;
            Ok(Self(Arc::new(AtomicUsize::new(0))))
        }
    }

    fn write_envelope(path: &Path, format_version: u32, world: WorldSnapshot) {
        let envelope = SaveEnvelope {
            format_version,
            world,
        };
        fs::write(path, serde_json::to_vec(&envelope).unwrap()).unwrap();
    }

    #[test]
    fn round_trip_world_and_continue_processing_pending_event() {
        let path = test_path("round-trip");
        let mut world = World::new(123);
        world
            .register_component_schema::<Position>("example.position", 1)
            .unwrap();
        world.start().unwrap();
        let entity = world.create_entity().unwrap();
        world
            .attach_component(entity, "example.position", &Position { x: 5, y: 8 })
            .unwrap();
        world.advance(4).unwrap();
        world
            .schedule_event(9, 3, "example.marker", 1, &42_u32)
            .unwrap();
        save_world(&world, &path).unwrap();

        let registry = world.component_registry();
        let mut loaded = load_world(&path, &registry).unwrap();
        assert_eq!(loaded.seed(), 123);
        assert_eq!(loaded.tick(), 4);
        assert_eq!(loaded.entity_count(), 1);
        assert_eq!(loaded.pending_event_count(), 1);
        let position: Position = loaded
            .get_component(entity, "example.position")
            .unwrap()
            .unwrap();
        assert_eq!(position, Position { x: 5, y: 8 });

        loaded.resume().unwrap();
        let mut event_registry = EventRegistry::new();
        event_registry
            .register::<u32, _>("example.marker", 1, |_, value| {
                if value == 42 {
                    Ok(())
                } else {
                    Err(WorldError::EventPayload("unexpected marker value".into()))
                }
            })
            .unwrap();
        let reports = loaded
            .advance_with_events(5, &mut event_registry, 10)
            .unwrap();
        assert_eq!(loaded.tick(), 9);
        assert_eq!(reports[4].processed_sequences, vec![0]);
        assert_eq!(loaded.pending_event_count(), 0);
        save_world(&loaded, &path).unwrap();

        let continued = load_world(&path, &registry).unwrap();
        assert_eq!(continued.tick(), 9);
        assert_eq!(continued.pending_event_count(), 0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn truncated_save_is_rejected() {
        let path = test_path("truncated");
        fs::write(&path, b"{\"format_version\":").unwrap();
        assert!(matches!(
            load_world(&path, &ComponentRegistry::default()),
            Err(StorageError::Json(_))
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn unsupported_save_version_is_rejected() {
        let path = test_path("unsupported");
        let world = World::new(1);
        write_envelope(&path, FORMAT_VERSION + 1, world.snapshot().unwrap());
        assert!(matches!(
            load_world(&path, &ComponentRegistry::default()),
            Err(StorageError::UnsupportedVersion(version)) if version == FORMAT_VERSION + 1
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_snapshot_is_rejected_before_world_is_returned() {
        let path = test_path("invalid-snapshot");
        let mut snapshot = World::new(1).snapshot().unwrap();
        snapshot.next_entity_id = 0;
        write_envelope(&path, FORMAT_VERSION, snapshot);
        assert!(matches!(
            load_world(&path, &ComponentRegistry::default()),
            Err(StorageError::World(WorldError::InvalidSnapshot))
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn failed_snapshot_serialization_preserves_previous_save() {
        let path = test_path("preserve-known-good");
        let previous = World::new(55);
        save_world(&previous, &path).unwrap();
        let previous_bytes = fs::read(&path).unwrap();

        let mut failing = World::new(56);
        failing
            .register_component_schema::<FailsOnSecondSerialize>("example.flaky", 1)
            .unwrap();
        failing.start().unwrap();
        let entity = failing.create_entity().unwrap();
        let component = FailsOnSecondSerialize(Arc::new(AtomicUsize::new(0)));
        failing
            .attach_component(entity, "example.flaky", &component)
            .unwrap();

        let error = save_world(&failing, &path).unwrap_err();
        assert!(
            matches!(&error, StorageError::World(WorldError::ComponentData(_))),
            "unexpected save error: {error}"
        );
        assert_eq!(fs::read(&path).unwrap(), previous_bytes);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn failed_destination_replacement_cleans_temporary_file() {
        let path = test_path("directory-destination");
        fs::create_dir(&path).unwrap();
        let world = World::new(57);
        assert!(matches!(
            save_world(&world, &path),
            Err(StorageError::Io(_))
        ));
        assert!(path.is_dir());

        let file_name = path.file_name().unwrap().to_string_lossy();
        let prefix = format!(".{file_name}.");
        let leftovers = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
            .count();
        assert_eq!(leftovers, 0);
        let _ = fs::remove_dir(path);
    }
}
