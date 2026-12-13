//! Rebuildable Obsidian index packages. The view ledger is independent of source databases.

mod map;

use std::{collections::BTreeMap, fs, path::Path, time::Duration};

use babata_application::ApplicationError;
use babata_domain::Sha256;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use self::map::{MERMAID_VERSION, PREVIOUS_PROFILES, PROFILE, Plan, invalid, storage};
use crate::paths::DataPaths;

const FILES: [&str; 3] = [
    "index.md",
    "media/project-index-map.mmd",
    "media/project-index-map.png",
];
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS builds (
    id TEXT PRIMARY KEY NOT NULL,
    input_json BLOB NOT NULL,
    index_md BLOB NOT NULL,
    mermaid BLOB NOT NULL,
    png BLOB NOT NULL,
    artifact_hashes BLOB NOT NULL
) STRICT;";

#[derive(Serialize, Deserialize)]
struct Inputs {
    profile: String,
    renderer_version: String,
    plan: Plan,
    notes: BTreeMap<String, String>,
}

type Artifacts = [Vec<u8>; FILES.len()];

#[derive(Debug, Serialize)]
pub struct BuildReceipt {
    id: String,
    profile: String,
    renderer_version: String,
    notes: BTreeMap<String, String>,
    artifacts: BTreeMap<&'static str, String>,
    png_width: u32,
    png_height: u32,
}

pub struct ObsidianIndexStore {
    paths: DataPaths,
    busy_timeout_ms: u64,
}

impl ObsidianIndexStore {
    pub fn new(paths: DataPaths, busy_timeout_ms: u64) -> Self {
        Self {
            paths,
            busy_timeout_ms,
        }
    }

    pub fn build(
        &self,
        project: &Path,
        plan_path: &Path,
        renderer: &Path,
    ) -> Result<BuildReceipt, ApplicationError> {
        let plan: Plan =
            serde_json::from_slice(&fs::read(plan_path).map_err(storage)?).map_err(invalid)?;
        let inputs = Inputs {
            notes: map::inputs(&plan, project)?,
            profile: PROFILE.to_owned(),
            renderer_version: MERMAID_VERSION.to_owned(),
            plan,
        };
        let input_json = serde_json::to_vec(&inputs).map_err(invalid)?;
        let id = Sha256::of_bytes(&input_json).to_string();
        let connection = self.connect(true)?;
        connection.execute_batch(SCHEMA).map_err(storage)?;
        if let Some((receipt, _, _)) = Self::read(&connection, &id)? {
            return Ok(receipt);
        }
        let mermaid = map::source(&inputs.plan);
        let workspace = tempfile::Builder::new()
            .prefix(".render-")
            .tempdir_in(self.paths.root().join("03_views/obsidian-index"))
            .map_err(storage)?;
        let png = map::render(workspace.path(), renderer, &mermaid)?;
        let artifacts = [
            map::index(&inputs.plan, &mermaid),
            mermaid.into_bytes(),
            png,
        ];
        let hashes = serde_json::to_vec(&hash_artifacts(&artifacts)).map_err(invalid)?;
        if map::inputs(&inputs.plan, project)? != inputs.notes {
            return Err(invalid("source notes changed during rendering"));
        }

        // A concurrent build may have committed the same inputs while rendering.
        // Read the winning row so the receipt always describes the stored bytes.
        connection
            .execute(
                "INSERT INTO builds VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(id) DO NOTHING",
                params![
                    id,
                    input_json,
                    artifacts[0],
                    artifacts[1],
                    artifacts[2],
                    hashes
                ],
            )
            .map_err(storage)?;
        Ok(Self::require(&connection, &id)?.0)
    }

    pub fn verify(&self, id: &str, project: &Path) -> Result<BuildReceipt, ApplicationError> {
        let connection = self.connect(false)?;
        let status: String = connection
            .query_row("PRAGMA quick_check", [], |row| row.get(0))
            .map_err(storage)?;
        if status != "ok" {
            return Err(invalid("view ledger failed SQLite quick_check"));
        }
        let (receipt, _, inputs) = Self::require(&connection, id)?;
        if map::inputs(&inputs.plan, project)? != inputs.notes {
            return Err(invalid("source note hashes have changed"));
        }
        Ok(receipt)
    }

