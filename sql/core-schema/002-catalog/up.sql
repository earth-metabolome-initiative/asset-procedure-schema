-- Functions the APS owner role creates start without `EXECUTE` for PUBLIC,
-- as those the migration role creates do under connetto's default revoke.
ALTER DEFAULT PRIVILEGES FOR ROLE aps_writer REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
-- connetto's account audit trail stays append-only for the APS owner role.
REVOKE UPDATE, DELETE, TRUNCATE ON account_events FROM aps_writer;

-- The APS owner role rewrites and removes no row of connetto's audit trail.
REVOKE UPDATE, DELETE, TRUNCATE ON account_events FROM aps_writer;

-- Names of the APS tables, the values a `table_name_id` column holds.
CREATE TYPE public.table_kind AS ENUM (
    'aliquoting_procedure_templates',
    'aliquoting_procedures',
    'asset_lifecycle_facts',
    'asset_model_ancestors',
    'asset_model_drawings',
    'asset_models',
    'asset_move_kinds',
    'asset_moves',
    'asset_property_values',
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
    'catalog_function_parameters',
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
    'model_property_declarations',
    'model_property_values',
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
    'procedure_assets',
    'procedure_parameter_values',
    'procedure_template_argument_values',
    'procedure_template_constraint_argument_values',
    'procedure_template_origin_condition_values',
    'procedure_template_parameters',
    'procedure_template_slot_bindings',
    'procedure_template_slots',
    'procedure_template_step_alternatives',
    'procedure_template_step_edges',
    'procedure_template_step_parameters',
    'procedure_template_step_time_limits',
    'procedure_template_steps',
    'procedure_template_variables',
    'procedure_templates',
    'procedure_values',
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
    'value_declarations',
    'values',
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

CREATE TABLE table_names (
    id public.table_kind PRIMARY KEY,
    instance_table_name_id public.table_kind REFERENCES table_names (id)
);
COMMENT ON TABLE table_names IS 'Registry of APS tables, named by the `table_name_id` column of every root row so a client can resolve the most concrete table holding a `resource`.';
COMMENT ON COLUMN table_names.id IS 'Name of the APS table.';
COMMENT ON COLUMN table_names.instance_table_name_id IS 'Table holding the instances of an asset model or procedure template table''s rows, the asset table whose model column references the model table or the procedure table of a procedure template table. NULL for every other table. The slice creating the instance table seeds it.';
-- Supports lookups by `instance_table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON table_names (instance_table_name_id);

CREATE TABLE table_name_ancestors (
    descendant_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    ancestor_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    PRIMARY KEY (descendant_table_name_id, ancestor_table_name_id)
);
COMMENT ON TABLE table_name_ancestors IS 'Reflexive transitive closure of the APS table tree, one row for a table and every table it extends, so a row of a subtype table can be checked against the `table_name_id` of its root row. Each slice seeds the rows of the tables it creates.';
COMMENT ON COLUMN table_name_ancestors.descendant_table_name_id IS 'Table whose ancestors the row lists.';
COMMENT ON COLUMN table_name_ancestors.ancestor_table_name_id IS 'Table the descendant extends, or the descendant itself.';
-- Supports lookups by `ancestor_table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON table_name_ancestors (ancestor_table_name_id);

CREATE TABLE table_name_admitted_parents (
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    parent_table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    PRIMARY KEY (table_name_id, parent_table_name_id)
);
COMMENT ON TABLE table_name_admitted_parents IS 'Tables whose rows a model of another table may name as its parent model without extending them, such as the product a lot model belongs to. A model''s parent sits on the model''s table, a table it extends, or an admitted parent table of one of those or a table extending it. Each slice seeds the rows of the tables it creates.';
COMMENT ON COLUMN table_name_admitted_parents.table_name_id IS 'Table of the model naming the parent.';
COMMENT ON COLUMN table_name_admitted_parents.parent_table_name_id IS 'Table the parent model may sit on.';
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


CREATE TABLE slot_roles (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE slot_roles IS 'How a procedure treats the asset bound to a slot. `input` exists before and after, `consumed` ceases to exist, `produced` is created by the procedure, `intermediate` is created and used up by steps of the procedure, and `instrument` performs it without entering the lineage of what is produced.';
COMMENT ON COLUMN slot_roles.id IS 'Role name.';
INSERT INTO slot_roles (id) VALUES ('input'), ('consumed'), ('produced'), ('intermediate'), ('instrument');

CREATE TABLE drawing_views (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE drawing_views IS 'Views an asset model may have a drawing in. `front` is the usual one, `above` looks down on the asset, `folding` and `shut` show a wrap while it is folded and once it is, `lifted`, `fruiting` and `habitat` show a plant out of the ground, in fruit and where it grows, `without-places` shows an instrument without the places it takes vials from, and `piece-0` to `piece-2` show a sample broken small. `detail-flower`, `detail-leaf`, `detail-herbivory` and `detail-refuge` show the flower, a leaf, an eaten leaf and the eggs under a leaf of a plant from close by, `flower-head` shows its flower head alone, `edge` and `habitat-edge` show the paper edge around it in `front` and in `habitat`, and `cloud` shows the ellipses a gaussian splat renders it with. `shelved-shut` and `shelved-packed` show a box of vials, shut and packed, small on the shelf of a freezer. A state sharing the anchors of a drawing stays inside it.';
COMMENT ON COLUMN drawing_views.id IS 'View name.';
INSERT INTO drawing_views (id) VALUES ('front'), ('above'), ('folding'), ('shut'), ('lifted'), ('fruiting'), ('habitat'), ('without-places'), ('piece-0'), ('piece-1'), ('piece-2'),
    ('detail-flower'), ('flower-head'), ('detail-leaf'), ('detail-herbivory'), ('detail-refuge'), ('edge'), ('habitat-edge'), ('cloud'), ('shelved-shut'), ('shelved-packed');

CREATE TABLE drawing_materials (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    toughness DOUBLE PRECISION NOT NULL CHECK (toughness > 0.0 AND toughness < 'Infinity'::double precision),
    smallest DOUBLE PRECISION NOT NULL CHECK (smallest > 0.0 AND smallest < 'Infinity'::double precision),
    uptake_s DOUBLE PRECISION NOT NULL CHECK (uptake_s > 0.0 AND uptake_s < 'Infinity'::double precision)
);
COMMENT ON TABLE drawing_materials IS 'Materials a drawing may name in the `data-material` attribute of its SVG, and how a procedure animation breaks and mixes them. The numbers are in the units of a drawing and are no measured property of an asset.';
COMMENT ON COLUMN drawing_materials.id IS 'Material name, as a drawing states it.';
COMMENT ON COLUMN drawing_materials.toughness IS 'Energy one drawing unit of crack takes.';
COMMENT ON COLUMN drawing_materials.smallest IS 'Side in drawing units of the square the smallest chip covers, under which the material is powder.';
COMMENT ON COLUMN drawing_materials.uptake_s IS 'Seconds a grain moves under a stirred liquid before the liquid takes it up.';
INSERT INTO drawing_materials (id, toughness, smallest, uptake_s) VALUES ('insect', 14000, 6, 0.03), ('leaf', 18000, 4, 0.04), ('soil', 16000, 5, 0.035);

CREATE TABLE slot_role_pairs (
    child_role_id TEXT NOT NULL REFERENCES slot_roles (id),
    parent_role_id TEXT NOT NULL REFERENCES slot_roles (id),
    PRIMARY KEY (child_role_id, parent_role_id)
);
COMMENT ON TABLE slot_role_pairs IS 'Which role a step''s child slot may play towards the parent slot it is bound to, so the child''s effect on the asset fits what the parent declares.';
COMMENT ON COLUMN slot_role_pairs.child_role_id IS 'Role of the child template''s slot.';
COMMENT ON COLUMN slot_role_pairs.parent_role_id IS 'Role of the parent template''s slot.';
-- Supports lookups by `parent_role_id` and the foreign key check from `slot_roles`.
CREATE INDEX ON slot_role_pairs (parent_role_id);
INSERT INTO slot_role_pairs (child_role_id, parent_role_id) VALUES
    ('input', 'input'), ('input', 'consumed'), ('input', 'produced'), ('input', 'intermediate'),
    ('consumed', 'consumed'), ('consumed', 'intermediate'),
    ('produced', 'produced'), ('produced', 'intermediate'),
    ('instrument', 'instrument');

CREATE TABLE parameter_value_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE parameter_value_kinds IS 'Kind of value a procedure template parameter takes.';
COMMENT ON COLUMN parameter_value_kinds.id IS 'Kind name.';
INSERT INTO parameter_value_kinds (id) VALUES ('number'), ('text'), ('boolean');

CREATE TABLE procedure_template_states (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE procedure_template_states IS 'Lifecycle of a procedure template. Only a `draft` changes, a `published` template may be executed and a `deprecated` one is kept for history.';
COMMENT ON COLUMN procedure_template_states.id IS 'State name.';
INSERT INTO procedure_template_states (id) VALUES ('draft'), ('published'), ('deprecated');

CREATE TABLE procedure_statuses (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE procedure_statuses IS 'Lifecycle of a procedure. The triggers in 005-procedures enforce which transitions are allowed. `failed` ends a run without its goal for every asset it binds, while `aborted` stops it before its end.';
COMMENT ON COLUMN procedure_statuses.id IS 'Status name.';
INSERT INTO procedure_statuses (id) VALUES ('planned'), ('in_progress'), ('completed'), ('aborted'), ('skipped'), ('failed');

CREATE TABLE asset_outcome_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE asset_outcome_kinds IS 'What happens to an asset flowing through a step once a run of it ended. `again` runs a repeated step''s next iteration, `done` closes the step for the asset, and `failed` takes the asset out of the parent''s flow.';
COMMENT ON COLUMN asset_outcome_kinds.id IS 'Outcome name.';
INSERT INTO asset_outcome_kinds (id) VALUES ('again'), ('done'), ('failed');

CREATE TABLE range_enforcements (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE range_enforcements IS 'How a number parameter''s range binds a run. A value outside a `strict` range needs its reason before the run completes, and one outside a `guideline` range is a deviation.';
COMMENT ON COLUMN range_enforcements.id IS 'Enforcement name.';
INSERT INTO range_enforcements (id) VALUES ('strict'), ('guideline');

CREATE TABLE geolocation_methods (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE geolocation_methods IS 'How a geolocation obtained its position. `gnss` is a satellite fix, `network` a cell or Wi-Fi fix, `map` a point picked on a map, and `manual` coordinates typed in.';
COMMENT ON COLUMN geolocation_methods.id IS 'Method name.';
INSERT INTO geolocation_methods (id) VALUES ('gnss'), ('network'), ('map'), ('manual');

CREATE TABLE quantity_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    unit_symbol TEXT NOT NULL CHECK (unit_symbol <> '' AND length(unit_symbol) <= 63),
    ucum_code TEXT NOT NULL CHECK (ucum_code <> '' AND length(ucum_code) <= 63),
    CONSTRAINT quantity_kinds_ucum_code CHECK (ucum_is_strict(ucum_code)),
    UNIQUE (id, ucum_code)
);
COMMENT ON TABLE quantity_kinds IS 'Canonical units for generic numeric parameters.';
COMMENT ON COLUMN quantity_kinds.id IS 'Quantity name.';
COMMENT ON COLUMN quantity_kinds.unit_symbol IS 'Symbol displayed beside a stored value.';
COMMENT ON COLUMN quantity_kinds.ucum_code IS 'UCUM code of a unit that measures the kind. A number is stored in the coherent SI unit of its declaration.';
INSERT INTO quantity_kinds (id, unit_symbol, ucum_code) VALUES
    ('mass', 'kg', 'kg'), ('volume', 'L', 'L'), ('temperature', 'K', 'K'),
    ('pressure', 'Pa', 'Pa'), ('frequency', 'Hz', 'Hz'),
    ('rotational_speed', 'rpm', '{rpm}'), ('duration', 's', 's'), ('ratio', '%', '%'), ('length', 'm', 'm');
ALTER TABLE quantity_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE quantity_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY quantity_kinds_select ON quantity_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
REVOKE ALL ON quantity_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON quantity_kinds TO authenticated, bot_installation, delegated;

-- Column that holds the payload of a value. A storage is added only by a
-- migration and a major version.
CREATE TYPE public.value_storage AS ENUM ('float', 'integer', 'boolean', 'text', 'instant', 'point', 'uuid', 'asset', 'asset_model', 'asset_collection');

CREATE TABLE value_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    storage_id public.value_storage NOT NULL,
    UNIQUE (id, storage_id)
);
COMMENT ON TABLE value_kinds IS 'Kind of a declared value, over the storage that holds its payload. A kind over an existing storage is a row.';
COMMENT ON COLUMN value_kinds.id IS 'Kind name.';
COMMENT ON COLUMN value_kinds.storage_id IS 'Storage of the payload.';
INSERT INTO value_kinds (id, storage_id) VALUES
    ('number', 'float'), ('integer', 'integer'), ('boolean', 'boolean'), ('text', 'text'), ('choice', 'text'),
    ('molecular_formula', 'text'), ('json', 'text'), ('instant', 'instant'), ('point', 'point'), ('uuid', 'uuid'),
    ('asset', 'asset'), ('asset_model', 'asset_model'), ('asset_collection', 'asset_collection');

CREATE TABLE variable_directions (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE variable_directions IS 'Whether a template''s caller fills a variable, reads it back, or neither.';
COMMENT ON COLUMN variable_directions.id IS 'Direction name.';
INSERT INTO variable_directions (id) VALUES ('input'), ('output'), ('local');

CREATE TABLE decision_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE decision_kinds IS 'Kind of a decision a run records at a step.';
COMMENT ON COLUMN decision_kinds.id IS 'Kind name.';
INSERT INTO decision_kinds (id) VALUES ('branch'), ('loop'), ('failure'), ('skip');

CREATE TABLE step_cases (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE step_cases IS 'Case of a step that a statement of its template answers.';
COMMENT ON COLUMN step_cases.id IS 'Case name.';
INSERT INTO step_cases (id) VALUES ('failure');

CREATE TABLE statement_actions (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE statement_actions IS 'What a statement does when its case arises.';
COMMENT ON COLUMN statement_actions.id IS 'Action name.';
INSERT INTO statement_actions (id) VALUES ('nothing'), ('instruction'), ('step');

CREATE TABLE stop_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE stop_kinds IS 'How a run stops.';
COMMENT ON COLUMN stop_kinds.id IS 'Kind name.';
INSERT INTO stop_kinds (id) VALUES ('ended');

CREATE TABLE origin_presences (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE origin_presences IS 'Presence an origin requirement states for the origin of an asset.';
COMMENT ON COLUMN origin_presences.id IS 'Presence name.';
INSERT INTO origin_presences (id) VALUES ('required'), ('forbidden'), ('hidden');

CREATE TABLE unit_rules (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE unit_rules IS 'Form of the unit rule of a number parameter or a number result of a catalog function.';
COMMENT ON COLUMN unit_rules.id IS 'Rule name.';
INSERT INTO unit_rules (id) VALUES ('any'), ('unit'), ('parameter'), ('product');

CREATE TABLE catalog_function_uses (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63)
);
COMMENT ON TABLE catalog_function_uses IS 'When a catalog function is evaluated.';
COMMENT ON COLUMN catalog_function_uses.id IS 'Use name.';
INSERT INTO catalog_function_uses (id) VALUES ('constraint'), ('derived'), ('recipe_condition'), ('containment_condition');

CREATE TABLE catalog_functions (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    result_kind_id TEXT NOT NULL REFERENCES value_kinds (id),
    use_id TEXT NOT NULL REFERENCES catalog_function_uses (id),
    label TEXT NOT NULL CHECK (label <> '' AND length(label) <= 255),
    description TEXT NOT NULL CHECK (description <> '' AND length(description) <= 4096),
    result_unit_rule_id TEXT REFERENCES unit_rules (id),
    result_unit_position INTEGER,
    CONSTRAINT catalog_functions_result_unit_rule CHECK (
        (result_kind_id = 'number' AND result_unit_rule_id IS NOT NULL AND result_unit_rule_id <> 'unit'
            AND (result_unit_rule_id = 'parameter') = (result_unit_position IS NOT NULL))
        OR (result_kind_id <> 'number' AND result_unit_rule_id IS NULL AND result_unit_position IS NULL)),
    owner_namespace_id UUID NOT NULL,
    owner_id UUID NOT NULL,
    UNIQUE (owner_namespace_id, owner_id),
    CONSTRAINT catalog_functions_result_kind_key UNIQUE (id, result_kind_id),
    UNIQUE (id, owner_namespace_id, owner_id)
);
COMMENT ON TABLE catalog_functions IS 'Function that templates and models call, written with its rows by the migration that adds it.';
COMMENT ON COLUMN catalog_functions.id IS 'Function name, which is the name of its SQL function.';
COMMENT ON COLUMN catalog_functions.result_kind_id IS 'Kind of the result.';
COMMENT ON COLUMN catalog_functions.use_id IS 'When the function is evaluated.';
COMMENT ON COLUMN catalog_functions.label IS 'Name the app lists the function by.';
COMMENT ON COLUMN catalog_functions.description IS 'What the function holds or computes, as the app shows it.';
COMMENT ON COLUMN catalog_functions.result_unit_rule_id IS 'Unit rule of a number result.';
COMMENT ON COLUMN catalog_functions.result_unit_position IS 'Position of the number parameter whose unit a result under the rule `parameter` takes.';
COMMENT ON COLUMN catalog_functions.owner_namespace_id IS 'Namespace of `owner_id`.';
COMMENT ON COLUMN catalog_functions.owner_id IS 'Identifier the function owns its parameter declarations under in `value_declarations`.';
-- Supports the foreign key check from `value_kinds`.
CREATE INDEX ON catalog_functions (result_kind_id);
-- Supports listing the functions of one use and the foreign key check from `catalog_function_uses`.
CREATE INDEX ON catalog_functions (use_id);
-- Supports the foreign key check from `unit_rules`.
CREATE INDEX ON catalog_functions (result_unit_rule_id);
INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, result_unit_rule_id, result_unit_position, owner_namespace_id, owner_id) VALUES
    ('at_least', 'boolean', 'constraint', 'At least', 'Holds when the value is at least the bound.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005'),
    ('at_most', 'boolean', 'constraint', 'At most', 'Holds when the value is at most the bound.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000021'),
    ('equals', 'boolean', 'constraint', 'Equals', 'Holds when the value equals the bound.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000022'),
    ('same_asset', 'boolean', 'constraint', 'Same asset', 'Holds when both arguments are one asset.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000023'),
    ('is_asset', 'boolean', 'constraint', 'Is the asset', 'Holds when the asset is the one given.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000024'),
    ('descends_from', 'boolean', 'constraint', 'Is a', 'Holds when the asset is of the model or of one below it.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000025'),
    ('within_capacity', 'boolean', 'constraint', 'Within capacity', 'Holds when the volume fits the property `volume` of the model of the destination.', NULL, NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000026'),
    ('mean_of', 'number', 'derived', 'Mean', 'Mean of the numbers a `for each` recorded.', 'parameter', 1, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000027'),
    ('sum', 'number', 'derived', 'Sum', 'Sum of two numbers.', 'parameter', 1, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000028'),
    ('product', 'number', 'derived', 'Product', 'Product of two numbers.', 'product', NULL, 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000029');

ALTER TABLE table_names ENABLE ROW LEVEL SECURITY;
ALTER TABLE table_names FORCE ROW LEVEL SECURITY;
CREATE POLICY table_names_select ON table_names FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE slot_roles ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_roles FORCE ROW LEVEL SECURITY;
CREATE POLICY slot_roles_select ON slot_roles FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE drawing_views ENABLE ROW LEVEL SECURITY;
ALTER TABLE drawing_views FORCE ROW LEVEL SECURITY;
CREATE POLICY drawing_views_select ON drawing_views FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE drawing_materials ENABLE ROW LEVEL SECURITY;
ALTER TABLE drawing_materials FORCE ROW LEVEL SECURITY;
CREATE POLICY drawing_materials_select ON drawing_materials FOR SELECT TO authenticated, bot_installation, delegated USING (true);
CREATE POLICY drawing_materials_pose_service ON drawing_materials FOR SELECT TO pose_service USING (true);
GRANT SELECT ON drawing_materials TO pose_service;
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
ALTER TABLE value_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE value_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY value_kinds_select ON value_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE variable_directions ENABLE ROW LEVEL SECURITY;
ALTER TABLE variable_directions FORCE ROW LEVEL SECURITY;
CREATE POLICY variable_directions_select ON variable_directions FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE decision_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE decision_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY decision_kinds_select ON decision_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE step_cases ENABLE ROW LEVEL SECURITY;
ALTER TABLE step_cases FORCE ROW LEVEL SECURITY;
CREATE POLICY step_cases_select ON step_cases FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE statement_actions ENABLE ROW LEVEL SECURITY;
ALTER TABLE statement_actions FORCE ROW LEVEL SECURITY;
CREATE POLICY statement_actions_select ON statement_actions FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE stop_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE stop_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY stop_kinds_select ON stop_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE origin_presences ENABLE ROW LEVEL SECURITY;
ALTER TABLE origin_presences FORCE ROW LEVEL SECURITY;
CREATE POLICY origin_presences_select ON origin_presences FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE unit_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE unit_rules FORCE ROW LEVEL SECURITY;
CREATE POLICY unit_rules_select ON unit_rules FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE catalog_function_uses ENABLE ROW LEVEL SECURITY;
ALTER TABLE catalog_function_uses FORCE ROW LEVEL SECURITY;
CREATE POLICY catalog_function_uses_select ON catalog_function_uses FOR SELECT TO authenticated, bot_installation, delegated USING (true);
ALTER TABLE catalog_functions ENABLE ROW LEVEL SECURITY;
ALTER TABLE catalog_functions FORCE ROW LEVEL SECURITY;
CREATE POLICY catalog_functions_select ON catalog_functions FOR SELECT TO authenticated, bot_installation, delegated USING (true);

REVOKE ALL ON table_names FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON table_name_ancestors FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON table_name_admitted_parents FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON slot_roles FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON drawing_views FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON drawing_materials FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON slot_role_pairs FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON parameter_value_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_states FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_statuses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON asset_outcome_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON range_enforcements FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON geolocation_methods FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON value_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON variable_directions FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON decision_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON step_cases FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON statement_actions FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON stop_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON origin_presences FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON unit_rules FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON catalog_function_uses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON catalog_functions FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON table_names, table_name_ancestors, table_name_admitted_parents, slot_roles, slot_role_pairs, drawing_views, drawing_materials,
    parameter_value_kinds, procedure_template_states, procedure_statuses, asset_outcome_kinds, range_enforcements, geolocation_methods,
    value_kinds, variable_directions, decision_kinds, step_cases, statement_actions, stop_kinds, origin_presences, unit_rules,
    catalog_function_uses, catalog_functions TO authenticated, bot_installation, delegated;
GRANT SELECT ON table_names, table_name_ancestors, table_name_admitted_parents TO aps_writer;
