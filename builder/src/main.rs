//! Builder executable that validates the APS schema and generates the `aps/`
//! crates.
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    path::Path,
    process::Command,
};

use pg_diesel::{PgDieselDatabase, model_metadata::PgTable};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use sql_traits::{
    prelude::{IdentifierCase, TargetName},
    traits::{DatabaseLike, ForeignKeyLike, TableLike},
};
use synql::prelude::*;
use time_requirements::{prelude::TimeTracker, task::Task};
mod gate;
mod scope_policies;
mod shape;
mod typed_rows;
mod visualize_dags;
mod visualize_workspace;
use sql_procedure_rules::table_rules::{PROCEDURE_TEMPLATES_TABLE_NAME, PROCEDURES_TABLE_NAME};

/// The diesel repository.
const DIESEL_GIT: &str = "https://github.com/diesel-rs/diesel";
const DIESEL_TABLE_FUNCTIONS: &str = "upstream/sqlite-table-function-registration";
/// The repository of the `libsqlite3-sys` crate.
const LIBSQLITE3_SYS_GIT: &str = "https://github.com/rusqlite/rusqlite";
/// The repository of the `diesel-builders` crates.
const DIESEL_BUILDERS_GIT: &str = "https://github.com/connetto-rs/diesel-builders";
/// The `libsqlite3-sys` revision bundling SQLCipher 4.22.0 on SQLite 3.55.0.
const LIBSQLITE3_SYS_SQLCIPHER_4_22: &str = "5a5d73110a0401b0146915bb86ec780c929e0176";

/// Returns the table named `name`.
///
/// # Panics
///
/// Panics if the schema has no table of that name.
fn table<'db>(db: &'db PgDieselDatabase, name: &str) -> Result<&'db PgTable, synql::Error> {
    Ok(db
        .table_by_target(TargetName::new(name, false), IdentifierCase::AsWritten)?
        .unwrap_or_else(|| panic!("Table '{name}' not found in database")))
}

/// Whether `candidate` is `procedures` or one of its typed subtypes.
fn is_procedure_like(candidate: &PgTable, db: &PgDieselDatabase) -> Result<bool, synql::Error> {
    let procedures_table = table(db, PROCEDURES_TABLE_NAME)?;
    Ok(candidate == procedures_table || candidate.is_descendant_of(db, procedures_table)?)
}

/// Callback function to generate code for procedure-like tables.
///
/// # Panics
///
/// Panics if the procedures table or the expected procedure template table is
/// not found in the database.
fn generate_procedure_like(
    procedure_table: &PgTable,
    db: &PgDieselDatabase,
    workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    if !is_procedure_like(procedure_table, db)? {
        return Ok(None);
    }

    let expected_procedure_template_table = if procedure_table.table_name() == PROCEDURES_TABLE_NAME
    {
        PROCEDURE_TEMPLATES_TABLE_NAME.to_string()
    } else {
        format!("{}_templates", procedure_table.table_name().replace("procedures", "procedure"))
    };
    let procedure_template_table = table(db, &expected_procedure_template_table)?;
    let procedure_templates_table = table(db, PROCEDURE_TEMPLATES_TABLE_NAME)?;
    assert!(
        procedure_template_table == procedure_templates_table
            || procedure_template_table.is_descendant_of(db, procedure_templates_table)?,
        "Procedure template table '{expected_procedure_template_table}' is not a descendant of '{PROCEDURE_TEMPLATES_TABLE_NAME}'"
    );

    let procedure_table_snake_ident = procedure_table.table_snake_ident();
    let procedure_template_crate_ident = procedure_template_table.crate_ident(workspace);
    let procedure_template_snake_ident = procedure_template_table.table_snake_ident();

    Ok(Some(quote! {
        impl procedure_like::ProcedureTableLike for #procedure_table_snake_ident::table {
            type ProcedureTemplateTable = #procedure_template_crate_ident::#procedure_template_snake_ident::table;
        }
    }))
}

/// Callback emitting the shape const of a typed procedure, a typed template or
/// an asset model table.
fn generate_shape(
    table: &PgTable,
    db: &PgDieselDatabase,
    _workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    Ok(shape::shape_const(table, db)?)
}

/// Pairs of tables that no foreign key relates but a query joins, each
/// allowed in one query. `aps-connetto` joins `assets` to
/// `asset_model_ancestors` to list the assets a slot's model accepts.
const JOINED_WITHOUT_FOREIGN_KEY: &[(&str, &str)] = &[("assets", "asset_model_ancestors")];

