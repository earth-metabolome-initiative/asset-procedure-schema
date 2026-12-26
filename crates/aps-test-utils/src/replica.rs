//! The SQLite replica translated once for every APS caller kind.

use std::{
    fs::File,
    hash::{DefaultHasher, Hash, Hasher},
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, Once,
        atomic::{AtomicBool, Ordering},
    },
};

use aps_test_image::connetto_schema_lint::{self, SCHEMAS, pg_diesel::test_support::MAJOR};
use diesel::{
    Connection, QueryResult, SqliteConnection,
    connection::SimpleConnection,
    sql_types::{Binary, Bool, Integer, Nullable, Text},
};
use pg2sqlite::{
    postgres::Server,
    prelude::{
        ArrayRepresentation, CaseFoldFunctions, HelperFunction, JsonbFunctions, Pg2Sqlite,
        Pg2SqliteOptions, RegexFunctions, SessionVariableMapping, TranslationReport,
        UuidRepresentation,
    },
    programs::unprepared_programs,
};
use pg2sqlite_runtime::statement_refusals::Authorizer;
use serde::{Deserialize, Serialize};

const SETTINGS: [&str; 8] = [
    "app.user_id",
    "app.installation_namespace_id",
    "app.installation_id",
    "app.app_namespace_id",
    "app.app_id",
    "app.bot_list",
    "app.link_ids",
    "app.verified_email",
];

diesel::define_sql_function! {
    /// Answers the PostgreSQL role the connection acts as.
    fn acting_role() -> Text;
}
diesel::define_sql_function! {
    /// Answers `app.user_id` in its stored form.
    fn app_user_id() -> Nullable<Binary>;
}
diesel::define_sql_function! {
    /// Answers `app.installation_namespace_id` in its stored form.
    fn app_installation_namespace_id() -> Nullable<Binary>;
}
diesel::define_sql_function! {
    /// Answers `app.installation_id` in its stored form.
    fn app_installation_id() -> Nullable<Binary>;
}
diesel::define_sql_function! {
    /// Answers `app.link_ids`.
    fn app_link_ids() -> Nullable<Text>;
}
diesel::define_sql_function! {
    /// Answers `app.verified_email`.
    fn app_verified_email() -> Nullable<Text>;
}
diesel::define_sql_function! {
    /// Answers `app.app_namespace_id` in its stored form.
    fn app_app_namespace_id() -> Nullable<Binary>;
}
diesel::define_sql_function! {
    /// Answers `app.app_id` in its stored form.
    fn app_app_id() -> Nullable<Binary>;
}
diesel::define_sql_function! {
    fn app_bot_list() -> Nullable<Text>;
}
diesel::define_sql_function! {
    /// Answers whether the running write is a delivery from the server.
    fn connetto_write_exempt() -> Bool;
}
diesel::define_sql_function! {
    /// Marks the start (`1`) and end (`-1`) of the writes a trigger derives.
    fn server_derived_write(step: Integer) -> Integer;
}
diesel::define_sql_function! {
    /// Answers a random version 4 UUID as its 16 bytes.
    fn uuidv4() -> Binary;
}
diesel::define_sql_function! {
    /// PostgreSQL's Unicode `lower`.
    fn pg_lower(text: Nullable<Text>) -> Nullable<Text>;
}
diesel::define_sql_function! {
    /// PostgreSQL's Unicode `upper`.
    fn pg_upper(text: Nullable<Text>) -> Nullable<Text>;
}

/// The SQLite function answering `setting`.
fn setting_function(setting: &str) -> String {
    setting.replace('.', "_")
}

/// The function the replica's `~` and `!~` call.
fn regex_functions() -> RegexFunctions {
    RegexFunctions::new("pg_regex_match")
}

/// The functions and collation the replica's `jsonb` columns use.
fn jsonb_functions() -> JsonbFunctions {
    JsonbFunctions::new("pg_jsonb", "pg_jsonb_text", "pg_jsonb_order")
}

