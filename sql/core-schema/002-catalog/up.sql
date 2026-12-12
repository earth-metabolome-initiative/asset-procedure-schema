-- Functions the APS owner role creates start without `EXECUTE` for PUBLIC,
-- as those the migration role creates do under connetto's default revoke.
ALTER DEFAULT PRIVILEGES FOR ROLE aps_writer REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;

-- The APS owner role rewrites and removes no row of connetto's audit trail.
REVOKE UPDATE, DELETE, TRUNCATE ON account_events FROM aps_writer;

-- Names of the APS tables, the values a `table_name_id` column holds.
CREATE TYPE public.table_kind AS ENUM (
    'aliquoting_procedure_templates',
    'aliquoting_procedures',
    'asset_lifecycle_facts',
    'asset_model_ancestors',
    'asset_models',
    'asset_move_kinds',
    'asset_moves',
    'asset_uses',
    'assets',
    'ball_mill_machine_models',
    'ball_mill_machines',
    'ball_mill_procedure_templates',
    'ball_mill_procedures',
    'bead_models',
    'brands',
    'camera_models',
    'cameras',
    'centrifuge_models',
    'centrifuge_procedure_templates',
    'centrifuge_procedures',
    'centrifuges',
    'commercial_ball_mill_machine_lots',
    'commercial_ball_mill_machine_models',
    'commercial_camera_lots',
    'commercial_camera_models',
    'commercial_centrifuge_lots',
    'commercial_centrifuge_models',
    'commercial_freeze_dryer_lots',
    'commercial_freeze_dryer_models',
    'commercial_freezer_lots',
    'commercial_freezer_models',
    'commercial_geopositioning_device_lots',
    'commercial_geopositioning_device_models',
    'commercial_marker_lots',
    'commercial_marker_models',
    'commercial_mass_spectrometer_lots',
    'commercial_mass_spectrometer_models',
    'commercial_personal_protective_equipment_lots',
    'commercial_personal_protective_equipment_models',
    'commercial_phone_device_lots',
    'commercial_phone_device_models',
    'commercial_pipette_tip_lots',
    'commercial_pipette_tip_models',
    'commercial_product_lots',
    'commercial_products',
    'commercial_volume_measuring_device_lots',
    'commercial_volume_measuring_device_models',
    'commercial_weighing_device_lots',
    'commercial_weighing_device_models',
    'container_compatibility_rules',
    'container_models',
    'container_occupancies',
    'container_sealer_models',
    'container_sealing_procedure_templates',
    'container_sealing_procedures',
    'containers',
    'coolant_models',
    'digital_asset_models',
    'digital_assets',
    'disposal_procedure_templates',
    'disposal_procedures',
    'drawings',
    'fractioning_procedure_templates',
    'fractioning_procedures',
    'freeze_dryer_models',
    'freeze_dryers',
    'freeze_drying_procedure_templates',
    'freeze_drying_procedures',
    'freezer_models',
    'freezers',
    'freezing_procedure_templates',
    'freezing_procedures',
    'geopositioning_device_models',
    'geopositioning_devices',
    'geopositioning_procedure_templates',
    'geopositioning_procedures',
    'harvesting_procedure_templates',
    'harvesting_procedures',
    'marker_models',
    'markers',
    'mass_spectrometer_models',
    'mass_spectrometers',
    'move_exits',
    'packaging_models',
    'packaging_procedure_templates',
    'packaging_procedures',
    'panel_models',
    'panels',
    'personal_protective_equipment_models',
    'personal_protective_equipments',
    'phone_device_models',
    'phone_devices',
    'photograph_models',
    'photograph_procedure_templates',
    'photograph_procedures',
    'photographs',
    'physical_asset_models',
    'physical_assets',
    'pipette_tip_models',
    'pipette_tips',
    'pouring_procedure_templates',
    'pouring_procedures',
    'procedure_asset_choice_inputs',
    'procedure_asset_choices',
    'procedure_asset_outcome_inputs',
    'procedure_asset_outcomes',
    'procedure_assets',
    'procedure_parameter_values',
    'procedure_template_decision_variables',
    'procedure_template_parameters',
    'procedure_template_slot_bindings',
    'procedure_template_slots',
    'procedure_template_step_alternatives',
    'procedure_template_step_edges',
    'procedure_template_step_parameters',
    'procedure_template_steps',
    'procedure_templates',
    'procedures',
    'retrieval_procedure_templates',
    'retrieval_procedures',
    'sample_models',
    'sample_source_models',
    'sample_sources',
    'samples',
    'storage_procedure_templates',
    'storage_procedures',
    'supernatant_procedure_templates',
    'supernatant_procedures',
    'volume_measuring_device_models',
    'volume_measuring_devices',
    'volumetric_container_models',
    'volumetric_containers',
    'weighed_container_models',
    'weighed_volumetric_container_models',
    'weighing_device_models',
    'weighing_devices',
    'weighing_procedure_templates',
    'weighing_procedures'
);