/// Whether the crate of `from` depends on the crate of `to`, directly or
/// through other crates, as the foreign keys of their tables make it.
fn crate_reaches(
    from: &PgTable,
    to: &PgTable,
    db: &PgDieselDatabase,
    workspace: &Workspace,
) -> Result<bool, synql::Error> {
    let mut dependencies: HashMap<String, HashSet<String>> = HashMap::new();
    for host in db.tables() {
        let host_crate = host.crate_ident(workspace).to_string();
        for foreign_key in host.foreign_keys(db)? {
            let referenced_crate =
                foreign_key.referenced_table(db)?.crate_ident(workspace).to_string();
            if referenced_crate != host_crate {
                dependencies.entry(host_crate.clone()).or_default().insert(referenced_crate);
            }
        }
    }
    let target = to.crate_ident(workspace).to_string();
    let mut visited = HashSet::new();
    let mut pending = vec![from.crate_ident(workspace).to_string()];
    while let Some(current) = pending.pop() {
        if current == target {
            return Ok(true);
        }
        if visited.insert(current.clone()) {
            pending.extend(dependencies.get(&current).into_iter().flatten().cloned());
        }
    }
    Ok(false)
}

/// Callback allowing each pair of [`JOINED_WITHOUT_FOREIGN_KEY`] holding
/// `host_table` in one query, emitted in the crate depending on the crate of
/// the other table of the pair, which alone may name both.
///
/// # Panics
///
/// Panics if a table of a pair is not found in the database.
fn generate_join_allowances(
    host_table: &PgTable,
    db: &PgDieselDatabase,
    workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    let host_ident = host_table.table_snake_ident();
    let mut allowances = Vec::new();
    for &(first, second) in JOINED_WITHOUT_FOREIGN_KEY {
        let other_name = match host_table.table_name() {
            name if name == first => second,
            name if name == second => first,
            _ => continue,
        };
        let other_table = table(db, other_name)?;
        let hosts_pair = if host_table.crate_ident(workspace) == other_table.crate_ident(workspace)
        {
            host_table.table_name() == first
        } else {
            crate_reaches(host_table, other_table, db, workspace)?
        };
        if hosts_pair {
            let other_crate_ident = other_table.crate_ident(workspace);
            let other_ident = other_table.table_snake_ident();
            allowances.push(quote! {
                ::diesel::allow_tables_to_appear_in_same_query!(#host_ident, #other_crate_ident::#other_ident);
            });
        }
    }
    Ok((!allowances.is_empty()).then(|| quote! { #(#allowances)* }))
}

/// Callback adding `procedure-like` to the crates whose generated code names
/// it, the procedure-like tables and the tables with a shape.
fn generate_toml_procedure_like(
    table: &PgTable,
    db: &PgDieselDatabase,
) -> Result<Option<TomlDependency>, synql::Error> {
    if !is_procedure_like(table, db)? && shape::shape_const(table, db)?.is_none() {
        return Ok(None);
    }
    Ok(Some(TomlDependency::new("procedure-like").path("../../crates/procedure-like")?))
}

/// Sink callback emitting the lookups of the shapes by `table_name_id` over
/// the tables the sink crate re-exports.
fn generate_shape_lookups(
    tables: &[&PgTable],
    db: &PgDieselDatabase,
    workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    let tables = tables
        .iter()
        .map(|table| (*table, table.crate_ident(workspace).into_token_stream()))
        .collect::<Vec<_>>();
    Ok(Some(shape::shape_lookups(&tables, db)?))
}

/// Sink callback adding `procedure-like`, whose shape types the lookups
/// return.
fn generate_sink_toml_procedure_like(
    _db: &PgDieselDatabase,
) -> Result<Option<TomlDependency>, synql::Error> {
    Ok(Some(TomlDependency::new("procedure-like").path("../../crates/procedure-like")?))
}

/// Sink callback emitting the `TypedRows` trait over the tables the sink
/// crate re-exports.
fn generate_typed_rows(
    tables: &[&PgTable],
    db: &PgDieselDatabase,
    workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    Ok(Some(typed_rows::typed_rows(tables, db, workspace)?))
}

/// Sink callbacks adding the workspace crates the `TypedRows` implementation
/// names.
fn generate_sink_toml_typed_rows(
    name: &'static str,
) -> impl Fn(&PgDieselDatabase) -> Result<Option<TomlDependency>, synql::Error> {
    move |_db| Ok(Some(TomlDependency::new(name).workspace(true)?))
}

/// Re-exports the catalog category type.
fn generate_table_kind_export(
    _tables: &[&PgTable],
    _database: &PgDieselDatabase,
    _workspace: &Workspace,
) -> Result<Option<TokenStream>, synql::Error> {
    Ok(Some(quote! {
        pub use aps_public_table_kind::TableKind;
    }))
}

/// What a builder run does.
#[derive(Debug, PartialEq, Eq)]
enum Mode {
    /// Checks the scope policies, then validates the schema and generates the
    /// crates.
    Generate,
    /// Writes the scope policies when `write` is set, else checks them.
    ScopePolicies {
        /// Whether the run writes the scope policies.
        write: bool,
    },
}

/// Why the builder's arguments select no mode.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
enum ModeError {
    /// More than one argument.
    #[error("expected one scope policy mode")]
    ExtraArgument,
    /// An argument naming no mode.
    #[error("unknown builder mode {0:?}")]
    Unknown(OsString),
}

impl Mode {
    /// The mode `arguments`, the executable name excluded, select.
    ///
    /// # Errors
    ///
    /// Returns an error when `arguments` hold more than one argument or one
    /// naming no mode.
    fn from_arguments(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, ModeError> {
        let mut arguments = arguments.into_iter();
        let Some(argument) = arguments.next() else {
            return Ok(Self::Generate);
        };
        if arguments.next().is_some() {
            return Err(ModeError::ExtraArgument);
        }
        match argument.to_str() {
            Some("--write-scope-policies") => Ok(Self::ScopePolicies { write: true }),
            Some("--check-scope-policies") => Ok(Self::ScopePolicies { write: false }),
            _ => Err(ModeError::Unknown(argument)),
        }
    }
}

/// Validates the schema and generates the `aps/` workspace crates, which
/// follow the schema even while findings remain.
///
/// # Errors
///
/// Returns an error when the arguments select no mode, when the scope
/// policies are stale, or after generation when SQLippy reports a finding.
pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Mode::ScopePolicies { write } = Mode::from_arguments(std::env::args_os().skip(1))? {
        gate::Schema::load(Path::new(".."), write)?;
        return Ok(());
    }
    let mut tracker = TimeTracker::new("APS Generation");

    let task = Task::new("Database Introspection");
    let schema = gate::Schema::load(Path::new(".."), false)?;
    assert!(schema.database.has_tables(), "Database should have tables");
    tracker.add_completed_task(task);

    let validation_task = Task::new("Schema Validation");
    let findings = schema.findings();
    for finding in &findings {
        eprintln!("{finding}\n");
    }
    let verdict = (!findings.is_empty()).then(|| format!("{} SQLippy findings", findings.len()));
    tracker.add_completed_task(validation_task);
    let db = schema.database;

    // Generate the code associated with the database
    let synql: SynQL<PgDieselDatabase> =
        SynQL::new_with_crate_base_path(&db, "../".as_ref(), "aps".as_ref())
            .name("aps")
            // The bounds the server alone reads, which neither a client nor a
            // replica holds.
            .deny(table(&db, "clock_tolerances")?)
            .deny(table(&db, "json_nesting_bounds")?)
            .external_crate(
                ExternalCrate::new("sqlparser")
                    .expect("sqlparser is a valid crate name")
                    .version("0.64")?
                    .git("https://github.com/apache/datafusion-sqlparser-rs", "main")?
                    .into(),
            )
            .external_crate(
                ExternalCrate::new("sql-values")
                    .expect("sql-values is a valid crate name")
                    .version("0.9")?
                    .git("https://github.com/connetto-rs/sql-values", "main")?
                    .into(),
            )
            .external_crate(
                ExternalCrate::new("ucumber")
                    .expect("ucumber is a valid crate name")
                    .version("0.2.0")?
                    .function(ExternalFunction::new(
                        "ucum_is_strict",
                        syn::parse_quote!(::ucumber::Unit::validate_strict),
                    ))
                    .function(ExternalFunction::new(
                        "ucum_is_commensurable",
                        syn::parse_quote!(::ucumber::Unit::validate_commensurable),
                    ))
                    .into(),
            )
            // pg2sqlite, which `aps-test-utils` builds, registers its runtime
            // functions through diesel's table-valued function branch.
            .crates_io_patch(
                TomlDependency::new("diesel").git(DIESEL_GIT, Some(DIESEL_TABLE_FUNCTIONS))?,
            )
            .crates_io_patch(
                TomlDependency::new("sqlstate").git(DIESEL_GIT, Some(DIESEL_TABLE_FUNCTIONS))?,
            )
            // `connetto-client` builds SQLite through `bundled-sqlcipher`, and
            // SQLite 3.54 refuses the replica's largest cascade triggers.
            .crates_io_patch(
                TomlDependency::new("libsqlite3-sys")
                    .git(LIBSQLITE3_SYS_GIT, None::<&str>)?
                    .rev(LIBSQLITE3_SYS_SQLCIPHER_4_22)?,
            )
            // Descendants of `value_declarations` name its key columns
            // otherwise, which needs `diesel-builders` past 0.3.1.
            .crates_io_patch(
                TomlDependency::new("diesel-builders").git(DIESEL_BUILDERS_GIT, Some("main"))?,
            )
            .crates_io_patch(
                TomlDependency::new("diesel-builders-derive")
                    .git(DIESEL_BUILDERS_GIT, Some("main"))?,
            )
            .crates_io_patch(
                TomlDependency::new("validation-errors").git(DIESEL_BUILDERS_GIT, Some("main"))?,
            )
            .sink_crate("aps")
            .dag_sink_crate_prefix("aps-dag-")
            .group_tables(1.0)
            .generate_workspace_toml()
            .generate_rustfmt()
            .format_code()
            .callback(generate_procedure_like)
            .callback(generate_shape)
            .callback(generate_join_allowances)
            .toml_callback(generate_toml_procedure_like)
            .sink_callback(generate_shape_lookups)
            .sink_callback(generate_typed_rows)
            .sink_callback(generate_table_kind_export)
            .sink_toml_callback(generate_sink_toml_procedure_like)
            .sink_toml_callback(generate_sink_toml_typed_rows("diesel"))
            .sink_toml_callback(generate_sink_toml_typed_rows("diesel-builders"))
            .sink_toml_callback(generate_sink_toml_typed_rows("rosetta-uuid"))
            .sink_toml_callback(generate_sink_toml_typed_rows("rosetta-utc"))
            .sink_toml_callback(generate_sink_toml_typed_rows("sqlitegis"))
            .sink_toml_callback(generate_sink_toml_typed_rows("aps-authz-resource_kind"))
            .sink_toml_callback(generate_sink_toml_typed_rows("aps-public-table_kind"))
            .sink_toml_callback(generate_sink_toml_typed_rows("aps-traits"))
            .members([
                TomlDependency::new("builder").path("builder")?,
                TomlDependency::new("sql-procedure-rules").path("crates/sql-procedure-rules")?,
                TomlDependency::new("sql-migration-lint").path("crates/sql-migration-lint")?,
                TomlDependency::new("aps-traits").path("crates/aps-traits")?,
                TomlDependency::new("aps-test-utils").path("crates/aps-test-utils")?,
                TomlDependency::new("aps-test-image").path("crates/aps-test-image")?,
                TomlDependency::new("procedure-template-visitor")
                    .path("crates/procedure-template-visitor")?,
                TomlDependency::new("procedure-template-visualization")
                    .path("crates/procedure-template-visualization")?,
                TomlDependency::new("procedure-like").path("crates/procedure-like")?,
                TomlDependency::new("aps-connetto").path("crates/aps-connetto")?,
            ])
            .into();

    tracker.extend(synql.generate().expect("Unable to generate workspace"));

    // Formats the generated TOML using `taplo fmt`
    let task = Task::new("TOML Formatting");
    run_step(Command::new("taplo").arg("fmt").current_dir("../"), "taplo fmt");
    tracker.add_completed_task(task);

    // Formats the generated code
    let task = Task::new("Code Formatting (1)");
    run_step(Command::new("cargo").arg("fmt").current_dir("../"), "cargo fmt");
    tracker.add_completed_task(task);

    // Fix clippy warnings in the generated code where possible
    let task = Task::new("Clippy Fixes");
    run_step(
        Command::new("cargo")
            .arg("clippy")
            .arg("--fix")
            .arg("--allow-dirty")
            .arg("--allow-staged")
            .current_dir("../"),
        "cargo clippy --fix",
    );
    tracker.add_completed_task(task);

    // Formats the generated code
    let task = Task::new("Code Formatting (2)");
    run_step(Command::new("cargo").arg("fmt").current_dir("../"), "cargo fmt");
    tracker.add_completed_task(task);

    // We visualize the workspace dependencies as an ERD
    let task = Task::new("Workspace Dependency Visualization");
    let erd = visualize_workspace::workspace_dependencies(&db)
        .expect("Failed to visualize workspace dependencies");
    // We write the ERD to a file
    std::fs::write("workspace_dependencies.mmd", erd.to_string())
        .expect("Failed to write workspace dependencies ERD");
    tracker.add_completed_task(task);

    // We visualize the DAG structures present in the database
    let task = Task::new("DAG Structure Visualization");
    visualize_dags::visualize_dags(&db).expect("Failed to visualize DAG structures");
    tracker.add_completed_task(task);

    // We print the report
    tracker.write(Path::new("TIME_REQUIREMENTS.md")).unwrap();

    match verdict {
        Some(verdict) => Err(verdict.into()),
        None => Ok(()),
    }
}

/// Runs `command` and panics, naming `step`, when it cannot start or exits
/// unsuccessfully.
fn run_step(command: &mut Command, step: &str) {
    let status = command.status().unwrap_or_else(|error| panic!("{step} could not start: {error}"));
    assert!(status.success(), "{step} failed with {status}");
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, ffi::OsString};

    use synql::prelude::Workspace;

    use super::{Mode, ModeError, generate_join_allowances, table};

    /// The allowances emitted beside `assets`, `middles` and
    /// `asset_model_ancestors`, which `sql` creates, with the tables of
    /// `grouped` generated into one crate.
    fn join_allowances(sql: &str, grouped: &[&str]) -> [Option<String>; 3] {
        let database = crate::gate::fixture(sql);
        let workspace: Workspace = Workspace::new()
            .name("aps")
            .expect("a valid workspace name")
            .crate_tables(
                grouped
                    .iter()
                    .map(|name| ((*name).to_owned(), "grouped".to_owned()))
                    .collect::<HashMap<_, _>>(),
            )
            .into();
        ["assets", "middles", "asset_model_ancestors"].map(|name| {
            generate_join_allowances(table(&database, name).unwrap(), &database, &workspace)
                .unwrap()
                .map(|allowances| allowances.to_string().replace(' ', ""))
        })
    }

    /// The mode `arguments` select.
    fn mode(arguments: &[&str]) -> Result<Mode, ModeError> {
        Mode::from_arguments(arguments.iter().map(OsString::from))
    }

    #[test]
    fn arguments_select_the_builder_mode() {
        assert_eq!(mode(&[]), Ok(Mode::Generate));
        assert_eq!(mode(&["--write-scope-policies"]), Ok(Mode::ScopePolicies { write: true }));
        assert_eq!(mode(&["--check-scope-policies"]), Ok(Mode::ScopePolicies { write: false }));
        assert_eq!(
            mode(&["--check-scope-policies", "--write-scope-policies"]),
            Err(ModeError::ExtraArgument)
        );
        assert_eq!(
            mode(&["--scope-policies"]),
            Err(ModeError::Unknown(OsString::from("--scope-policies")))
        );
    }

    #[test]
    fn a_join_is_allowed_in_the_crate_that_depends_on_the_other_table() {
        // The search from `asset_model_ancestors` meets `bases` on two paths.
        let ancestors_reached = join_allowances(
            "CREATE TABLE bases (id INT PRIMARY KEY);
             CREATE TABLE lefts (id INT PRIMARY KEY REFERENCES bases (id));
             CREATE TABLE rights (id INT PRIMARY KEY REFERENCES bases (id));
             CREATE TABLE asset_model_ancestors (id INT PRIMARY KEY REFERENCES lefts (id), right_id INT REFERENCES rights (id));
             CREATE TABLE middles (id INT PRIMARY KEY REFERENCES asset_model_ancestors (id));
             CREATE TABLE assets (id INT PRIMARY KEY REFERENCES middles (id));",
            &[],
        );
        assert_eq!(
            ancestors_reached,
            [
                Some("::diesel::allow_tables_to_appear_in_same_query!(assets,aps_asset_model_ancestors::asset_model_ancestors);".to_owned()),
                None,
                None,
            ]
        );
        let assets_reached = join_allowances(
            "CREATE TABLE assets (id INT PRIMARY KEY);
             CREATE TABLE middles (id INT PRIMARY KEY REFERENCES assets (id));
             CREATE TABLE asset_model_ancestors (id INT PRIMARY KEY REFERENCES middles (id));",
            &[],
        );
        assert_eq!(
            assets_reached,
            [
                None,
                None,
                Some("::diesel::allow_tables_to_appear_in_same_query!(asset_model_ancestors,aps_assets::assets);".to_owned()),
            ]
        );
    }

    #[test]
    fn a_join_of_two_tables_of_one_crate_is_allowed_once() {
        let allowances = join_allowances(
            "CREATE TABLE assets (id INT PRIMARY KEY);
             CREATE TABLE middles (id INT PRIMARY KEY);
             CREATE TABLE asset_model_ancestors (id INT PRIMARY KEY);",
            &["assets", "asset_model_ancestors"],
        );
        assert_eq!(
            allowances,
            [
                Some("::diesel::allow_tables_to_appear_in_same_query!(assets,aps_grouped::asset_model_ancestors);".to_owned()),
                None,
                None,
            ]
        );
    }
}
