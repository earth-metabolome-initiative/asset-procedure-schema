//! The `SQLippy` gate the APS schema passes before the builder generates
//! code from it.

use std::{collections::HashSet, path::Path, time::Duration};

use sql_traits::{
    prelude::ParserDB,
    structs::TargetName,
    traits::{ColumnLike, DatabaseLike, TableLike},
};
use sqlippy::prelude::{Constrainer, Error, ReferentialEvent};
use sqlparser::dialect::PostgreSqlDialect;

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
            .expect("a set expression")
            .with_set_within("authz.resources_with('reader')", "public.readable_templates()")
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
        // The `resources` delete verb governs every typed row.
        // The three update keys follow their parent's update permission.
        for &(table, foreign_key, event) in ALLOWED_CASCADES {
            constrainer.allow_referential_action(
                "cascade_into_row_level_security_table",
                TargetName::new(table, false),
                foreign_key,
                event,
            );
        }
        sql_procedure_rules::register_procedure_constraints(&mut constrainer);
        constrainer.diagnostics(&self.database)
    }
}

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

const ALLOWED_CASCADES: &[(&str, &str, ReferentialEvent)] = &[
    (
        "aliquoting_procedure_templates",
        "aliquoting_procedure_template_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "aliquoting_procedures",
        "aliquoting_procedures_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    ("asset_models", "asset_models_namespace_id_id_fkey", ReferentialEvent::Delete),
    (
        "asset_models",
        "asset_models_namespace_id_id_project_namespace_id_project__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "asset_models",
        "asset_models_organization_namespace_id_organization_id_nam_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "asset_moves",
        "asset_moves_contained_binding_namespace_id_contained_bindi_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "asset_moves",
        "asset_moves_holder_binding_namespace_id_holder_binding_id__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "asset_uses",
        "asset_uses_namespace_id_id_organization_namespace_id_organ_fkey",
        ReferentialEvent::Delete,
    ),
    ("assets", "assets_namespace_id_id_fkey", ReferentialEvent::Delete),
    (
        "assets",
        "assets_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "assets",
        "assets_organization_namespace_id_organization_id_namespace_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "ball_mill_machine_models",
        "ball_mill_machine_models_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "ball_mill_machines",
        "ball_mill_machines_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "ball_mill_procedure_templates",
        "ball_mill_procedure_templates_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "ball_mill_procedures",
        "ball_mill_procedures_organization_namespace_id_organizatio_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "bead_models",
        "bead_models_organization_namespace_id_organization_id_name_fkey",
        ReferentialEvent::Delete,
    ),
    ("brands", "brands_namespace_id_id_fkey", ReferentialEvent::Delete),
    (
        "brands",
        "brands_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "brands",
        "brands_organization_namespace_id_organization_id_namespace_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "camera_models",
        "camera_models_organization_namespace_id_organization_id_na_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "cameras",
        "cameras_organization_namespace_id_organization_id_namespac_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "centrifuge_models",
        "centrifuge_models_organization_namespace_id_organization_i_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "centrifuge_procedure_templates",
        "centrifuge_procedure_template_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "centrifuge_procedures",
        "centrifuge_procedures_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "centrifuges",
        "centrifuges_organization_namespace_id_organization_id_name_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_ball_mill_machine_lots",
        "commercial_ball_mill_machine_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_ball_mill_machine_models",
        "commercial_ball_mill_machine__organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_camera_lots",
        "commercial_camera_lots_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_camera_models",
        "commercial_camera_models_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_centrifuge_lots",
        "commercial_centrifuge_lots_organization_namespace_id_organ_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_centrifuge_models",
        "commercial_centrifuge_models_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_freeze_dryer_lots",
        "commercial_freeze_dryer_lots_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_freeze_dryer_models",
        "commercial_freeze_dryer_model_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_freezer_lots",
        "commercial_freezer_lots_organization_namespace_id_organiza_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_freezer_models",
        "commercial_freezer_models_organization_namespace_id_organi_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_geopositioning_device_lots",
        "commercial_geopositioning_de_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_geopositioning_device_models",
        "commercial_geopositioning_dev_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_marker_lots",
        "commercial_marker_lots_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_marker_models",
        "commercial_marker_models_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_mass_spectrometer_lots",
        "commercial_mass_spectrometer_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_mass_spectrometer_models",
        "commercial_mass_spectrometer__organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_personal_protective_equipment_lots",
        "commercial_personal_protecti_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_personal_protective_equipment_models",
        "commercial_personal_protectiv_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_phone_device_lots",
        "commercial_phone_device_lots_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_phone_device_models",
        "commercial_phone_device_model_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_pipette_tip_lots",
        "commercial_pipette_tip_lots_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_pipette_tip_models",
        "commercial_pipette_tip_models_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_product_lots",
        "commercial_product_lots_namespace_id_id_project_namespace__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_product_lots",
        "commercial_product_lots_organization_namespace_id_organiza_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_products",
        "commercial_products_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_volume_measuring_device_lots",
        "commercial_volume_measuring__organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_volume_measuring_device_models",
        "commercial_volume_measuring_d_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_weighing_device_lots",
        "commercial_weighing_device_lo_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "commercial_weighing_device_models",
        "commercial_weighing_device_mo_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_compatibility_rules",
        "container_compatibility_rules_namespace_id_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_compatibility_rules",
        "container_compatibility_rules_namespace_id_id_project_name_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_compatibility_rules",
        "container_compatibility_rule_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "container_models",
        "container_models_organization_namespace_id_organization_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_occupancies",
        "container_occupancies_contained_binding_namespace_id_conta_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_occupancies",
        "container_occupancies_holder_binding_namespace_id_holder_b_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_sealer_models",
        "container_sealer_models_organization_namespace_id_organiza_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_sealing_procedure_templates",
        "container_sealing_procedure_t_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "container_sealing_procedures",
        "container_sealing_procedures_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "containers",
        "containers_organization_namespace_id_organization_id_names_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "digital_asset_models",
        "digital_asset_models_organization_namespace_id_organizatio_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "digital_assets",
        "digital_assets_organization_namespace_id_organization_id_n_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "disposal_procedure_templates",
        "disposal_procedure_templates_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "disposal_procedures",
        "disposal_procedures_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "fractioning_procedure_templates",
        "fractioning_procedure_templat_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "fractioning_procedures",
        "fractioning_procedures_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freeze_dryer_models",
        "freeze_dryer_models_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freeze_dryers",
        "freeze_dryers_organization_namespace_id_organization_id_na_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freeze_drying_procedure_templates",
        "freeze_drying_procedure_templ_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freeze_drying_procedures",
        "freeze_drying_procedures_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freezer_models",
        "freezer_models_organization_namespace_id_organization_id_n_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freezers",
        "freezers_organization_namespace_id_organization_id_namespa_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freezing_procedure_templates",
        "freezing_procedure_templates_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "freezing_procedures",
        "freezing_procedures_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "geopositioning_device_models",
        "geopositioning_device_models_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "geopositioning_devices",
        "geopositioning_devices_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "geopositioning_procedure_templates",
        "geopositioning_procedure_temp_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "geopositioning_procedures",
        "geopositioning_procedures_organization_namespace_id_organi_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "harvesting_procedure_templates",
        "harvesting_procedure_template_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "harvesting_procedures",
        "harvesting_procedures_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "marker_models",
        "marker_models_organization_namespace_id_organization_id_na_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "markers",
        "markers_organization_namespace_id_organization_id_namespac_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "mass_spectrometer_models",
        "mass_spectrometer_models_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "mass_spectrometers",
        "mass_spectrometers_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "move_exits",
        "move_exits_contained_binding_namespace_id_contained_bindin_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "move_exits",
        "move_exits_holder_binding_namespace_id_holder_binding_id_o_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "packaging_models",
        "packaging_models_organization_namespace_id_organization_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "packaging_procedure_templates",
        "packaging_procedure_templates_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "packaging_procedures",
        "packaging_procedures_organization_namespace_id_organizatio_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "panel_models",
        "panel_models_organization_namespace_id_organization_id_nam_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "panels",
        "panels_organization_namespace_id_organization_id_namespace_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "personal_protective_equipment_models",
        "personal_protective_equipment_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "personal_protective_equipments",
        "personal_protective_equipmen_organization_namespace_id_or_fkey1",
        ReferentialEvent::Delete,
    ),
    (
        "phone_device_models",
        "phone_device_models_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "phone_devices",
        "phone_devices_organization_namespace_id_organization_id_na_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "photograph_models",
        "photograph_models_namespace_id_id_mime_type_organization_n_fkey",
        ReferentialEvent::Update,
    ),
    (
        "photograph_models",
        "photograph_models_organization_namespace_id_organization_i_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "photograph_procedure_templates",
        "photograph_procedure_template_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "photograph_procedures",
        "photograph_procedures_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "photographs",
        "photographs_organization_namespace_id_organization_id_name_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "physical_asset_models",
        "physical_asset_models_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "physical_assets",
        "physical_assets_organization_namespace_id_organization_id__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "pipette_tip_models",
        "pipette_tip_models_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "pipette_tips",
        "pipette_tips_organization_namespace_id_organization_id_nam_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "pouring_procedure_templates",
        "pouring_procedure_templates_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "pouring_procedures",
        "pouring_procedures_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "procedure_template_step_edges",
        "procedure_template_step_edges_predecessor_step_namespace_i_fkey",
        ReferentialEvent::Update,
    ),
    (
        "procedure_template_step_edges",
        "procedure_template_step_edges_successor_step_namespace_id__fkey",
        ReferentialEvent::Update,
    ),
    ("procedure_templates", "procedure_templates_namespace_id_id_fkey", ReferentialEvent::Delete),
    (
        "procedure_templates",
        "procedure_templates_namespace_id_id_project_namespace_id_p_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "procedure_templates",
        "procedure_templates_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "procedures",
        "procedures_namespace_id_id_project_namespace_id_project_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "procedures",
        "procedures_organization_namespace_id_organization_id_names_fkey",
        ReferentialEvent::Delete,
    ),
    ("procedures", "procedures_namespace_id_id_fkey", ReferentialEvent::Delete),
    (
        "retrieval_procedure_templates",
        "retrieval_procedure_templates_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "retrieval_procedures",
        "retrieval_procedures_organization_namespace_id_organizatio_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "sample_models",
        "sample_models_organization_namespace_id_organization_id_na_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "sample_source_models",
        "sample_source_models_organization_namespace_id_organizatio_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "sample_sources",
        "sample_sources_organization_namespace_id_organization_id_n_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "samples",
        "samples_organization_namespace_id_organization_id_namespac_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "storage_procedure_templates",
        "storage_procedure_templates_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "storage_procedures",
        "storage_procedures_organization_namespace_id_organization__fkey",
        ReferentialEvent::Delete,
    ),
    (
        "supernatant_procedure_templates",
        "supernatant_procedure_templat_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "supernatant_procedures",
        "supernatant_procedures_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "volume_measuring_device_models",
        "volume_measuring_device_model_organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "volume_measuring_devices",
        "volume_measuring_devices_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "volumetric_container_models",
        "volumetric_container_models_organization_namespace_id_orga_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "volumetric_containers",
        "volumetric_containers_organization_namespace_id_organizati_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighed_container_models",
        "weighed_container_models_organization_namespace_id_organiz_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighed_volumetric_container_models",
        "weighed_volumetric_container__organization_namespace_id_or_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighing_device_models",
        "weighing_device_models_organization_namespace_id_organizat_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighing_devices",
        "weighing_devices_organization_namespace_id_organization_id_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighing_procedure_templates",
        "weighing_procedure_templates_organization_namespace_id_org_fkey",
        ReferentialEvent::Delete,
    ),
    (
        "weighing_procedures",
        "weighing_procedures_organization_namespace_id_organization_fkey",
        ReferentialEvent::Delete,
    ),
];
