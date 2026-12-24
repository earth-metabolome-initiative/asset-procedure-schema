//! The clusters of the `PostgreSQL` 18 image `tests/image.sh` pins, which the
//! builder reads the schema on and the APS tests read their fixtures on, and
//! the slices `tests/run.sh` applies there.

use std::{
    fs, io,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
};

pub use connetto_schema_lint;
use connetto_schema_lint::{SCHEMAS, reader_bootstrap, reader_revokes};
use pg_diesel::{
    PgDieselDatabase,
    test_support::{
        BIN_VARIABLE, CLUSTERS_VARIABLE, ClusterSource, DIR_VARIABLE, IMAGE_VARIABLE, Lease, Pool,
        TestDatabase, TestDbError,
    },
};

/// The script building the test image and printing its tag.
const IMAGE_SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/image.sh");

/// How many clusters of the test image run at once unless
/// `PG_DIESEL_TESTDB_CLUSTERS` says otherwise.
const CLUSTERS: NonZeroUsize = NonZeroUsize::new(2).expect("a positive cluster count");

/// The slice directory holding the generated scope policies, which
/// [`apply_base`] leaves out.
pub const SCOPE_POLICIES: &str = "zz-scope-policies";

/// Why the clusters or the slices could not be provided.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// `tests/image.sh` could not be started.
    #[error("starting tests/image.sh: {0}")]
    Start(#[source] io::Error),
    /// `tests/image.sh` failed with the given standard error.
    #[error("tests/image.sh failed: {0}")]
    Script(String),
    /// A slice or role file could not be read.
    #[error("reading {}: {source}", .path.display())]
    Read {
        /// The file or directory read.
        path: PathBuf,
        /// The failure.
        #[source]
        source: io::Error,
    },
    /// The pool could not be configured, or the cluster refused a statement
    /// or a read.
    #[error(transparent)]
    Cluster(#[from] TestDbError),
}

/// The pool of clusters `pg_diesel`'s environment variables choose, or else
/// of the test image, which `tests/image.sh` builds unless an image of the
/// current `tests/Dockerfile` exists, in `PG_DIESEL_TESTDB_DIR` and with
/// `PG_DIESEL_TESTDB_CLUSTERS` clusters when they are set.
///
/// # Errors
///
/// Returns an error if the variables configure no valid pool, or if
/// `tests/image.sh` cannot be started or fails.
pub fn pool() -> Result<Pool, Error> {
    if std::env::var_os(BIN_VARIABLE).is_some() || std::env::var_os(IMAGE_VARIABLE).is_some() {
        return Ok(Pool::from_env(std::env::temp_dir())?);
    }
    let output = Command::new("bash").arg(IMAGE_SCRIPT).output().map_err(Error::Start)?;
    if !output.status.success() {
        return Err(Error::Script(String::from_utf8_lossy(&output.stderr).into_owned()));
    }
    let reference = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let dir = std::env::var_os(DIR_VARIABLE).map_or_else(std::env::temp_dir, PathBuf::from);
    let clusters = match std::env::var_os(CLUSTERS_VARIABLE) {
        Some(value) => {
            let value = value.to_string_lossy();
            value
                .parse()
                .map_err(|_| TestDbError::InvalidClusterCount { value: value.into_owned() })?
        }
        None => CLUSTERS,
    };
    Ok(Pool::new(ClusterSource::Image { reference }, dir, clusters))
}

/// The database `sql` creates on a cluster of [`pool`], read back under
/// `schemas`.
///
/// # Panics
///
/// Panics if the pool cannot be provided, no cluster can be leased, the
/// cluster refuses `sql` or the read fails.
#[must_use]
pub fn fixture(sql: &str, schemas: &[&str]) -> PgDieselDatabase {
    static POOL: LazyLock<Pool> =
        LazyLock::new(|| pool().unwrap_or_else(|error| panic!("{error}")));
    let lease = POOL.lease().expect("a cluster lease");
    let database = lease.create_database().expect("a fixture database");
    database.apply(sql).unwrap_or_else(|error| panic!("{error}\n{sql}"));
    let read = database.read(schemas).expect("the fixture read");
    drop(database);
    lease.close().expect("the released lease");
    read
}

/// The APS schema without its scope policies, applied on a leased cluster.
pub struct Base<'lease> {
    /// The cluster after the role files and the deployment reader.
    pub cluster: PgDieselDatabase,
    /// connetto-schema with its layer.
    pub connetto: TestDatabase<'lease>,
    /// connetto-schema with its layer and every APS slice but the scope
    /// policies.
    pub aps: TestDatabase<'lease>,
}