    pub fn restore(&self, id: &str, destination: &Path) -> Result<BuildReceipt, ApplicationError> {
        let (receipt, artifacts, _) = Self::require(&self.connect(false)?, id)?;
        let parent = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if destination.symlink_metadata().is_ok() {
            return Err(ApplicationError::Conflict(
                "restore destination already exists".to_owned(),
            ));
        }
        let staging = tempfile::Builder::new()
            .prefix(".obsidian-")
            .tempdir_in(parent)
            .map_err(storage)?;
        fs::create_dir(staging.path().join("media")).map_err(storage)?;
        for (name, bytes) in FILES.into_iter().zip(artifacts) {
            fs::write(staging.path().join(name), bytes).map_err(storage)?;
        }
        fs::rename(staging.path(), destination).map_err(storage)?;
        Ok(receipt)
    }

    fn connect(&self, create: bool) -> Result<Connection, ApplicationError> {
        let root = self.paths.root().canonicalize().map_err(storage)?;
        let views = root.join("03_views");
        if views.canonicalize().map_err(storage)? != views {
            return Err(invalid("views escaped the data root"));
        }
        let directory = views.join("obsidian-index");
        if create {
            fs::create_dir_all(&directory).map_err(storage)?;
        }
        if directory.canonicalize().map_err(storage)? != directory {
            return Err(invalid("ledger directory escaped the data root"));
        }
        let database = directory.join("index.sqlite");
        match database.symlink_metadata() {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
                return Err(invalid("ledger must be a regular file"));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && create => {}
            Err(error) => return Err(storage(error)),
        }
        let flags = if create {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        };
        let connection = Connection::open_with_flags(database, flags).map_err(storage)?;
        connection
            .busy_timeout(Duration::from_millis(self.busy_timeout_ms))
            .map_err(storage)?;
        Ok(connection)
    }

    fn require(
        connection: &Connection,
        id: &str,
    ) -> Result<(BuildReceipt, Artifacts, Inputs), ApplicationError> {
        Self::read(connection, id)?.ok_or_else(|| ApplicationError::NotFound(id.to_owned()))
    }

    fn read(
        connection: &Connection,
        id: &str,
    ) -> Result<Option<(BuildReceipt, Artifacts, Inputs)>, ApplicationError> {
        Sha256::parse(id)?;
        let row = connection.query_row(
            "SELECT input_json, index_md, mermaid, png, artifact_hashes FROM builds WHERE id = ?1",
            [id],
            |row| Ok(([row.get(1)?, row.get(2)?, row.get(3)?], row.get::<_, Vec<u8>>(0)?, row.get::<_, Vec<u8>>(4)?)),
        ).optional().map_err(storage)?;
        let Some((artifacts, input_json, saved_hashes)) = row else {
            return Ok(None);
        };
        let hashes = hash_artifacts(&artifacts);
        if Sha256::of_bytes(&input_json).as_str() != id
            || serde_json::to_vec(&hashes).map_err(invalid)? != saved_hashes
        {
            return Err(invalid("registered input or artifact hash mismatch"));
        }
        let inputs: Inputs = serde_json::from_slice(&input_json).map_err(invalid)?;
        if inputs.profile != PROFILE && !PREVIOUS_PROFILES.contains(&inputs.profile.as_str())
            || inputs.renderer_version != MERMAID_VERSION
        {
            return Err(invalid("unknown index profile or renderer version"));
        }
        let (png_width, png_height) = map::verify_png(&artifacts[2])?;
        let receipt = BuildReceipt {
            id: id.to_owned(),
            profile: inputs.profile.clone(),
            renderer_version: inputs.renderer_version.clone(),
            notes: inputs.notes.clone(),
            artifacts: hashes,
            png_width,
            png_height,
        };
        Ok(Some((receipt, artifacts, inputs)))
    }
}

fn hash_artifacts(artifacts: &Artifacts) -> BTreeMap<&'static str, String> {
    FILES
        .into_iter()
        .zip(
            artifacts
                .iter()
                .map(|bytes| Sha256::of_bytes(bytes).to_string()),
        )
        .collect()
}
