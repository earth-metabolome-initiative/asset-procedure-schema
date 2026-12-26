//! The `SQLippy` gate the APS schema passes before the builder generates
//! code from it.

use std::{collections::HashSet, path::Path, time::Duration};

use aps_test_image::connetto_schema_lint::{SCHEMAS, layer_constrainer, layer_deployment};
use pg_diesel::{PgDieselDatabase, test_support::TestDbError};
use sql_traits::{
    structs::TargetName,
    traits::{DatabaseLike, TableLike},
};
use sqlippy::prelude::{Constrainer, Error, Level, ReferentialEvent};

use crate::{
    scope_policies::{self, ScopePolicyError},
    shape::named,
};

/// The errors of provisioning and reading the schema.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The clusters or the slices could not be provided.
    #[error(transparent)]
    Image(#[from] aps_test_image::Error),
    /// The cluster refused a statement or a read.
    #[error(transparent)]
    Cluster(#[from] TestDbError),
    /// The scope policies could not be generated, or the slice holding them
    /// is stale or could not be written.
    #[error("scope policies: {0}")]
    ScopePolicies(#[from] ScopePolicyError),
}

/// The schema the gate checks and the builder generates from, each read back
/// from a `PostgreSQL` 18 cluster of the test image.
pub struct Schema {
    /// The cluster after the role files and the deployment reader.
    pub cluster: PgDieselDatabase,
    /// connetto-schema with its layer and every APS slice.
    pub database: PgDieselDatabase,
    /// Tables connetto-schema and its layer declare.
    pub connetto_tables: HashSet<String>,
}

/// The database `sql` creates on a cluster of the test image, read back
/// under the deployment's schemas.
#[cfg(test)]
pub(crate) fn fixture(sql: &str) -> PgDieselDatabase {
    aps_test_image::fixture(sql, &SCHEMAS)
}

impl Schema {
    /// Applies the role files, the deployment reader, connetto-schema, its
    /// layer and the APS slices under the repository `root` on a cluster of
    /// the test image, as `tests/run.sh` does, and reads each step back. The
    /// scope policies generated from the schema without them are checked
    /// against their slice, or written there when `write_scope_policies` is
    /// set.
    ///
    /// # Errors
    ///
    /// Returns an error if a file cannot be read, the image cannot be built,
    /// the cluster refuses a statement or the scope policy slice is stale.
    pub fn load(root: &Path, write_scope_policies: bool) -> Result<Self, LoadError> {
        let lease = aps_test_image::pool()?.lease()?;
        let base = aps_test_image::apply_base(root, &lease)?;
        let connetto_tables = base
            .connetto
            .read(SCHEMAS)?
            .tables()
            .map(|table| table.table_name().to_owned())
            .collect();
        let full = lease.create_database_from(&base.aps)?;
        let policies = scope_policies::policies(&base.aps.read(SCHEMAS)?, &connetto_tables)?;
        scope_policies::update(root, &policies, write_scope_policies)?;
        full.apply(&policies)?;
        let database = full.read(SCHEMAS)?;
        let cluster = base.cluster;
        drop((full, base.connetto, base.aps));
        lease.close()?;
        Ok(Self { cluster, database, connetto_tables })
    }

    /// The findings `SQLippy` and the procedure rules report on the schema
    /// under connetto-schema's layer deployment, extended with the APS tables
    /// whose rows no other organization may reference.
    ///
    /// # Panics
    ///
    /// Panics if the columns or the ancestry of a table cannot be looked up.
    #[must_use]
    pub fn findings(&self) -> Vec<Error<PgDieselDatabase>> {
        let mut deployment =
            layer_deployment(&self.cluster).with_clock_tolerance(Duration::from_secs(5 * 60));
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
        let mut constrainer = layer_constrainer(deployment);
        for rule in MISSING_DOC_RULES {
            constrainer.set_rule_level(rule, Level::Allow);
        }
        // F6 states an absent bound of a number by its own infinity.
        for column in ["minimum_float", "maximum_float"] {
            constrainer.allow_column(
                "non_finite_number_allowed",
                TargetName::new("value_declarations", false),
                column,
            );
        }
        // Decision W1 rules out one table per value kind.
        constrainer
            .allow_table("nullable_attribute_group", TargetName::new("value_declarations", false));
        // The archive state of these rows is a copy of their owner's.
        for table in [
            "value_declarations",
            "declaration_choices",
            "model_property_declarations",
            "procedure_template_variables",
        ] {
            constrainer.allow_column(
                "boolean_state_without_time",
                TargetName::new(table, false),
                "archived",
            );
        }
        // `value_declarations_model_columns` and
        // `value_declarations_owner_presence` make every row naming a typing
        // declaration name an owner.
        constrainer.allow_foreign_key(
            "nullable_composite_foreign_key",
            TargetName::new("value_declarations", false),
            "value_declarations_typing_declaration_fkey",
        );
        for &(table, foreign_key, event, _reason) in ALLOWED_CASCADES {
            constrainer.allow_referential_action(
                "cascade_into_row_level_security_table",
                TargetName::new(table, false),
                foreign_key,
                event,
            );
        }
        // `asset_moves_checked` walks containment through `enclosing_assets()`,
        // the visibility helper the scope policies share, so the read scope
        // that filters the walk stays on the trigger path.
        constrainer.allow_table("authorization_in_trigger", TargetName::new("asset_moves", false));
        // A client names the asset of a binding, and `fill_procedure_asset()`
        // names it on the relatives of that binding that still name none.
        constrainer.allow_table(
            "definer_maintained_column_client_writable",
            TargetName::new("procedure_assets", false),
        );
        // A client starts, completes or aborts its run, and `guard_procedure()`
        // aborts the open children of an aborted run at the run's end time.
        constrainer.allow_table(
            "definer_maintained_column_client_writable",
            TargetName::new("procedures", false),
        );
        sql_procedure_rules::register_procedure_constraints(&mut constrainer);
        constrainer.diagnostics(&self.database)
    }
}

/// Documentation is optional in the APS schema.
const MISSING_DOC_RULES: [&str; 8] = [
    "missing_column_doc",
    "missing_function_doc",
    "missing_index_doc",
    "missing_sequence_doc",
    "missing_table_doc",
    "missing_trigger_doc",
    "missing_type_doc",
    "missing_view_doc",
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
        "procedure_template_step_alternatives",
        "A run may execute an alternative of a step of a shared template",
    ),
    (
        "procedure_template_origin_requirements",
        "A run checks the origin requirements of a shared template",
    ),
    (
        "procedure_template_parameters",
        "A value or a step parameter may name a parameter of a shared template",
    ),
    (
        "procedure_template_step_parameters",
        "A run reads the value a step of a shared template fixes for a parameter",
    ),
    (
        "value_declarations",
        "A variable, a value or a property may name a declaration of a shared model or template",
    ),
];

/// Referential actions that rewrite a row of a table under row-level
/// security, each with the owner row the rewritten row follows.
const ALLOWED_CASCADES: &[(&str, &str, ReferentialEvent, &str)] = &[
    (
        "declaration_choices",
        "declaration_choices_declaration_fkey",
        ReferentialEvent::Delete,
        "A choice is part of the declaration it lists a value of",
    ),
    (
        "declaration_choices",
        "declaration_choices_declaration_owner_fkey",
        ReferentialEvent::Delete,
        "A choice is part of the declaration it lists a value of",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_declaration_owner_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_namespace_id_id_archived_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_namespace_id_id_table_name_id_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_values",
        "model_property_values_namespace_id_id_table_name_id_fkey",
        ReferentialEvent::Delete,
        "A property value row specialises its value",
    ),
    (
        "photograph_models",
        "photograph_models_namespace_id_id_mime_type_organization_n_fkey",
        ReferentialEvent::Update,
        "A photograph model copies the MIME type of its digital model",
    ),
    (
        "procedure_template_argument_values",
        "procedure_template_argument_v_namespace_id_id_table_name_i_fkey",
        ReferentialEvent::Delete,
        "An argument value row specialises its value",
    ),
    (
        "procedure_template_constraint_argument_values",
        "procedure_template_constraint_namespace_id_id_table_name_i_fkey",
        ReferentialEvent::Delete,
        "A constraint argument value row specialises its value",
    ),
    (
        "procedure_template_constraint_arguments",
        "procedure_template_constraint_constraint_namespace_id_cons_fkey",
        ReferentialEvent::Delete,
        "An argument is part of its constraint",
    ),
    (
        "procedure_template_derived_arguments",
        "procedure_template_derived_arguments_derived_variable_fkey",
        ReferentialEvent::Delete,
        "An argument is part of its derived variable",
    ),
    (
        "procedure_template_derived_variables",
        "procedure_template_derived_variables_variable_fkey",
        ReferentialEvent::Delete,
        "A derived variable row specialises its declaration",
    ),
    (
        "procedure_template_origin_condition_arguments",
        "procedure_template_origin_con_condition_namespace_id_condi_fkey",
        ReferentialEvent::Delete,
        "An argument is part of its condition",
    ),
    (
        "procedure_template_origin_condition_values",
        "procedure_template_origin_con_namespace_id_id_table_name_i_fkey",
        ReferentialEvent::Delete,
        "A condition argument value row specialises its value",
    ),
    (
        "procedure_template_origin_conditions",
        "procedure_template_origin_con_requirement_namespace_id_req_fkey",
        ReferentialEvent::Delete,
        "A condition is part of its requirement",
    ),
    (
        "procedure_template_property_variables",
        "procedure_template_property_variables_variable_fkey",
        ReferentialEvent::Delete,
        "A property variable row specialises its declaration",
    ),
    (
        "procedure_template_rule_number_pairs",
        "procedure_template_rule_number_pairs_left_name_fkey",
        ReferentialEvent::Delete,
        "A pair records two names its rule reads",
    ),
    (
        "procedure_template_rule_number_pairs",
        "procedure_template_rule_number_pairs_right_name_fkey",
        ReferentialEvent::Delete,
        "A pair records two names its rule reads",
    ),
    (
        "procedure_template_rule_reads",
        "procedure_template_rule_reads_rule_namespace_id_rule_id_or_fkey",
        ReferentialEvent::Delete,
        "A read records a name its rule reads",
    ),
    (
        "procedure_template_step_edges",
        "procedure_template_step_edges_predecessor_step_namespace_i_fkey",
        ReferentialEvent::Update,
        "An edge copies the position of its predecessor step",
    ),
    (
        "procedure_template_step_edges",
        "procedure_template_step_edges_successor_step_namespace_id__fkey",
        ReferentialEvent::Update,
        "An edge copies the position of its successor step",
    ),
    (
        "procedure_template_variables",
        "procedure_template_variables_declaration_owner_fkey",
        ReferentialEvent::Delete,
        "A variable row specialises its declaration",
    ),
    (
        "procedure_template_variables",
        "procedure_template_variables_namespace_id_id_archived_fkey",
        ReferentialEvent::Delete,
        "A variable row specialises its declaration",
    ),
    (
        "procedure_template_variables",
        "procedure_template_variables_namespace_id_id_table_name_id_fkey",
        ReferentialEvent::Delete,
        "A variable row specialises its declaration",
    ),
    (
        "value_declarations",
        "value_declarations_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
        "A declaration belongs to the resource owning it",
    ),
    (
        "values",
        "values_organization_namespace_id_organization_id_resource__fkey",
        ReferentialEvent::Delete,
        "A value belongs to the resource owning it",
    ),
];