/// The functions of `pg_ucumber` the schema calls, which `ucumber` registers.
const UCUM_FUNCTIONS: [&str; 3] = ["ucum_is_strict", "ucum_is_commensurable", "ucum_is_same_unit"];

const TEMPLATE_WRITERS: &str = "(namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))";
const TEMPLATE_READERS: &str = "(organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role)) \
     OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))";

/// The options the replica translates under.
fn options() -> Pg2SqliteOptions {
    let mut options = Pg2SqliteOptions::default()
        .with_uuid_representation(UuidRepresentation::Blob)
        .with_uuid_function_name("uuidv4")
        .with_rls_audit_table_name("rls_audit")
        .with_rls_exemption_function("connetto_write_exempt")
        .with_runtime_role_function("acting_role")
        .with_deployment(
            connetto_schema_lint::requests()
                .with_row_implication(
                    "public",
                    "procedure_templates",
                    TEMPLATE_WRITERS,
                    TEMPLATE_READERS,
                )
                .expect("the procedure_templates row implication"),
        )
        .with_server_derived_write_function("server_derived_write")
        .with_jsonb_functions(jsonb_functions())
        .with_regex_functions(regex_functions())
        .with_array_representation(ArrayRepresentation::Json)
        .with_sqlitegis_enabled()
        .with_user_defined_functions(UCUM_FUNCTIONS)
        .with_case_fold_functions(CaseFoldFunctions::new("pg_lower", "pg_upper"))
        .with_postgres_major(u16::try_from(MAJOR).expect("the major fits u16"));
    for setting in SETTINGS {
        options = options
            .with_session_variable(SessionVariableMapping::new(setting, setting_function(setting)));
    }
    options
}

/// The repository root, two levels above this crate.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The translated replica, as text.
#[derive(Serialize, Deserialize)]
struct ReplicaScript {
    /// The statements creating the replica.
    statements: Vec<String>,
    /// The statements run before every `COMMIT` of a writing transaction.
    before_commit: Vec<String>,
    /// The helpers every connection registers as table-valued functions
    /// before running any statement.
    functions: Vec<ReplicaFunction>,
    /// The warnings pg2sqlite reports on the translation.
    warnings: Vec<String>,
}

/// A helper the statements call as a table-valued function, as text.
#[derive(Serialize, Deserialize)]
struct ReplicaFunction {
    /// The name a call site reads the function by.
    name: String,
    /// The parameters, in the order a call site passes them.
    parameters: Vec<String>,
    /// The columns of each row the function answers.
    columns: Vec<String>,
    /// The query answering a call.
    body: String,
}

impl From<&TranslationReport> for ReplicaScript {
    fn from(report: &TranslationReport) -> Self {
        let script = &report.script;
        Self {
            statements: script.iter().map(ToString::to_string).collect(),
            before_commit: script.before_commit.iter().map(ToString::to_string).collect(),
            functions: script.functions.iter().map(ReplicaFunction::from).collect(),
            warnings: report.warnings.iter().map(ToString::to_string).collect(),
        }
    }
}

impl<S: ToString> From<&HelperFunction<S>> for ReplicaFunction {
    fn from(function: &HelperFunction<S>) -> Self {
        Self {
            name: function.name.clone(),
            parameters: function.parameters.clone(),
            columns: function.columns.clone(),
            body: function.body.to_string(),
        }
    }
}

impl ReplicaFunction {
    /// The helper as pg2sqlite registers and prepares it.
    fn helper(&self) -> HelperFunction<&str> {
        HelperFunction {
            name: self.name.clone(),
            parameters: self.parameters.clone(),
            columns: self.columns.clone(),
            body: self.body.as_str(),
        }
    }
}