-- Registry of APS tables, named by the `table_name_id` column of every root row
-- so a client can resolve the most concrete table holding a `resource`.
CREATE TABLE table_names (
    -- Name of the APS table.
    id public.table_kind PRIMARY KEY,
    -- Table holding the instances of an asset model or procedure template
    -- table's rows, the asset table whose model column references the model
    -- table or the procedure table of a procedure template table. NULL for
    -- every other table. The slice creating the instance table seeds it.
    instance_table_name_id public.table_kind REFERENCES table_names (id)
);
-- Supports lookups by `instance_table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON table_names (instance_table_name_id);

-- Reflexive transitive closure of the APS table tree, one row for a table and
-- every table it extends, so a row of a subtype table can be checked against
-- the `table_name_id` of its root row. Each slice seeds the rows of the
-- tables it creates.
CREATE TABLE table_name_ancestors (
    -- Table whose ancestors the row lists.
    descendant_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    -- Table the descendant extends, or the descendant itself.
    ancestor_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    PRIMARY KEY (descendant_table_name_id, ancestor_table_name_id)
);
-- Supports lookups by `ancestor_table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON table_name_ancestors (ancestor_table_name_id);

-- Tables whose rows a model of another table may name as its parent model
-- without extending them, such as the product a lot model belongs to. A
-- model's parent sits on the model's table, a table it extends, or an
-- admitted parent table of one of those or a table extending it. Each slice
-- seeds the rows of the tables it creates.
CREATE TABLE table_name_admitted_parents (
    -- Table of the model naming the parent.
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    -- Table the parent model may sit on.
    parent_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    PRIMARY KEY (table_name_id, parent_table_name_id)
);
-- Supports lookups by `parent_table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON table_name_admitted_parents (parent_table_name_id);

-- The table an asset or procedure of a row of `model_table` names, the most
-- concrete instance table of `model_table` or a table it extends, since the
-- foreign key of an instance table admits models of every table extending
-- its model table. NULL when no such table extends all the others.
CREATE FUNCTION instance_table_name(model_table public.table_kind) RETURNS public.table_kind
LANGUAGE plpgsql STABLE SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    candidate_count BIGINT;
    candidate_table public.table_kind;
BEGIN
    SELECT count(DISTINCT candidate.instance_table_name_id), min(candidate.instance_table_name_id)
    INTO candidate_count, candidate_table
    FROM public.table_name_ancestors path
    JOIN public.table_names candidate ON candidate.id = path.ancestor_table_name_id
    WHERE path.descendant_table_name_id = model_table AND candidate.instance_table_name_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.table_name_ancestors other_path
        JOIN public.table_names other ON other.id = other_path.ancestor_table_name_id
        JOIN public.table_name_ancestors deeper ON deeper.descendant_table_name_id = other.instance_table_name_id
        WHERE other_path.descendant_table_name_id = model_table
            AND deeper.ancestor_table_name_id = candidate.instance_table_name_id
            AND other.instance_table_name_id <> candidate.instance_table_name_id
    );
    IF candidate_count = 1 THEN
        RETURN candidate_table;
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION instance_table_name(public.table_kind) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION instance_table_name(public.table_kind) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION instance_table_name(public.table_kind) TO authenticated, bot_installation, delegated;

-- Rejects a row of `table_name` whose root row names the most concrete table
-- `root_table_name_id`, unless `table_name` is that table or one it extends.
-- A missing root row is left to the foreign key.
CREATE FUNCTION require_table_path(root_table_name_id public.table_kind, row_id UUID, table_name public.table_kind) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF root_table_name_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.table_name_ancestors path
        WHERE path.descendant_table_name_id = root_table_name_id AND path.ancestor_table_name_id = table_name
    ) THEN
        RAISE EXCEPTION 'row % of % is not on the table path of %', row_id, table_name, root_table_name_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_table_path(public.table_kind, UUID, public.table_kind) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_table_path(public.table_kind, UUID, public.table_kind) FROM PUBLIC;


-- How a procedure treats the asset bound to a slot. `input` exists before and
-- after, `consumed` ceases to exist, `produced` is created by the procedure,
-- `intermediate` is created and used up by steps of the procedure, and
-- `instrument` performs it without entering the lineage of what is produced.
CREATE TABLE slot_roles (
    -- Role name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO slot_roles (id) VALUES ('input'), ('consumed'), ('produced'), ('intermediate'), ('instrument');

-- Which role a step's child slot may play towards the parent slot it is bound
-- to, so the child's effect on the asset fits what the parent declares.
CREATE TABLE slot_role_pairs (
    -- Role of the child template's slot.
    child_role_id TEXT NOT NULL REFERENCES slot_roles (id),
    -- Role of the parent template's slot.
    parent_role_id TEXT NOT NULL REFERENCES slot_roles (id),
    PRIMARY KEY (child_role_id, parent_role_id)
);
-- Supports lookups by `parent_role_id` and the foreign key check from `slot_roles`.
CREATE INDEX ON slot_role_pairs (parent_role_id);
INSERT INTO slot_role_pairs (child_role_id, parent_role_id) VALUES
    ('input', 'input'), ('input', 'consumed'), ('input', 'produced'), ('input', 'intermediate'),
    ('consumed', 'consumed'), ('consumed', 'intermediate'),
    ('produced', 'produced'), ('produced', 'intermediate'),
    ('instrument', 'instrument');

-- Kind of value a procedure template parameter takes.
CREATE TABLE parameter_value_kinds (
    -- Kind name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO parameter_value_kinds (id) VALUES ('number'), ('text'), ('boolean');

-- Lifecycle of a procedure template. Only a `draft` changes, a `published`
-- template may be executed and a `deprecated` one is kept for history.
CREATE TABLE procedure_template_states (
    -- State name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO procedure_template_states (id) VALUES ('draft'), ('published'), ('deprecated');

-- Lifecycle of a procedure. The triggers in 005-procedures enforce which
-- transitions are allowed. `failed` ends a run without its goal for every
-- asset it binds, while `aborted` stops it before its end.
CREATE TABLE procedure_statuses (
    -- Status name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO procedure_statuses (id) VALUES ('planned'), ('in_progress'), ('completed'), ('aborted'), ('skipped'), ('failed');

-- What happens to an asset flowing through a step once a run of it ended.
-- `again` runs a repeated step's next iteration, `done` closes the step for
-- the asset, and `failed` takes the asset out of the parent's flow.
CREATE TABLE asset_outcome_kinds (
    -- Outcome name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO asset_outcome_kinds (id) VALUES ('again'), ('done'), ('failed');

-- How a number parameter's range binds a run. A value outside a `strict`
-- range needs its reason before the run completes, and one outside a
-- `guideline` range is a deviation.
CREATE TABLE range_enforcements (
    -- Enforcement name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO range_enforcements (id) VALUES ('strict'), ('guideline');

-- How a geolocation obtained its position. `gnss` is a satellite fix,
-- `network` a cell or Wi-Fi fix, `map` a point picked on a map, and `manual`
-- coordinates typed in.
CREATE TABLE geolocation_methods (
    -- Method name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
INSERT INTO geolocation_methods (id) VALUES ('gnss'), ('network'), ('map'), ('manual');

ALTER TABLE table_names ENABLE ROW LEVEL SECURITY;
ALTER TABLE table_names FORCE ROW LEVEL SECURITY;
CREATE POLICY table_names_select ON table_names FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE slot_roles ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_roles FORCE ROW LEVEL SECURITY;
CREATE POLICY slot_roles_select ON slot_roles FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE slot_role_pairs ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_role_pairs FORCE ROW LEVEL SECURITY;
CREATE POLICY slot_role_pairs_select ON slot_role_pairs FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE parameter_value_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE parameter_value_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY parameter_value_kinds_select ON parameter_value_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE procedure_template_states ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_states FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_states_select ON procedure_template_states FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE procedure_statuses ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_statuses FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_statuses_select ON procedure_statuses FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE asset_outcome_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_outcome_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_outcome_kinds_select ON asset_outcome_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE range_enforcements ENABLE ROW LEVEL SECURITY;
ALTER TABLE range_enforcements FORCE ROW LEVEL SECURITY;
CREATE POLICY range_enforcements_select ON range_enforcements FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE geolocation_methods ENABLE ROW LEVEL SECURITY;
ALTER TABLE geolocation_methods FORCE ROW LEVEL SECURITY;
CREATE POLICY geolocation_methods_select ON geolocation_methods FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE table_name_ancestors ENABLE ROW LEVEL SECURITY;
ALTER TABLE table_name_ancestors FORCE ROW LEVEL SECURITY;
CREATE POLICY table_name_ancestors_select ON table_name_ancestors FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE table_name_admitted_parents ENABLE ROW LEVEL SECURITY;
ALTER TABLE table_name_admitted_parents FORCE ROW LEVEL SECURITY;
CREATE POLICY table_name_admitted_parents_select ON table_name_admitted_parents FOR SELECT TO authenticated, bot_installation, delegated USING (true);

REVOKE ALL ON table_names FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON table_name_ancestors FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON table_name_admitted_parents FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON slot_roles FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON slot_role_pairs FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON parameter_value_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_states FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_statuses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON asset_outcome_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON range_enforcements FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON geolocation_methods FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT ON table_names, table_name_ancestors, table_name_admitted_parents, slot_roles, slot_role_pairs,
    parameter_value_kinds, procedure_template_states, procedure_statuses, asset_outcome_kinds, range_enforcements, geolocation_methods TO authenticated, bot_installation, delegated;
GRANT SELECT ON table_names, table_name_ancestors, table_name_admitted_parents TO aps_writer;
