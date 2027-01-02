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
        for (table, namespace, id) in RESIDUAL_KEYS {
            for role in ["writer", "admin"] {
                deployment = deployment
                    .with_readable_rows(
                        "public",
                        *table,
                        &format!("({namespace}, {id}) IN (SELECT * FROM authz.residual_read_resources('{role}', true))"),
                    )
                    .expect("a readable rows condition");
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
        // Decision F8 states the unit rule and the ratio scale of number
        // parameters alone.
        constrainer.allow_table(
            "nullable_attribute_group",
            TargetName::new("catalog_function_parameters", false),
        );
        // A foreign key skips a `NULL`, so a declaration without a unit is
        // keyed by the empty text, which `unit` itself refuses.
        for table in [
            "value_declarations",
            "catalog_function_parameters",
            "procedure_template_property_variables",
        ] {
            constrainer.allow_column(
                "empty_text_allowed",
                TargetName::new(table, false),
                "unit_text",
            );
        }
        // The kinds are rows of `value_kinds`, and the foreign key into
        // `value_declarations` compares this column with their text.
        constrainer.allow_column(
            "closed_set_as_text",
            TargetName::new("procedure_template_property_variables", false),
            "asset_variable_kind_id",
        );
        // Without this column a project could own a declaration.
        constrainer.allow_column(
            "homogeneous_column",
            TargetName::new("value_declarations", false),
            "owner_kind",
        );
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
        // `value_declarations_model_columns` with
        // `value_declarations_owner_presence`, and
        // `value_declarations_placed_into_owner` and
        // `value_declarations_retrieved_from_owner`, make every row naming a
        // typing, placing or retrieving declaration name an owner.
        for foreign_key in [
            "value_declarations_typing_declaration_fkey",
            "value_declarations_placed_into_declaration_fkey",
            "value_declarations_retrieved_from_declaration_fkey",
        ] {
            constrainer.allow_foreign_key(
                "nullable_composite_foreign_key",
                TargetName::new("value_declarations", false),
                foreign_key,
            );
        }
        // Both columns are generated from one `CASE` over `organization_id`, so
        // they are `NULL` together.
        constrainer.allow_foreign_key(
            "nullable_composite_foreign_key",
            TargetName::new("value_declarations", false),
            "value_declarations_catalog_function_fkey",
        );
        // Decision K1 keys the live template of a copy through this constant
        // kind, so the foreign key reaches only live rows.
        constrainer.allow_column(
            "homogeneous_column",
            TargetName::new("procedure_templates", false),
            "live_kind",
        );
        // The self-reference of a drawing row through this constant keeps a
        // `front` row on every model with drawings. The primary key leads with
        // the model, which has at most one row per view.
        constrainer.allow_column(
            "homogeneous_column",
            TargetName::new("asset_model_drawings", false),
            "front_view_id",
        );
        constrainer.allow_foreign_key(
            "unindexed_foreign_key",
            TargetName::new("asset_model_drawings", false),
            "asset_model_drawings_front_fkey",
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
        // `flag_unblinded_value()` names a recorder through a definer function
        // that any client may call, which itself refuses a run its caller does
        // not write.
        constrainer
            .allow_table("authorization_in_trigger", TargetName::new("procedure_values", false));
        // `check_followed_inputs()` requires the derived values of the runs its
        // caller writes alone, so it asks which runs those are.
        constrainer.allow_table(
            "authorization_in_trigger",
            TargetName::new("procedure_stop_reversals", false),
        );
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
        // A client names the asset of a recorded value, and
        // `fill_value_asset()` names it on the values that inherit from it or
        // that it inherits.
        constrainer.allow_table(
            "definer_maintained_column_client_writable",
            TargetName::new("values", false),
        );
        // A run reads every version of every output its calls hand up, so each
        // run is paired with all the bindings of its call. It also reads every
        // property its template names, from the asset it holds or a model
        // above, and holds its sample under every role its call binds. Every
        // input of a run is paired with the binding or the fixed argument of
        // its call. The batches of a run are the collections of every step of
        // its template. A decision is paired with the rule of every alternative
        // of its step, and a value a rule read with the versions after it. A
        // step is paired with the failure statement of its template. A run
        // reads the sample it is for under every variable its call binds it to.
        // A run is paired with every time limit of its template. A model takes
        // every view of an ancestor that many models descend from.
        for view in [
            "asset_model_views",
            "frame_values_depth_0",
            "frame_values_depth_1",
            "frame_values_depth_2",
            "frame_values_depth_3",
            "frame_values_depth_4",
            "frame_values_read",
            "held_assets",
            "instructed_values",
            "procedure_decision_flags",
            "procedure_decision_frames",
            "procedure_decision_rules",
            "recorded_readings",
            "procedure_template_failure_steps",
            "sample_step_batch_values",
            "sample_step_batches",
            "sample_time_limits",
        ] {
            constrainer.allow_view("join_on_non_key_columns", TargetName::new(view, false));
        }
        // An origin run is read under every variable of its template, and its
        // outputs climb every binding of its call.
        constrainer
            .allow_function("join_on_non_key_columns", TargetName::new("origin_misses", false));
        // `recomputed_values()` walks the derived variables of one template,
        // a handful of rows it collects before the walk.
        constrainer.allow_function(
            "unindexed_recursive_join",
            TargetName::new("recomputed_values", false),
        );
        // Its `means` must keep one row per variable and pass, so that its
        // `UNION` never tells two rows apart by their mean alone.
        constrainer
            .allow_function("computed_float_equality", TargetName::new("recomputed_values", false));
        // A run may execute a template another organization shares, so the
        // organizations of the two differ. The run names its template by key.
        for function in ["recomputed_values", "reads_as_empty"] {
            constrainer.allow_function("cross_tenant_cap", TargetName::new(function, false));
        }
        constrainer.allow_function(
            "cross_tenant_cap",
            TargetName::new("require_derived_values", false).with_schema("authz", false),
        );
        // An input keeps its origin while it holds exactly the passed number,
        // and `equals` compares with exactly the number the template states.
        constrainer.allow_view("float_equality", TargetName::new("passed_values", false));
        constrainer.allow_function("float_equality", TargetName::new("constraint_holds", false));
        // Callers judge with the runs they read, and this function stores what
        // they found. It runs in a trigger alone and flags a run its caller
        // writes.
        constrainer.allow_function(
            "exposed_definer_over_protected_table",
            TargetName::new("flag_origin_miss", false).with_schema("authz", false),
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
    ("drawings", "A model may be shown by a drawing another organization shares"),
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

/// The key of the resource each table's `SELECT` policy tests against the
/// residual reader set. A resource in the residual writer or admin set and
/// missing from the reader set belongs to an organization whose resources of
/// that kind the caller reads, so the organization arm of the policy shows the
/// row. That holds because foreign keys and checks tie each key to a resource
/// of the kind the policy tests, in the organization the row carries.
const RESIDUAL_KEYS: &[(&str, &str, &str)] = &[
    ("aliquoting_procedure_templates", "namespace_id", "id"),
    ("aliquoting_procedures", "namespace_id", "id"),
    ("asset_lifecycle_facts", "asset_namespace_id", "asset_id"),
    ("asset_model_ancestors", "descendant_model_namespace_id", "descendant_model_id"),
    ("asset_model_drawings", "asset_model_namespace_id", "asset_model_id"),
    ("asset_models", "namespace_id", "id"),
    ("asset_models", "project_namespace_id", "project_id"),
    ("asset_property_values", "asset_namespace_id", "asset_id"),
    ("assets", "namespace_id", "id"),
    ("assets", "project_namespace_id", "project_id"),
    ("ball_mill_machine_models", "namespace_id", "id"),
    ("ball_mill_machines", "namespace_id", "id"),
    ("ball_mill_procedure_templates", "namespace_id", "id"),
    ("ball_mill_procedures", "namespace_id", "id"),
    ("bead_models", "namespace_id", "id"),
    ("brands", "namespace_id", "id"),
    ("brands", "project_namespace_id", "project_id"),
    ("camera_models", "namespace_id", "id"),
    ("cameras", "namespace_id", "id"),
    ("centrifuge_models", "namespace_id", "id"),
    ("centrifuge_procedure_templates", "namespace_id", "id"),
    ("centrifuge_procedures", "namespace_id", "id"),
    ("centrifuges", "namespace_id", "id"),
    ("commercial_ball_mill_machine_lots", "namespace_id", "id"),
    ("commercial_ball_mill_machine_models", "namespace_id", "id"),
    ("commercial_camera_lots", "namespace_id", "id"),
    ("commercial_camera_models", "namespace_id", "id"),
    ("commercial_centrifuge_lots", "namespace_id", "id"),
    ("commercial_centrifuge_models", "namespace_id", "id"),
    ("commercial_freeze_dryer_lots", "namespace_id", "id"),
    ("commercial_freeze_dryer_models", "namespace_id", "id"),
    ("commercial_freezer_lots", "namespace_id", "id"),
    ("commercial_freezer_models", "namespace_id", "id"),
    ("commercial_geopositioning_device_lots", "namespace_id", "id"),
    ("commercial_geopositioning_device_models", "namespace_id", "id"),
    ("commercial_marker_lots", "namespace_id", "id"),
    ("commercial_marker_models", "namespace_id", "id"),
    ("commercial_mass_spectrometer_lots", "namespace_id", "id"),
    ("commercial_mass_spectrometer_models", "namespace_id", "id"),
    ("commercial_personal_protective_equipment_lots", "namespace_id", "id"),
    ("commercial_personal_protective_equipment_models", "namespace_id", "id"),
    ("commercial_phone_device_lots", "namespace_id", "id"),
    ("commercial_phone_device_models", "namespace_id", "id"),
    ("commercial_pipette_tip_lots", "namespace_id", "id"),
    ("commercial_pipette_tip_models", "namespace_id", "id"),
    ("commercial_product_lots", "namespace_id", "id"),
    ("commercial_product_lots", "project_namespace_id", "project_id"),
    ("commercial_products", "namespace_id", "id"),
    ("commercial_volume_measuring_device_lots", "namespace_id", "id"),
    ("commercial_volume_measuring_device_models", "namespace_id", "id"),
    ("commercial_weighing_device_lots", "namespace_id", "id"),
    ("commercial_weighing_device_models", "namespace_id", "id"),
    ("container_compatibility_rules", "namespace_id", "id"),
    ("container_compatibility_rules", "project_namespace_id", "project_id"),
    ("container_models", "namespace_id", "id"),
    ("container_sealer_models", "namespace_id", "id"),
    ("container_sealing_procedure_templates", "namespace_id", "id"),
    ("container_sealing_procedures", "namespace_id", "id"),
    ("containers", "namespace_id", "id"),
    ("coolant_models", "namespace_id", "id"),
    ("declaration_choices", "resource_namespace_id", "resource_id"),
    ("digital_asset_models", "namespace_id", "id"),
    ("digital_assets", "namespace_id", "id"),
    ("disposal_procedure_templates", "namespace_id", "id"),
    ("disposal_procedures", "namespace_id", "id"),
    ("drawings", "namespace_id", "id"),
    ("drawings", "project_namespace_id", "project_id"),
    ("fractioning_procedure_templates", "namespace_id", "id"),
    ("fractioning_procedures", "namespace_id", "id"),
    ("freeze_dryer_models", "namespace_id", "id"),
    ("freeze_dryers", "namespace_id", "id"),
    ("freeze_drying_procedure_templates", "namespace_id", "id"),
    ("freeze_drying_procedures", "namespace_id", "id"),
    ("freezer_models", "namespace_id", "id"),
    ("freezers", "namespace_id", "id"),
    ("freezing_procedure_templates", "namespace_id", "id"),
    ("freezing_procedures", "namespace_id", "id"),
    ("geopositioning_device_models", "namespace_id", "id"),
    ("geopositioning_devices", "namespace_id", "id"),
    ("geopositioning_procedure_templates", "namespace_id", "id"),
    ("geopositioning_procedures", "namespace_id", "id"),
    ("harvesting_procedure_templates", "namespace_id", "id"),
    ("harvesting_procedures", "namespace_id", "id"),
    ("marker_models", "namespace_id", "id"),
    ("markers", "namespace_id", "id"),
    ("mass_spectrometer_models", "namespace_id", "id"),
    ("mass_spectrometers", "namespace_id", "id"),
    ("model_property_declarations", "model_namespace_id", "model_id"),
    ("model_property_values", "asset_model_namespace_id", "asset_model_id"),
    ("packaging_models", "namespace_id", "id"),
    ("packaging_procedure_templates", "namespace_id", "id"),
    ("packaging_procedures", "namespace_id", "id"),
    ("panel_models", "namespace_id", "id"),
    ("panels", "namespace_id", "id"),
    ("personal_protective_equipment_models", "namespace_id", "id"),
    ("personal_protective_equipments", "namespace_id", "id"),
    ("phone_device_models", "namespace_id", "id"),
    ("phone_devices", "namespace_id", "id"),
    ("photograph_models", "namespace_id", "id"),
    ("photograph_procedure_templates", "namespace_id", "id"),
    ("photograph_procedures", "namespace_id", "id"),
    ("photographs", "namespace_id", "id"),
    ("physical_asset_models", "namespace_id", "id"),
    ("physical_assets", "namespace_id", "id"),
    ("pipette_tip_models", "namespace_id", "id"),
    ("pipette_tips", "namespace_id", "id"),
    ("pouring_procedure_templates", "namespace_id", "id"),
    ("pouring_procedures", "namespace_id", "id"),
    ("procedure_assets", "procedure_namespace_id", "procedure_id"),
    ("procedure_bound_values", "procedure_namespace_id", "procedure_id"),
    ("procedure_decisions", "parent_procedure_namespace_id", "parent_procedure_id"),
    ("procedure_load_samples", "load_resource_namespace_id", "load_resource_id"),
    ("procedure_origin_deviations", "procedure_namespace_id", "procedure_id"),
    ("procedure_origin_flags", "procedure_namespace_id", "procedure_id"),
    ("procedure_parameter_values", "procedure_namespace_id", "procedure_id"),
    ("procedure_step_stops", "parent_procedure_namespace_id", "parent_procedure_id"),
    ("procedure_template_argument_values", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_call_bindings", "parent_template_namespace_id", "parent_template_id"),
    (
        "procedure_template_constraint_argument_values",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    (
        "procedure_template_constraint_arguments",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    ("procedure_template_constraints", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_template_derived_arguments", "resource_namespace_id", "resource_id"),
    ("procedure_template_derived_variables", "resource_namespace_id", "resource_id"),
    (
        "procedure_template_origin_condition_arguments",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    (
        "procedure_template_origin_condition_values",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    (
        "procedure_template_origin_conditions",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    (
        "procedure_template_origin_requirements",
        "procedure_template_namespace_id",
        "procedure_template_id",
    ),
    ("procedure_template_parameters", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_template_property_variables", "resource_namespace_id", "resource_id"),
    ("procedure_template_rules", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_template_slot_bindings", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_slots", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_template_statements", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_template_step_alternatives", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_step_edges", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_step_parameters", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_step_time_limits", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_steps", "parent_template_namespace_id", "parent_template_id"),
    ("procedure_template_variables", "procedure_template_namespace_id", "procedure_template_id"),
    ("procedure_templates", "namespace_id", "id"),
    ("procedure_templates", "project_namespace_id", "project_id"),
    ("procedure_value_corrections", "procedure_namespace_id", "procedure_id"),
    ("procedures", "namespace_id", "id"),
    ("procedures", "project_namespace_id", "project_id"),
    ("retrieval_procedure_templates", "namespace_id", "id"),
    ("retrieval_procedures", "namespace_id", "id"),
    ("sample_models", "namespace_id", "id"),
    ("sample_source_models", "namespace_id", "id"),
    ("sample_sources", "namespace_id", "id"),
    ("samples", "namespace_id", "id"),
    ("storage_procedure_templates", "namespace_id", "id"),
    ("storage_procedures", "namespace_id", "id"),
    ("supernatant_procedure_templates", "namespace_id", "id"),
    ("supernatant_procedures", "namespace_id", "id"),
    ("procedure_values", "procedure_namespace_id", "procedure_id"),
    ("value_declarations", "owner_namespace_id", "owner_id"),
    ("value_deviations", "resource_namespace_id", "resource_id"),
    ("values", "resource_namespace_id", "resource_id"),
    ("volume_measuring_device_models", "namespace_id", "id"),
    ("volume_measuring_devices", "namespace_id", "id"),
    ("volumetric_container_models", "namespace_id", "id"),
    ("volumetric_containers", "namespace_id", "id"),
    ("weighed_container_models", "namespace_id", "id"),
    ("weighed_volumetric_container_models", "namespace_id", "id"),
    ("weighing_device_models", "namespace_id", "id"),
    ("weighing_devices", "namespace_id", "id"),
    ("weighing_procedure_templates", "namespace_id", "id"),
    ("weighing_procedures", "namespace_id", "id"),
];

/// Referential actions that rewrite a row of a table under row-level
/// security, each with the owner row the rewritten row follows.
const ALLOWED_CASCADES: &[(&str, &str, ReferentialEvent, &str)] = &[
    (
        "asset_collection_elements",
        "asset_collection_elements_organization_namespace_id_organi_fkey",
        ReferentialEvent::Delete,
        "An element belongs to the resource owning its collection",
    ),
    (
        "asset_models",
        "asset_models_namespace_id_id_project_namespace_id_project__fkey",
        ReferentialEvent::Update,
        "A model copies the project its resource sits in",
    ),
    (
        "asset_property_values",
        "asset_property_values_value_fkey",
        ReferentialEvent::Delete,
        "A property value row specialises its value",
    ),
    (
        "asset_value_inheritances",
        "asset_value_inheritances_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
        "An inheritance belongs to the resource owning the inheriting value",
    ),
    (
        "assets",
        "assets_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Update,
        "An asset copies the project its resource sits in",
    ),
    (
        "brands",
        "brands_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Update,
        "A brand copies the project its resource sits in",
    ),
    (
        "commercial_product_lots",
        "commercial_product_lots_namespace_id_id_project_namespace__fkey",
        ReferentialEvent::Update,
        "A lot copies the project its resource sits in",
    ),
    (
        "container_compatibility_rules",
        "container_compatibility_rules_namespace_id_id_project_name_fkey",
        ReferentialEvent::Update,
        "A compatibility rule copies the project its resource sits in",
    ),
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
        "drawing_pose_requests",
        "drawing_pose_requests_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
        "A request asks for poses its organization alone reads",
    ),
    (
        "drawings",
        "drawings_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Update,
        "A drawing copies the project its resource sits in",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_declaration_owner_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_declaration_archived_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_declarations",
        "model_property_declarations_declaration_table_fkey",
        ReferentialEvent::Delete,
        "A property row specialises its declaration",
    ),
    (
        "model_property_values",
        "model_property_values_value_fkey",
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
        "procedure_load_samples",
        "procedure_load_samples_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
        "A sample of a load belongs to the run holding the load",
    ),
    (
        "procedure_origin_deviations",
        "procedure_origin_deviations_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
        "The reason of a missed origin belongs to its run",
    ),
    (
        "procedure_template_argument_values",
        "procedure_template_argument_values_value_fkey",
        ReferentialEvent::Delete,
        "An argument value row specialises its value",
    ),
    (
        "procedure_template_constraint_argument_values",
        "procedure_template_constraint_argument_values_value_fkey",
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
        "procedure_template_origin_condition_values_value_fkey",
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
        "procedure_template_rule_reads_rule_fkey",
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
        "procedure_template_variables_declaration_archived_fkey",
        ReferentialEvent::Delete,
        "A variable row specialises its declaration",
    ),
    (
        "procedure_template_variables",
        "procedure_template_variables_declaration_table_fkey",
        ReferentialEvent::Delete,
        "A variable row specialises its declaration",
    ),
    (
        "procedure_templates",
        "procedure_templates_organization_namespace_id_organization_fkey",
        ReferentialEvent::Update,
        "A template copies the project its live resource sits in",
    ),
    (
        "procedure_value_corrections",
        "procedure_value_corrections_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
        "A correction belongs to the run whose value it explains",
    ),
    (
        "procedure_values",
        "procedure_values_value_fkey",
        ReferentialEvent::Delete,
        "A recorded value row specialises its value",
    ),
    (
        "procedures",
        "procedures_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Update,
        "A procedure copies the project its resource sits in",
    ),
    (
        "value_declarations",
        "value_declarations_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
        "A declaration belongs to the resource owning it",
    ),
    (
        "value_deviations",
        "value_deviations_organization_namespace_id_organization_id_fkey",
        ReferentialEvent::Delete,
        "A deviation belongs to the resource owning its value",
    ),
    (
        "values",
        "values_organization_namespace_id_organization_id_resource__fkey",
        ReferentialEvent::Delete,
        "A value belongs to the resource owning it",
    ),
    (
        "values",
        "values_organization_namespace_id_organization_id_resource__fkey",
        ReferentialEvent::Update,
        "A value copies the archive state of the resource owning it",
    ),
];