/// Translates `schema` over the database of a leased cluster it runs on.
fn translate(schema: &[String]) -> ReplicaScript {
    let translator = schema.iter().fold(Pg2Sqlite::default(), |translator, batch| {
        translator.sql(batch).unwrap_or_else(|error| panic!("the schema does not parse: {error}"))
    });
    let pool = aps_test_image::pool().expect("the cluster pool");
    let lease = pool.lease().expect("a cluster lease");
    let database =
        aps_test_image::provision(&repository(), &lease).expect("the provisioned cluster");
    let mut connection = database.connect().expect("a connection to the database");
    let (report, _) = translator
        .on_server(&mut Server::new(&mut connection, SCHEMAS))
        .translate_with_manifest(&options())
        .unwrap_or_else(|error| panic!("pg2sqlite refuses the schema: {error}"));
    drop((connection, database));
    lease.close().expect("the released lease");
    ReplicaScript::from(&report)
}

/// The `Cargo.lock` entries of every package from a registry or a git
/// repository, pg2sqlite and what it builds on among them, leaving out the
/// workspace crates, whose entries change with every dependency they gain.
fn external_packages() -> Vec<String> {
    let path = repository().join("Cargo.lock");
    let lock = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
    lock.split("[[package]]")
        .filter(|package| package.contains("\nsource = "))
        .map(str::to_owned)
        .collect()
}

/// The key the translation of `schema` is cached under, which also hashes
/// the PostgreSQL major, `image`, the text of `tests/Dockerfile` pinning the
/// server and its extensions, the external packages of `Cargo.lock`, which
/// pin pg2sqlite, and this file, which holds the translation options and the
/// cached form.
fn cache_key(schema: &[String], image: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    schema.hash(&mut hasher);
    MAJOR.hash(&mut hasher);
    image.hash(&mut hasher);
    external_packages().hash(&mut hasher);
    include_str!("replica.rs").hash(&mut hasher);
    hasher.finish()
}

/// The translated replica, read from the cache under the workspace `target/`,
/// or translated and cached there.
///
/// Translating the whole schema takes pg2sqlite minutes. A file lock lets one
/// test process translate while the others wait for its result.
fn cached_script() -> ReplicaScript {
    let root = repository();
    let schema = [
        aps_test_image::roles(&root),
        aps_test_image::connetto_schema(&root),
        aps_test_image::aps_schema(&root, &[]),
    ]
    .map(|text| text.unwrap_or_else(|error| panic!("{error}, is the submodule checked out?")));
    let image =
        aps_test_image::read(&root.join("tests/Dockerfile")).expect("the test image's Dockerfile");
    let key = cache_key(&schema, &image);
    let directory = root.join("target/aps-replica");
    std::fs::create_dir_all(&directory).expect("replica cache directory");
    let cached = directory.join(format!("{key:016x}.json"));
    let lock = File::create(directory.join("lock")).expect("replica cache lock file");
    lock.lock().expect("replica cache lock");
    let script = match std::fs::read(&cached) {
        Ok(bytes) => serde_json::from_slice(&bytes).expect("cached replica script"),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let written = directory.join("translating.json");
            let script = translate(&schema[1..]);
            std::fs::write(&written, serde_json::to_vec(&script).expect("replica script JSON"))
                .expect("writing the replica cache");
            std::fs::rename(&written, &cached).expect("publishing the replica cache");
            script
        }
        Err(error) => panic!("reading {}: {error}", cached.display()),
    };
    lock.unlock().expect("replica cache unlock");
    script
}

static SCRIPT: LazyLock<ReplicaScript> = LazyLock::new(cached_script);

static PREPARED: Once = Once::new();

/// The warnings pg2sqlite reports on the replica's translation, each as one
/// line, among them every construct it leaves to the server.
#[must_use]
pub fn translation_warnings() -> &'static [String] {
    &SCRIPT.warnings
}

/// An APS caller's PostgreSQL role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CallerKind {
    #[default]
    Authenticated,
    BotInstallation,
    Delegated,
}

impl CallerKind {
    /// The PostgreSQL role name.
    #[must_use]
    pub fn role(self) -> &'static str {
        match self {
            Self::Authenticated => "authenticated",
            Self::BotInstallation => "bot_installation",
            Self::Delegated => "delegated",
        }
    }
}

