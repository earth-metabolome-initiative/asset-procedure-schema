//! The `SQLippy` gate the APS schema passes before the builder generates
//! code from it.

use std::{collections::HashSet, path::Path, time::Duration};

use connetto_schema_lint::translation::{Grading, grade, registry, translator};
use sql_traits::{
    prelude::ParserDB,
    traits::{ColumnLike, DatabaseLike, FunctionLike, TableLike},
};
use sqlippy::prelude::{Constrainer, Error};
use sqlparser::{ast::FunctionSecurity, dialect::PostgreSqlDialect};

use crate::shape::named;

/// The schema the gate checks and the builder generates from.
pub struct Schema {
    /// The cluster bootstraps connetto-schema and APS provision roles with.
    pub cluster: ParserDB,
    /// The cluster bootstraps, connetto-schema and every APS slice.
    pub database: ParserDB,
    /// Tables connetto-schema declares.
    connetto_tables: HashSet<String>,
}

impl Schema {
    /// Parses the cluster bootstraps, connetto-schema and the APS slices under
    /// the repository `root`, in the order `tests/run.sh` applies them.
    ///
    /// # Panics
    ///
    /// Panics if a slice cannot be read or parsed.
    #[must_use]
    pub fn load(root: &Path) -> Self {
        let connetto_cluster_path = root.join("connetto-schema/cluster");
        let aps_cluster_path = root.join("cluster");
        let connetto_path = root.join("connetto-schema/sql");
        let aps_path = root.join("sql");
        let cluster = ParserDB::from_paths::<PostgreSqlDialect>(&[
            connetto_cluster_path.as_path(),
            aps_cluster_path.as_path(),
        ])
        .expect("the cluster bootstraps parse");
        let connetto = ParserDB::from_paths::<PostgreSqlDialect>(&[
            connetto_cluster_path.as_path(),
            connetto_path.as_path(),
        ])
        .expect("connetto-schema parses");
        let database = ParserDB::from_paths::<PostgreSqlDialect>(&[
            connetto_cluster_path.as_path(),
            aps_cluster_path.as_path(),
            connetto_path.as_path(),
            aps_path.as_path(),
        ])
        .expect("the APS schema parses");
        let connetto_tables =
            connetto.tables().map(|table| table.table_name().to_owned()).collect();
        Self { cluster, database, connetto_tables }
    }

    /// The findings `SQLippy` and the procedure rules report on the schema
    /// under connetto-schema's deployment, extended with the APS tables whose
    /// rows no other organization may reference.
    ///
    /// # Panics
    ///
    /// Panics if the columns or the ancestry of a table cannot be looked up.
    #[must_use]
    pub fn findings(&self) -> Vec<Error<ParserDB>> {
        let mut deployment = connetto_schema_lint::deployment(&self.cluster)
            .with_clock_tolerance(Duration::from_secs(5 * 60))
            .with_set_within("authz.resources_with('admin')", "authz.resources_with('writer')")
            .expect("a set expression")
            .with_set_within("authz.resources_with('writer')", "authz.resources_with('reader')")
            .expect("a set expression");
        let shared = SHARED
            .iter()
            .map(|(table, _reason)| named(&self.database, table).expect("a shared APS table"))
            .collect::<Vec<_>>();
        for table in self.database.tables() {
            let holds_organization = table
                .columns(&self.database)
                .expect("the columns of an APS table")
                .any(|column| column.column_name() == "organization_id");
            let is_shared = shared.iter().any(|root| {
                table == *root
                    || table.is_descendant_of(&self.database, root).expect("the APS ancestry")
            });
            if holds_organization
                && !is_shared
                && !self.connetto_tables.contains(table.table_name())
            {
                deployment = deployment.with_tenant_key(
                    "public",
                    table.table_name(),
                    ["organization_namespace_id", "organization_id"],
                );
            }
        }
        let mut constrainer = connetto_schema_lint::constrainer(deployment);
        sql_procedure_rules::register_procedure_constraints(&mut constrainer);
        constrainer.diagnostics(&self.database)
    }

    /// How `rls2fga` grades the model it builds under connetto-schema's
    /// requests, every list empty when each clause translates at confidence
    /// A and the model answers as `PostgreSQL` does. The set-returning
    /// `SECURITY DEFINER` helpers of the `public` schema join
    /// connetto-schema's `authz` helpers, so the policies calling them
    /// translate through their bodies.
    ///
    /// # Panics
    ///
    /// Panics if `rls2fga` cannot plan the model at all.
    #[must_use]
    pub fn grading(&self) -> Grading {
        let mut registry = registry(&self.database);
        for (table, column) in OPTIONAL_REFERENCES {
            registry.register_attribute_column(*table, *column);
        }
        for table in self.database.tables() {
            if self.connetto_tables.contains(table.table_name()) {
                continue;
            }
            for column in table.columns(&self.database).expect("the APS columns resolve") {
                if column.column_name() == "archived" || column.column_name().ends_with("_archived")
                {
                    registry.register_attribute_column(table.table_name(), column.column_name());
                }
            }
        }
        registry.declare_helpers(
            self.database
                .functions()
                .filter(|function| {
                    function.target_name().schema().is_none_or(|schema| schema == "public")
                        && function.returns_set()
                        && function.security_mode() == FunctionSecurity::Definer
                })
                .map(|function| format!("public.{}", function.name())),
        );
        let translator = translator(connetto_schema_lint::requests(), registry);
        grade(&translator, &self.database).expect("rls2fga plans the model")
    }
}

/// Optional references whose policies admit a missing reference with
/// `IS NULL` and otherwise require access to the referenced row.
const OPTIONAL_REFERENCES: &[(&str, &str)] = &[
    ("asset_models", "parent_model_id"),
    ("asset_model_ancestors", "parent_model_id"),
    ("procedure_templates", "previous_version_id"),
    ("procedures", "parent_procedure_id"),
    ("procedures", "parent_template_id"),
    ("procedures", "performed_by_id"),
    ("procedure_assets", "asset_id"),
    ("procedure_assets", "parent_procedure_id"),
];

/// Tables whose rows an organization may share with another, so that a row of
/// another organization may reference them, each with the reason. They and
/// the tables extending them carry no tenant key.
const SHARED: &[(&str, &str)] = &[
    (
        "asset_models",
        "An asset, a model or a template may name a model, commercial product or lot another organization shares",
    ),
    (
        "asset_model_ancestors",
        "A model may extend a model another organization shares, whose ancestry rows belong to that organization",
    ),
    ("assets", "A run may bind, move or use an asset or container another organization shares"),
    ("asset_moves", "A run may close a placement of a shared asset made by another organization"),
    (
        "container_occupancies",
        "A run counts placements in a shared container made by other organizations",
    ),
    ("move_exits", "A run may close another organization's placement of a shared asset"),
    ("brands", "A commercial product may name a brand another organization shares"),
    (
        "container_compatibility_rules",
        "A placement counts against a rule of the container's model, which another organization may own and share",
    ),
    ("procedure_templates", "A template or a run may use a template another organization shares"),
    ("procedure_template_slots", "A binding or a run may fill a slot of a shared template"),
    ("procedure_template_steps", "A run may execute a step of a shared template"),
    (
        "procedure_template_parameters",
        "A value or a step parameter may name a parameter of a shared template",
    ),
];