/// The connetto-schema, connetto layer and APS role files under the
/// repository `root`, then the deployment reader.
///
/// # Errors
///
/// Returns an error if a file cannot be read.
pub fn roles(root: &Path) -> Result<String, Error> {
    let connetto = root.join("connetto-schema");
    Ok(read(&connetto.join("cluster/roles.sql"))?
        + &read(&connetto.join("layers/connetto/roles.sql"))?
        + &read(&root.join("cluster/roles.sql"))?
        + &reader_bootstrap())
}

/// Runs [`roles`] once on the cluster of `lease` and answers an empty
/// database there, whose sessions start with the role settings.
///
/// # Errors
///
/// Returns an error if a file cannot be read or the cluster refuses a
/// statement.
pub fn provision<'lease>(root: &Path, lease: &'lease Lease) -> Result<TestDatabase<'lease>, Error> {
    let database = lease.create_database()?;
    database.apply(&roles(root)?)?;
    Ok(database)
}

/// The connetto-schema slices under the repository `root`, the revokes of
/// the deployment reader, then the connetto layer slices.
///
/// # Errors
///
/// Returns an error if a file cannot be read.
pub fn connetto_schema(root: &Path) -> Result<String, Error> {
    let connetto = root.join("connetto-schema");
    Ok(concatenated(&up_slices(&connetto.join("sql"), &[])?)?
        + &reader_revokes()
        + &concatenated(&up_slices(&connetto.join("layers/connetto"), &["privileged"])?)?)
}

/// Every APS slice under the repository `root` but those in a directory
/// `excluded` names, in the order `tests/run.sh` applies them.
///
/// # Errors
///
/// Returns an error if a file cannot be read.
pub fn aps_schema(root: &Path, excluded: &[&str]) -> Result<String, Error> {
    concatenated(&up_slices(&root.join("sql"), excluded)?)
}

/// Applies on `lease`, as `tests/run.sh` does, the role files and the
/// deployment reader, read back as the cluster, then connetto-schema and its
/// layer, then every APS slice under the repository `root` but
/// [`SCOPE_POLICIES`].
///
/// # Errors
///
/// Returns an error if a file cannot be read or the cluster refuses a
/// statement or a read.
pub fn apply_base<'lease>(root: &Path, lease: &'lease Lease) -> Result<Base<'lease>, Error> {
    let cluster = provision(root, lease)?.read(SCHEMAS)?;
    let connetto = lease.create_database()?;
    connetto.apply(&connetto_schema(root)?)?;
    let aps = lease.create_database_from(&connetto)?;
    aps.apply(&aps_schema(root, &[SCOPE_POLICIES])?)?;
    Ok(Base { cluster, connetto, aps })
}

/// Reads `path`.
///
/// # Errors
///
/// Returns an error if `path` cannot be read.
pub fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Read { path: path.to_owned(), source })
}

/// Every `up.sql` under `directory` at any depth, in byte order of their
/// paths as `tests/run.sh` applies them, without those in `excluded`.
fn up_slices(directory: &Path, excluded: &[&str]) -> Result<Vec<PathBuf>, Error> {
    fn walk(directory: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), paths)?;
            } else if entry.file_name() == "up.sql" {
                paths.push(entry.path());
            }
        }
        Ok(())
    }
    let mut paths = Vec::new();
    walk(directory, &mut paths)
        .map_err(|source| Error::Read { path: directory.to_owned(), source })?;
    paths.retain(|path| {
        !excluded.iter().any(|name| path.parent().is_some_and(|parent| parent.ends_with(name)))
    });
    paths.sort_unstable();
    Ok(paths)
}

/// The text of every file in `paths`, each after a newline.
fn concatenated(paths: &[PathBuf]) -> Result<String, Error> {
    let mut text = String::new();
    for path in paths {
        text.push('\n');
        text.push_str(&read(path)?);
    }
    Ok(text)
}