/// The session settings supplied by a replica's caller.
#[derive(Clone, Debug, Default)]
pub struct ReplicaSettings {
    pub user_id: Option<rosetta_uuid::Uuid>,
    pub installation: Option<(rosetta_uuid::Uuid, rosetta_uuid::Uuid)>,
    pub app: Option<(rosetta_uuid::Uuid, rosetta_uuid::Uuid)>,
    pub bot_list: Option<String>,
    pub link_ids: Option<String>,
    pub verified_email: Option<String>,
}

fn setting_answer<T: 'static>(
    settings: &Arc<Mutex<ReplicaSettings>>,
    select: fn(&ReplicaSettings) -> Option<T>,
) -> impl Fn() -> Option<T> + Send + 'static {
    let settings = Arc::clone(settings);
    move || select(&settings.lock().expect("replica settings lock"))
}

/// The 16 bytes the replica stores for `uuid`.
fn stored_uuid(uuid: rosetta_uuid::Uuid) -> Vec<u8> {
    uuid.as_bytes().to_vec()
}

/// An in-memory SQLite replica acting as one caller kind.
pub struct Replica {
    connection: SqliteConnection,
    authorizer: Authorizer,
    exempt: Arc<AtomicBool>,
    settings: Arc<Mutex<ReplicaSettings>>,
}

impl Replica {
    /// A fresh replica with the schema's seed rows and no acting user.
    ///
    /// # Panics
    ///
    /// Panics when pg2sqlite refuses the schema, SQLite refuses a statement
    /// of its translation, or SQLite cannot prepare a write firing its
    /// triggers or a read of one of its views.
    #[must_use]
    pub fn new() -> Self {
        Self::for_kind(CallerKind::Authenticated)
    }

    /// A fresh replica acting as `kind`.
    ///
    /// # Panics
    ///
    /// Panics if translation, registration, or statement preparation fails.
    #[must_use]
    pub fn for_kind(kind: CallerKind) -> Self {
        let script = &*SCRIPT;
        sqlitegis::sqlite::register_on_every_new_connection();
        let mut connection =
            SqliteConnection::establish(":memory:").expect("in-memory SQLite database");
        ucumber::sqlite::register(&mut connection).expect("UCUM functions");
        jsonb_functions().register(&mut connection).expect("jsonb functions");
        regex_functions().register(&mut connection).expect("regex functions");
        pg_lower_utils::register_impl(&mut connection, |text: Option<String>| {
            text.map(|text| text.to_lowercase())
        })
        .expect("pg_lower");
        pg_upper_utils::register_impl(&mut connection, |text: Option<String>| {
            text.map(|text| text.to_uppercase())
        })
        .expect("pg_upper");
        uuidv4_utils::register_nondeterministic_impl(&mut connection, || {
            rosetta_uuid::Uuid::new_v4().as_bytes().to_vec()
        })
        .expect("uuidv4");
        acting_role_utils::register_nondeterministic_impl(&mut connection, move || kind.role())
            .expect("acting_role");
        let settings = Arc::new(Mutex::new(ReplicaSettings::default()));
        app_user_id_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| settings.user_id.map(stored_uuid)),
        )
        .expect("app_user_id");
        app_installation_namespace_id_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| {
                settings.installation.map(|(namespace, _)| stored_uuid(namespace))
            }),
        )
        .expect("app_installation_namespace_id");
        app_installation_id_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| {
                settings.installation.map(|(_, installation)| stored_uuid(installation))
            }),
        )
        .expect("app_installation_id");
        app_app_namespace_id_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| {
                settings.app.map(|(namespace, _)| stored_uuid(namespace))
            }),
        )
        .expect("app_app_namespace_id");
        app_app_id_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| settings.app.map(|(_, app)| stored_uuid(app))),
        )
        .expect("app_app_id");
        app_bot_list_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| settings.bot_list.clone()),
        )
        .expect("app_bot_list");
        app_link_ids_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| settings.link_ids.clone()),
        )
        .expect("app_link_ids");
        app_verified_email_utils::register_nondeterministic_impl(
            &mut connection,
            setting_answer(&settings, |settings| settings.verified_email.clone()),
        )
        .expect("app_verified_email");
        // The schema's own seed rows are the server's writes, so the script
        // runs exempt.
        let exempt = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&exempt);
        connetto_write_exempt_utils::register_nondeterministic_impl(&mut connection, move || {
            flag.load(Ordering::Relaxed)
        })
        .expect("connetto_write_exempt");
        server_derived_write_utils::register_nondeterministic_impl(&mut connection, |step: i32| {
            step
        })
        .expect("server_derived_write");
        let helpers: Vec<HelperFunction<&str>> =
            script.functions.iter().map(ReplicaFunction::helper).collect();
        for helper in &helpers {
            helper
                .register(&mut connection)
                .unwrap_or_else(|error| panic!("SQLite refuses helper {}: {error}", helper.name));
        }
        for statement in &script.statements {
            connection
                .batch_execute(statement)
                .unwrap_or_else(|error| panic!("SQLite refuses {statement}: {error}"));
        }
        PREPARED.call_once(|| {
            let unprepared =
                unprepared_programs(&mut connection, &helpers).expect("replica programs");
            assert!(
                unprepared.is_empty(),
                "SQLite cannot prepare {}",
                unprepared.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
            );
        });
        exempt.store(false, Ordering::Relaxed);
        let authorizer =
            Authorizer::load(&mut connection, kind.role()).expect("the role's statement refusals");
        authorizer.install(&mut connection);
        Self { connection, authorizer, exempt, settings }
    }

    /// Makes `user` the caller `app.user_id` names, or no one.
    ///
    /// # Panics
    ///
    /// Panics if a settings operation poisoned the lock.
    pub fn act_as(&mut self, user: Option<rosetta_uuid::Uuid>) {
        self.settings.lock().expect("replica settings lock").user_id = user;
    }

    /// Replaces the caller's session settings.
    ///
    /// # Panics
    ///
    /// Panics if a settings operation poisoned the lock.
    pub fn set_settings(&mut self, settings: ReplicaSettings) {
        *self.settings.lock().expect("replica settings lock") = settings;
    }

    /// The connection, for reads.
    pub fn connection(&mut self) -> &mut SqliteConnection {
        &mut self.connection
    }

    /// Runs `write` as the acting user in one transaction ending with the
    /// checks the schema defers to commit, as a client writes.
    ///
    /// # Errors
    ///
    /// Returns the error of `write` or of a deferred check, after rolling the
    /// transaction back.
    pub fn write<T>(
        &mut self,
        write: impl FnOnce(&mut SqliteConnection) -> QueryResult<T>,
    ) -> QueryResult<T> {
        self.connection.transaction(|connection| {
            let value = write(connection)?;
            for statement in &SCRIPT.before_commit {
                connection.batch_execute(statement)?;
            }
            Ok(value)
        })
    }

    /// Runs `delivery` as rows the server sends, which the replica's write
    /// guards and statement authorizer let through, in one transaction.
    ///
    /// # Errors
    ///
    /// Returns the error of `delivery`, after rolling the transaction back.
    pub fn deliver<T>(
        &mut self,
        delivery: impl FnOnce(&mut SqliteConnection) -> QueryResult<T>,
    ) -> QueryResult<T> {
        self.exempt.store(true, Ordering::Relaxed);
        self.connection.remove_authorizer();
        let outcome = self.write(delivery);
        self.authorizer.install(&mut self.connection);
        self.exempt.store(false, Ordering::Relaxed);
        outcome
    }
}

impl Default for Replica {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::cache_key;

    #[test]
    fn another_extension_version_misses_the_cache() {
        let schema = ["CREATE TABLE assets (id uuid PRIMARY KEY);".to_owned()];
        let key = |version: &str| {
            cache_key(&schema, &format!("RUN apt-get install postgresql-18-postgis-3={version}"))
        };
        assert_eq!(key("3.7.0"), key("3.7.0"));
        assert_ne!(key("3.7.0"), key("3.7.1"));
    }
}
