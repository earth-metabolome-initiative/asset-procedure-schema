\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- The basic field collection of plans/field-collection-stakeholder-document.md written from rows, C0 to C14
-- with the per-sample loop, and one collection event run through it with two samples, the second failing at the cut.
\ir ../fixture.sql
\set ns 30000000-0000-7000-8000-000000000001
\set org 20000000-0000-7000-8000-000000000001
RESET ROLE;
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
-- Minute `minute` of yesterday's collection, which starts at 08:00 UTC.
CREATE FUNCTION pg_temp.at(minute INTEGER) RETURNS TIMESTAMPTZ LANGUAGE sql STABLE AS $$
  SELECT date_trunc('day', now()) - interval '16 hours' + minute * interval '1 minute'
$$;
-- Moves a run to `status` at `at`, starting it there when it goes in progress.
CREATE FUNCTION pg_temp.move(run UUID, status TEXT, at TIMESTAMPTZ, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedures SET status_id = status,
    started_at = CASE WHEN status = 'in_progress' THEN at ELSE started_at END,
    ended_at = CASE WHEN status = 'in_progress' THEN NULL ELSE at END,
    performed_by_id = authz.caller_id(), note = coalesce(reason, note)
  WHERE id = run;
$$;
CREATE FUNCTION pg_temp.physical_model(model UUID, model_name TEXT, parent UUID, model_table public.table_kind) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.new_model(model, model_name, parent, model_table);
  INSERT INTO public.physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
    VALUES ((SELECT authz.caller_namespace()), model, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
$$;
CREATE FUNCTION pg_temp.physical_asset(asset UUID, asset_name TEXT, model UUID, asset_table public.table_kind) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.new_asset(asset, asset_name, model, asset_table);
  INSERT INTO public.physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id)
    VALUES ((SELECT authz.caller_namespace()), asset, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', pg_temp.ns(model), model, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
$$;
-- A photograph of the field photo model.
CREATE FUNCTION pg_temp.photo(asset UUID, asset_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.new_asset(asset, asset_name, pg_temp.u('aa', 7), 'photographs');
  SELECT pg_temp.attach_file(asset);
  INSERT INTO public.digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id, digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ((SELECT authz.caller_namespace()), asset, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', pg_temp.ns(pg_temp.u('aa', 7)), pg_temp.u('aa', 7), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', pg_temp.file_id(asset));
  INSERT INTO public.photographs (namespace_id, id, organization_namespace_id, organization_id, photograph_model_namespace_id, photograph_model_id, photograph_model_organization_namespace_id, photograph_model_organization_id)
    VALUES ((SELECT authz.caller_namespace()), asset, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', pg_temp.ns(pg_temp.u('aa', 7)), pg_temp.u('aa', 7), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
$$;
-- A planned run of `template` at `step` of `parent`, with its typed row when `run_table` names one.
CREATE FUNCTION pg_temp.run(run UUID, template UUID, parent UUID, step UUID, run_table public.table_kind DEFAULT 'procedures')
RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.new_procedure(run, template, 'planned', parent, step, 1, run_table);
  IF run_table <> 'procedures' THEN
    EXECUTE format('INSERT INTO public.%I (namespace_id, id, organization_namespace_id, organization_id, %I, %I, %I, %I) VALUES ($1, $2, $3, $4, $5, $6, $3, $4)',
        run_table, left(run_table::text, -1) || '_template_namespace_id', left(run_table::text, -1) || '_template_id',
        left(run_table::text, -1) || '_template_organization_namespace_id', left(run_table::text, -1) || '_template_organization_id')
      USING pg_temp.ns(run), run, '30000000-0000-7000-8000-000000000001'::uuid, '20000000-0000-7000-8000-000000000001'::uuid, pg_temp.ns(template), template;
  END IF;
END
$$;
-- Records a text or boolean value with the value its template instructs.
CREATE FUNCTION pg_temp.record(run UUID, parameter UUID, recorded_text TEXT, recorded_boolean BOOLEAN DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_parameter_values
    (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id,
      value_kind_id, organization_namespace_id, organization_id, text_value, boolean_value, instructed_text_value, instructed_boolean_value)
    SELECT executed.namespace_id, run, read_parameter.namespace_id, parameter, executed.procedure_template_namespace_id,
      executed.procedure_template_id, read_parameter.value_kind_id, executed.organization_namespace_id, executed.organization_id,
      recorded_text, recorded_boolean, read_parameter.default_text, read_parameter.default_boolean
    FROM public.procedures executed
    JOIN public.procedure_template_parameters read_parameter ON read_parameter.id = parameter
    WHERE executed.id = run;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.at(INTEGER), pg_temp.move(UUID, TEXT, TIMESTAMPTZ, TEXT),
  pg_temp.physical_model(UUID, TEXT, UUID, public.table_kind), pg_temp.physical_asset(UUID, TEXT, UUID, public.table_kind),
  pg_temp.photo(UUID, TEXT), pg_temp.run(UUID, UUID, UUID, UUID, public.table_kind), pg_temp.record(UUID, UUID, TEXT, BOOLEAN)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(15);

-- Models: aa1 Falcon tube, aa2 transport box, aa3 dry ice, aa4 to aa6 the phone camera down to its lot, aa7 field photo,
-- aa8 plant, aa9 leaf tissue, aa10 coffee filter, aa11 vented cap.
SELECT pg_temp.physical_model(pg_temp.u('aa', 1), 'Falcon tube 50 mL', NULL, 'volumetric_container_models');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 1), :'ns', :'org');
INSERT INTO volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id, volume_l) VALUES (:'ns', pg_temp.u('aa', 1), :'ns', :'org', 0.05);
SELECT pg_temp.physical_model(pg_temp.u('aa', 2), 'polystyrene box', NULL, 'container_models');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 2), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 3), 'dry ice', NULL, 'coolant_models');
INSERT INTO coolant_models (namespace_id, id, organization_namespace_id, organization_id, symbol) VALUES (:'ns', pg_temp.u('aa', 3), :'ns', :'org', 'CO₂');
SELECT pg_temp.create_ownable(pg_temp.u('ac', 1));
INSERT INTO brands (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES (:'ns', pg_temp.u('ac', 1), :'ns', :'org', :'ns', '50000000-0000-7000-8000-000000000001', 'brands', 'Phone maker');
SELECT pg_temp.physical_model(pg_temp.u('aa', 4), 'phone camera', NULL, 'camera_models');
INSERT INTO camera_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 4), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 5), 'field phone', pg_temp.u('aa', 4), 'commercial_camera_models');
INSERT INTO camera_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 5), :'ns', :'org');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id) VALUES (:'ns', pg_temp.u('aa', 5), :'ns', :'org', :'ns', pg_temp.u('ac', 1), :'ns', :'org');
INSERT INTO commercial_camera_models (namespace_id, id, organization_namespace_id, organization_id, camera_model_namespace_id, camera_model_id, camera_model_organization_namespace_id, camera_model_organization_id)
  VALUES (:'ns', pg_temp.u('aa', 5), :'ns', :'org', :'ns', pg_temp.u('aa', 4), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 6), 'field phone lot', pg_temp.u('aa', 5), 'commercial_camera_lots');
INSERT INTO camera_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 6), :'ns', :'org');
INSERT INTO commercial_product_lots (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, lot, product_model_namespace_id, product_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
  VALUES (:'ns', pg_temp.u('aa', 6), :'ns', :'org', :'ns', '50000000-0000-7000-8000-000000000001', 'Lot 1', :'ns', pg_temp.u('aa', 5), :'ns', :'org');
INSERT INTO commercial_camera_lots (namespace_id, id, organization_namespace_id, organization_id, commercial_camera_model_namespace_id, commercial_camera_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
  VALUES (:'ns', pg_temp.u('aa', 6), :'ns', :'org', :'ns', pg_temp.u('aa', 5), :'ns', :'org');
SELECT pg_temp.new_model(pg_temp.u('aa', 7), 'field photo', NULL, 'photograph_models');
INSERT INTO digital_asset_models (namespace_id, id, organization_namespace_id, organization_id, mime_type) VALUES (:'ns', pg_temp.u('aa', 7), :'ns', :'org', 'image/jpeg');
INSERT INTO photograph_models (namespace_id, id, organization_namespace_id, organization_id, mime_type) VALUES (:'ns', pg_temp.u('aa', 7), :'ns', :'org', 'image/jpeg');
SELECT pg_temp.physical_model(pg_temp.u('aa', 8), 'plant', NULL, 'sample_source_models');
INSERT INTO sample_source_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 8), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 9), 'leaf tissue', NULL, 'sample_models');
INSERT INTO sample_models (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id)
  VALUES (:'ns', pg_temp.u('aa', 9), :'ns', :'org', :'ns', pg_temp.u('aa', 8), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 10), 'coffee filter', NULL, 'packaging_models');
INSERT INTO packaging_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 10), :'ns', :'org');
SELECT pg_temp.physical_model(pg_temp.u('aa', 11), 'vented cap', NULL, 'container_sealer_models');
INSERT INTO container_sealer_models (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('aa', 11), :'ns', :'org');
-- A tube holds one leaf sample, a box holds ten tubes.
SELECT pg_temp.create_ownable(pg_temp.u('ab', 1));
SELECT pg_temp.create_ownable(pg_temp.u('ab', 2));
INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id,
    container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, quantity)
  VALUES (:'ns', pg_temp.u('ab', 1), :'ns', :'org', :'ns', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', :'ns', pg_temp.u('aa', 1), :'ns', pg_temp.u('aa', 9), :'ns', :'org', 1),
    (:'ns', pg_temp.u('ab', 2), :'ns', :'org', :'ns', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', :'ns', pg_temp.u('aa', 2), :'ns', pg_temp.u('aa', 1), :'ns', :'org', 10);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- Step templates. ca1 C0 label containers, ca2 C0b prepare the transport box, ca3 C1 arrive, ca4 C2 geolocate, ca5 C4 derive
-- the environment, ca6 C5 photograph the ecosystem, ca7 C6 and C8 photograph the plant or its label, ca8 C10 pairing photo,
-- ca9 C11 cut, ca10 C12 wrap, ca11 C13 tube and scan, ca12 C14 preserve.
SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'label containers');
SELECT pg_temp.new_slot(pg_temp.u('da', 1), pg_temp.u('ca', 1), 'tubes', pg_temp.u('aa', 1), 'produced', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 2), 'prepare transport box');
SELECT pg_temp.new_slot(pg_temp.u('da', 2), pg_temp.u('ca', 2), 'box', pg_temp.u('aa', 2), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 3), pg_temp.u('ca', 2), 'coolant', pg_temp.u('aa', 3), 'consumed', 1, 1);
SELECT pg_temp.new_template(pg_temp.u('ca', 3), 'arrive at site');
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, required)
  VALUES (:'ns', pg_temp.u('7a', 1), :'ns', :'org', :'ns', pg_temp.u('ca', 3), 'site type', 'text', TRUE),
    (:'ns', pg_temp.u('7a', 2), :'ns', :'org', :'ns', pg_temp.u('ca', 3), 'site name', 'text', FALSE);
SELECT pg_temp.new_template(pg_temp.u('ca', 4), 'geolocate', 'geopositioning_procedure_templates');
INSERT INTO geopositioning_procedure_templates (namespace_id, id, organization_namespace_id, organization_id) VALUES (:'ns', pg_temp.u('ca', 4), :'ns', :'org');
SELECT pg_temp.new_template(pg_temp.u('ca', 5), 'derive environment');
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id, required, fillable_after_close)
  VALUES (:'ns', pg_temp.u('7a', 3), :'ns', :'org', :'ns', pg_temp.u('ca', 5), 'altitude above sea level', 'number', 'length', TRUE, FALSE),
    (:'ns', pg_temp.u('7a', 4), :'ns', :'org', :'ns', pg_temp.u('ca', 5), 'weather', 'text', NULL, FALSE, TRUE);
SELECT pg_temp.new_template(pg_temp.u('ca', 6), 'photograph ecosystem', 'photograph_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', 6), pg_temp.u('ca', 6), 'photographed_with', pg_temp.u('aa', 4), 'instrument', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 7), pg_temp.u('ca', 6), 'photograph', pg_temp.u('aa', 7), 'produced', 1, 1);
INSERT INTO photograph_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, photographed_with_slot_namespace_id,
    photographed_with_slot_id, photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_model_organization_namespace_id, photographed_with_model_organization_id, photograph_slot_namespace_id, photograph_slot_id,
    photograph_model_namespace_id, photograph_model_id, photograph_model_organization_namespace_id, photograph_model_organization_id)
  VALUES (:'ns', pg_temp.u('ca', 6), :'ns', :'org', :'ns', pg_temp.u('da', 6), :'ns', pg_temp.u('aa', 4), :'ns', :'org', :'ns', pg_temp.u('da', 7), :'ns', pg_temp.u('aa', 7), :'ns', :'org');
SELECT pg_temp.new_template(pg_temp.u('ca', 7), 'photograph plant', 'photograph_procedure_templates');
SELECT pg_temp.new_template(pg_temp.u('ca', 8), 'pairing photo', 'photograph_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', n * 3 + 2), pg_temp.u('ca', n), 'photographed_with', pg_temp.u('aa', 4), 'instrument', 1, 1),
  pg_temp.new_slot(pg_temp.u('da', n * 3 + 3), pg_temp.u('ca', n), 'photographed_asset', pg_temp.u('aa', 8), 'input', 1, 1),
  pg_temp.new_slot(pg_temp.u('da', n * 3 + 4), pg_temp.u('ca', n), 'photograph', pg_temp.u('aa', 7), 'produced', 1, 1)
  FROM generate_series(7, 8) n;
INSERT INTO photograph_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, photographed_with_slot_namespace_id,
    photographed_with_slot_id, photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_model_organization_namespace_id, photographed_with_model_organization_id, photographed_asset_slot_namespace_id,
    photographed_asset_slot_id, photographed_asset_model_namespace_id, photographed_asset_model_id, photographed_asset_model_organization_namespace_id, photographed_asset_model_organization_id, photograph_slot_namespace_id, photograph_slot_id,
    photograph_model_namespace_id, photograph_model_id, photograph_model_organization_namespace_id, photograph_model_organization_id)
  SELECT :'ns', pg_temp.u('ca', n), :'ns', :'org', :'ns', pg_temp.u('da', n * 3 + 2), :'ns', pg_temp.u('aa', 4), :'ns', :'org', :'ns', pg_temp.u('da', n * 3 + 3),
    :'ns', pg_temp.u('aa', 8), :'ns', :'org', :'ns', pg_temp.u('da', n * 3 + 4), :'ns', pg_temp.u('aa', 7), :'ns', :'org'
  FROM generate_series(7, 8) n;
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, required)
  VALUES (:'ns', pg_temp.u('7a', 5), :'ns', :'org', :'ns', pg_temp.u('ca', 8), 'tube, QR code and plant visible', 'boolean', TRUE);
SELECT pg_temp.new_template(pg_temp.u('ca', 9), 'cut', 'harvesting_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', 30), pg_temp.u('ca', 9), 'sample_source', pg_temp.u('aa', 8), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 31), pg_temp.u('ca', 9), 'sample', pg_temp.u('aa', 9), 'produced', 1, 1);
INSERT INTO harvesting_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, sample_source_slot_namespace_id,
    sample_source_slot_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id, sample_slot_namespace_id, sample_slot_id, sample_model_namespace_id,
    sample_model_id, sample_model_organization_namespace_id, sample_model_organization_id, source_family_model_namespace_id, source_family_model_id, source_family_model_organization_namespace_id, source_family_model_organization_id)
  VALUES (:'ns', pg_temp.u('ca', 9), :'ns', :'org', :'ns', pg_temp.u('da', 30), :'ns', pg_temp.u('aa', 8), :'ns', :'org', :'ns', pg_temp.u('da', 31), :'ns',
    pg_temp.u('aa', 9), :'ns', :'org', :'ns', pg_temp.u('aa', 8), :'ns', :'org');
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id, required, minimum_number, range_enforcement_id)
  VALUES (:'ns', pg_temp.u('7a', 6), :'ns', :'org', :'ns', pg_temp.u('ca', 9), 'amount collected', 'number', 'mass', TRUE, 0.0005, 'strict');
SELECT pg_temp.new_template(pg_temp.u('ca', 10), 'wrap', 'packaging_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', 32), pg_temp.u('ca', 10), 'packaged_with', pg_temp.u('aa', 10), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 33), pg_temp.u('ca', 10), 'sample', pg_temp.u('aa', 9), 'input', 1, 1);
INSERT INTO packaging_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, packaged_with_slot_namespace_id,
    packaged_with_slot_id, packaged_with_model_namespace_id, packaged_with_model_id, packaged_with_model_organization_namespace_id, packaged_with_model_organization_id, sample_slot_namespace_id, sample_slot_id, sample_model_namespace_id,
    sample_model_id, sample_model_organization_namespace_id, sample_model_organization_id)
  VALUES (:'ns', pg_temp.u('ca', 10), :'ns', :'org', :'ns', pg_temp.u('da', 32), :'ns', pg_temp.u('aa', 10), :'ns', :'org', :'ns', pg_temp.u('da', 33), :'ns', pg_temp.u('aa', 9), :'ns', :'org');
SELECT pg_temp.new_template(pg_temp.u('ca', 11), 'tube and scan', 'container_sealing_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', 34), pg_temp.u('ca', 11), 'sealable_container', pg_temp.u('aa', 1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 35), pg_temp.u('ca', 11), 'sealed_with', pg_temp.u('aa', 11), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 36), pg_temp.u('ca', 11), 'sample', pg_temp.u('aa', 9), 'input', 1, 1);
UPDATE procedure_template_slots SET placed_into_slot_namespace_id = :'ns', placed_into_slot_id = pg_temp.u('da', 34) WHERE id = pg_temp.u('da', 36);
INSERT INTO container_sealing_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, sealable_container_slot_namespace_id,
    sealable_container_slot_id, sealable_container_model_namespace_id, sealable_container_model_id, sealable_container_model_organization_namespace_id, sealable_container_model_organization_id, sealed_with_slot_namespace_id, sealed_with_slot_id,
    sealed_with_model_namespace_id, sealed_with_model_id, sealed_with_model_organization_namespace_id, sealed_with_model_organization_id)
  VALUES (:'ns', pg_temp.u('ca', 11), :'ns', :'org', :'ns', pg_temp.u('da', 34), :'ns', pg_temp.u('aa', 1), :'ns', :'org', :'ns', pg_temp.u('da', 35), :'ns', pg_temp.u('aa', 11), :'ns', :'org');
SELECT pg_temp.new_template(pg_temp.u('ca', 12), 'preserve', 'storage_procedure_templates');
SELECT pg_temp.new_slot(pg_temp.u('da', 37), pg_temp.u('ca', 12), 'stored_asset', pg_temp.u('aa', 1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 38), pg_temp.u('ca', 12), 'stored_into', pg_temp.u('aa', 2), 'input', 1, 1);
UPDATE procedure_template_slots SET placed_into_slot_namespace_id = :'ns', placed_into_slot_id = pg_temp.u('da', 38) WHERE id = pg_temp.u('da', 37);
INSERT INTO storage_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, stored_asset_slot_namespace_id, stored_asset_slot_id,
    stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_model_organization_namespace_id, stored_asset_model_organization_id, stored_into_slot_namespace_id, stored_into_slot_id, stored_into_model_namespace_id,
    stored_into_model_id, stored_into_model_organization_namespace_id, stored_into_model_organization_id, temperature_k)
  VALUES (:'ns', pg_temp.u('ca', 12), :'ns', :'org', :'ns', pg_temp.u('da', 37), :'ns', pg_temp.u('aa', 1), :'ns', :'org', :'ns', pg_temp.u('da', 38), :'ns', pg_temp.u('aa', 2), :'ns', :'org', 194.65);
SELECT lives_ok($statement$UPDATE procedure_templates SET state_id = 'published' WHERE id IN (SELECT pg_temp.u('ca', n) FROM generate_series(1, 12) n);
  SET CONSTRAINTS ALL IMMEDIATE$statement$, 'every step template of the basic collection publishes');
SET CONSTRAINTS ALL DEFERRED;

-- ca13, the loop body run once per sample: C6 photographs the plant, C8 its label when it has one, C10 pairs it with
-- its tube, then C11 cuts, C12 wraps, C13 tubes and C14 preserves the sample.
SELECT pg_temp.new_template(pg_temp.u('ca', 13), 'collect sample');
SELECT pg_temp.new_slot(pg_temp.u('da', 40), pg_temp.u('ca', 13), 'sample', pg_temp.u('aa', 9), 'produced', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 41), pg_temp.u('ca', 13), 'plant', pg_temp.u('aa', 8), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 42), pg_temp.u('ca', 13), 'tube', pg_temp.u('aa', 1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 43), pg_temp.u('ca', 13), 'box', pg_temp.u('aa', 2), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 44), pg_temp.u('ca', 13), 'phone', pg_temp.u('aa', 4), 'instrument', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 45), pg_temp.u('ca', 13), 'filter', pg_temp.u('aa', 10), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 46), pg_temp.u('ca', 13), 'cap', pg_temp.u('aa', 11), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 47), pg_temp.u('ca', 13), 'plant photo', pg_temp.u('aa', 7), 'produced', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 48), pg_temp.u('ca', 13), 'label photo', pg_temp.u('aa', 7), 'produced', 0, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 49), pg_temp.u('ca', 13), 'pairing photo', pg_temp.u('aa', 7), 'produced', 1, 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 6), pg_temp.u('ca', 13), pg_temp.u('ca', 7), 'C6 photograph the plant', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 8), pg_temp.u('ca', 13), pg_temp.u('ca', 7), 'C8 photograph the label', 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 10), pg_temp.u('ca', 13), pg_temp.u('ca', 8), 'C10 pairing photo', 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 11), pg_temp.u('ca', 13), pg_temp.u('ca', 9), 'C11 cut', 2);
SELECT pg_temp.new_step(pg_temp.u('ea', 12), pg_temp.u('ca', 13), pg_temp.u('ca', 10), 'C12 wrap', 3);
SELECT pg_temp.new_step(pg_temp.u('ea', 13), pg_temp.u('ca', 13), pg_temp.u('ca', 11), 'C13 tube and scan', 4);
SELECT pg_temp.new_step(pg_temp.u('ea', 14), pg_temp.u('ca', 13), pg_temp.u('ca', 12), 'C14 preserve', 5);
UPDATE procedure_template_steps SET optional = TRUE WHERE id = pg_temp.u('ea', 8);
SELECT pg_temp.new_binding(pg_temp.u('ea', 6), pg_temp.u('da', 23), pg_temp.u('da', 44)), pg_temp.new_binding(pg_temp.u('ea', 6), pg_temp.u('da', 24), pg_temp.u('da', 41)),
  pg_temp.new_binding(pg_temp.u('ea', 6), pg_temp.u('da', 25), pg_temp.u('da', 47));
SELECT pg_temp.new_binding(pg_temp.u('ea', 8), pg_temp.u('da', 23), pg_temp.u('da', 44)), pg_temp.new_binding(pg_temp.u('ea', 8), pg_temp.u('da', 24), pg_temp.u('da', 41)),
  pg_temp.new_binding(pg_temp.u('ea', 8), pg_temp.u('da', 25), pg_temp.u('da', 48));
SELECT pg_temp.new_binding(pg_temp.u('ea', 10), pg_temp.u('da', 26), pg_temp.u('da', 44)), pg_temp.new_binding(pg_temp.u('ea', 10), pg_temp.u('da', 27), pg_temp.u('da', 41)),
  pg_temp.new_binding(pg_temp.u('ea', 10), pg_temp.u('da', 28), pg_temp.u('da', 49));
SELECT pg_temp.new_binding(pg_temp.u('ea', 11), pg_temp.u('da', 30), pg_temp.u('da', 41)), pg_temp.new_binding(pg_temp.u('ea', 11), pg_temp.u('da', 31), pg_temp.u('da', 40));
SELECT pg_temp.new_binding(pg_temp.u('ea', 12), pg_temp.u('da', 32), pg_temp.u('da', 45)), pg_temp.new_binding(pg_temp.u('ea', 12), pg_temp.u('da', 33), pg_temp.u('da', 40));
SELECT pg_temp.new_binding(pg_temp.u('ea', 13), pg_temp.u('da', 34), pg_temp.u('da', 42)), pg_temp.new_binding(pg_temp.u('ea', 13), pg_temp.u('da', 35), pg_temp.u('da', 46)),
  pg_temp.new_binding(pg_temp.u('ea', 13), pg_temp.u('da', 36), pg_temp.u('da', 40));
SELECT pg_temp.new_binding(pg_temp.u('ea', 14), pg_temp.u('da', 37), pg_temp.u('da', 42)), pg_temp.new_binding(pg_temp.u('ea', 14), pg_temp.u('da', 38), pg_temp.u('da', 43));
SELECT pg_temp.new_edge(pg_temp.u('ea', 6), pg_temp.u('ea', 8)), pg_temp.new_edge(pg_temp.u('ea', 6), pg_temp.u('ea', 10)),
  pg_temp.new_edge(pg_temp.u('ea', 10), pg_temp.u('ea', 11)), pg_temp.new_edge(pg_temp.u('ea', 11), pg_temp.u('ea', 12)),
  pg_temp.new_edge(pg_temp.u('ea', 12), pg_temp.u('ea', 13)), pg_temp.new_edge(pg_temp.u('ea', 13), pg_temp.u('ea', 14));
SELECT lives_ok($statement$UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('ca', 13); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the per-sample template publishes');
SET CONSTRAINTS ALL DEFERRED;

-- ca20, the collection event: C0 and C0b at the bench before C1 arrives, C2 after C1, C4 after C2 without blocking the
-- event, C5 after C1, and the per-sample step after C1 flowing the event's growing stack of samples.
SELECT pg_temp.new_template(pg_temp.u('ca', 20), 'collection event');
SELECT pg_temp.new_slot(pg_temp.u('da', 50), pg_temp.u('ca', 20), 'tubes', pg_temp.u('aa', 1), 'produced', 1, NULL);
SELECT pg_temp.new_slot(pg_temp.u('da', 51), pg_temp.u('ca', 20), 'box', pg_temp.u('aa', 2), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 52), pg_temp.u('ca', 20), 'coolant', pg_temp.u('aa', 3), 'consumed', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 53), pg_temp.u('ca', 20), 'phone', pg_temp.u('aa', 4), 'instrument', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 54), pg_temp.u('ca', 20), 'ecosystem photo', pg_temp.u('aa', 7), 'produced', 1, 1);
SELECT pg_temp.new_slot(pg_temp.u('da', 55), pg_temp.u('ca', 20), 'plants', pg_temp.u('aa', 8), 'input', 1, NULL);
SELECT pg_temp.new_slot(pg_temp.u('da', 56), pg_temp.u('ca', 20), 'samples', pg_temp.u('aa', 9), 'produced', 1, NULL);
SELECT pg_temp.new_slot(pg_temp.u('da', 57), pg_temp.u('ca', 20), 'filters', pg_temp.u('aa', 10), 'input', 1, NULL);
SELECT pg_temp.new_slot(pg_temp.u('da', 58), pg_temp.u('ca', 20), 'caps', pg_temp.u('aa', 11), 'input', 1, NULL);
SELECT pg_temp.new_step(pg_temp.u('ea', 1), pg_temp.u('ca', 20), pg_temp.u('ca', 1), 'C0 label containers', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 2), pg_temp.u('ca', 20), pg_temp.u('ca', 2), 'C0b prepare transport box', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 3), pg_temp.u('ca', 20), pg_temp.u('ca', 3), 'C1 arrive at site', 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 4), pg_temp.u('ca', 20), pg_temp.u('ca', 4), 'C2 geolocate', 2);
SELECT pg_temp.new_step(pg_temp.u('ea', 5), pg_temp.u('ca', 20), pg_temp.u('ca', 5), 'C4 derive environment', 3);
SELECT pg_temp.new_step(pg_temp.u('ea', 7), pg_temp.u('ca', 20), pg_temp.u('ca', 6), 'C5 photograph ecosystem', 2);
SELECT pg_temp.new_step(pg_temp.u('ea', 9), pg_temp.u('ca', 20), pg_temp.u('ca', 13), 'collect sample', 2);
UPDATE procedure_template_steps SET blocking = FALSE WHERE id = pg_temp.u('ea', 5);
UPDATE procedure_template_steps SET flow_slot_namespace_id = :'ns', flow_slot_id = pg_temp.u('da', 56) WHERE id = pg_temp.u('ea', 9);
SELECT pg_temp.new_binding(pg_temp.u('ea', 1), pg_temp.u('da', 1), pg_temp.u('da', 50));
SELECT pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 2), pg_temp.u('da', 51)), pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 3), pg_temp.u('da', 52));
SELECT pg_temp.new_binding(pg_temp.u('ea', 7), pg_temp.u('da', 6), pg_temp.u('da', 53)), pg_temp.new_binding(pg_temp.u('ea', 7), pg_temp.u('da', 7), pg_temp.u('da', 54));
SELECT pg_temp.new_binding(pg_temp.u('ea', 9), pg_temp.u('da', child), pg_temp.u('da', parent))
  FROM (VALUES (40, 56), (41, 55), (42, 50), (43, 51), (44, 53), (45, 57), (46, 58)) pairs (child, parent);
SELECT pg_temp.new_edge(pg_temp.u('ea', 1), pg_temp.u('ea', 3)), pg_temp.new_edge(pg_temp.u('ea', 2), pg_temp.u('ea', 3)),
  pg_temp.new_edge(pg_temp.u('ea', 3), pg_temp.u('ea', 4)), pg_temp.new_edge(pg_temp.u('ea', 4), pg_temp.u('ea', 5)),
  pg_temp.new_edge(pg_temp.u('ea', 3), pg_temp.u('ea', 7)), pg_temp.new_edge(pg_temp.u('ea', 3), pg_temp.u('ea', 9));
SELECT lives_ok($statement$UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('ca', 20); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the collection event template publishes with its sample loop');
SET CONSTRAINTS ALL DEFERRED;

-- Assets: ba1 and ba2 tubes, ba3 the box, ba4 its dry ice, ba5 the phone, ba6 to ba10 photographs, ba11 and ba12 plants,
-- ba13 and ba14 leaf samples, ba15 and ba16 filters, ba17 and ba18 caps.
SELECT pg_temp.physical_asset(pg_temp.u('ba', n), 'tube ' || n, pg_temp.u('aa', 1), 'volumetric_containers') FROM generate_series(1, 2) n;
INSERT INTO containers (namespace_id, id, organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id)
  SELECT :'ns', pg_temp.u('ba', n), :'ns', :'org', :'ns', pg_temp.u('aa', 1), :'ns', :'org' FROM generate_series(1, 2) n;
INSERT INTO volumetric_containers (namespace_id, id, organization_namespace_id, organization_id, volumetric_container_model_namespace_id, volumetric_container_model_id, volumetric_container_model_organization_namespace_id, volumetric_container_model_organization_id)
  SELECT :'ns', pg_temp.u('ba', n), :'ns', :'org', :'ns', pg_temp.u('aa', 1), :'ns', :'org' FROM generate_series(1, 2) n;
SELECT pg_temp.physical_asset(pg_temp.u('ba', 3), 'transport box', pg_temp.u('aa', 2), 'containers');
INSERT INTO containers (namespace_id, id, organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id)
  VALUES (:'ns', pg_temp.u('ba', 3), :'ns', :'org', :'ns', pg_temp.u('aa', 2), :'ns', :'org');
SELECT pg_temp.physical_asset(pg_temp.u('ba', 4), 'dry ice load', pg_temp.u('aa', 3), 'physical_assets');
SELECT pg_temp.physical_asset(pg_temp.u('ba', 5), 'field phone', pg_temp.u('aa', 6), 'cameras');
INSERT INTO cameras (namespace_id, id, organization_namespace_id, organization_id, commercial_camera_lot_namespace_id, commercial_camera_lot_id, commercial_camera_lot_organization_namespace_id, commercial_camera_lot_organization_id)
  VALUES (:'ns', pg_temp.u('ba', 5), :'ns', :'org', :'ns', pg_temp.u('aa', 6), :'ns', :'org');
SELECT pg_temp.photo(pg_temp.u('ba', n), 'photo ' || n) FROM generate_series(6, 10) n;
SELECT pg_temp.physical_asset(pg_temp.u('ba', n), 'plant ' || n, pg_temp.u('aa', 8), 'sample_sources') FROM generate_series(11, 12) n;
INSERT INTO sample_sources (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id)
  SELECT :'ns', pg_temp.u('ba', n), :'ns', :'org', :'ns', pg_temp.u('aa', 8), :'ns', :'org' FROM generate_series(11, 12) n;
SELECT pg_temp.physical_asset(pg_temp.u('ba', n), 'leaf sample ' || n, pg_temp.u('aa', 9), 'samples') FROM generate_series(13, 14) n;
INSERT INTO samples (namespace_id, id, organization_namespace_id, organization_id, sample_model_namespace_id, sample_model_id, sample_model_organization_namespace_id, sample_model_organization_id, sample_source_model_namespace_id,
    sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id)
  SELECT :'ns', pg_temp.u('ba', n), :'ns', :'org', :'ns', pg_temp.u('aa', 9), :'ns', :'org', :'ns', pg_temp.u('aa', 8), :'ns', :'org' FROM generate_series(13, 14) n;
SELECT pg_temp.physical_asset(pg_temp.u('ba', n), 'filter ' || n, pg_temp.u('aa', 10), 'physical_assets') FROM generate_series(15, 16) n;
SELECT pg_temp.physical_asset(pg_temp.u('ba', n), 'cap ' || n, pg_temp.u('aa', 11), 'physical_assets') FROM generate_series(17, 18) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- The event starts at the bench: C0 labels both tubes, C0b loads the box with dry ice.
SELECT pg_temp.run(pg_temp.u('fa', 20), pg_temp.u('ca', 20), NULL, NULL);
SELECT pg_temp.bind(pg_temp.u('9a', n), pg_temp.u('fa', 20), pg_temp.u('da', slot), pg_temp.u('ba', asset))
  FROM (VALUES (1, 50, 1), (2, 50, 2), (3, 51, 3), (4, 52, 4), (5, 53, 5), (6, 54, 6), (7, 55, 11), (8, 55, 12), (9, 57, 15), (10, 57, 16),
    (11, 58, 17), (12, 58, 18)) bound (n, slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 20), 'in_progress', pg_temp.at(0));
SELECT pg_temp.run(pg_temp.u('fa', 1), pg_temp.u('ca', 1), pg_temp.u('fa', 20), pg_temp.u('ea', 1));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 1), pg_temp.u('da', 1), pg_temp.u('ba', n)) FROM generate_series(1, 2) n;
SELECT pg_temp.move(pg_temp.u('fa', 1), 'in_progress', pg_temp.at(1));
SELECT pg_temp.move(pg_temp.u('fa', 1), 'completed', pg_temp.at(5));
SELECT pg_temp.run(pg_temp.u('fa', 2), pg_temp.u('ca', 2), pg_temp.u('fa', 20), pg_temp.u('ea', 2));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 2), pg_temp.u('da', 2), pg_temp.u('ba', 3));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 2), pg_temp.u('da', 3), pg_temp.u('ba', 4));
SELECT pg_temp.move(pg_temp.u('fa', 2), 'in_progress', pg_temp.at(6));
SELECT pg_temp.move(pg_temp.u('fa', 2), 'completed', pg_temp.at(8));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- On site: C1 opens the visit, C2 fixes the position, C4 starts waiting for its derived values, C5 photographs the ecosystem.
SELECT pg_temp.run(pg_temp.u('fa', 3), pg_temp.u('ca', 3), pg_temp.u('fa', 20), pg_temp.u('ea', 3));
SELECT pg_temp.move(pg_temp.u('fa', 3), 'in_progress', pg_temp.at(30));
SELECT pg_temp.record(pg_temp.u('fa', 3), pg_temp.u('7a', 1), 'wild');
SELECT pg_temp.record(pg_temp.u('fa', 3), pg_temp.u('7a', 2), 'Monte Bondone meadow');
SELECT pg_temp.move(pg_temp.u('fa', 3), 'completed', pg_temp.at(31));
SELECT pg_temp.run(pg_temp.u('fa', 4), pg_temp.u('ca', 4), pg_temp.u('fa', 20), pg_temp.u('ea', 4), 'geopositioning_procedures');
SELECT pg_temp.move(pg_temp.u('fa', 4), 'in_progress', pg_temp.at(32));
UPDATE geopositioning_procedures SET location = 'SRID=4326;POINT(11.04 46.02)', method_id = 'gnss', horizontal_accuracy_m = 4.2, altitude_m = 1553.4,
  fixed_at = pg_temp.at(32) WHERE id = pg_temp.u('fa', 4);
SELECT pg_temp.move(pg_temp.u('fa', 4), 'completed', pg_temp.at(33));
SELECT pg_temp.run(pg_temp.u('fa', 5), pg_temp.u('ca', 5), pg_temp.u('fa', 20), pg_temp.u('ea', 5));
SELECT pg_temp.move(pg_temp.u('fa', 5), 'in_progress', pg_temp.at(34));
SELECT pg_temp.run(pg_temp.u('fa', 7), pg_temp.u('ca', 6), pg_temp.u('fa', 20), pg_temp.u('ea', 7), 'photograph_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 7), pg_temp.u('da', 6), pg_temp.u('ba', 5));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 7), pg_temp.u('da', 7), pg_temp.u('ba', 6));
SELECT pg_temp.move(pg_temp.u('fa', 7), 'in_progress', pg_temp.at(35));
SELECT pg_temp.move(pg_temp.u('fa', 7), 'completed', pg_temp.at(36));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- "Another sample?" adds a sample to the stack, named by its model until C11 cuts it.
SELECT pg_temp.bind_model(pg_temp.u('9a', 13), pg_temp.u('fa', 20), pg_temp.u('da', 56), NULL, pg_temp.u('aa', 9));
SELECT pg_temp.run(pg_temp.u('fa', 9), pg_temp.u('ca', 13), pg_temp.u('fa', 20), pg_temp.u('ea', 9));
SELECT pg_temp.bind_model(gen_random_uuid(), pg_temp.u('fa', 9), pg_temp.u('da', 40), NULL, pg_temp.u('aa', 9), pg_temp.u('9a', 13));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 9), pg_temp.u('da', slot), pg_temp.u('ba', asset))
  FROM (VALUES (41, 11), (42, 1), (43, 3), (44, 5), (45, 15), (46, 17), (47, 7), (49, 8)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 9), 'in_progress', pg_temp.at(40));
SELECT pg_temp.run(pg_temp.u('fa', 10), pg_temp.u('ca', 7), pg_temp.u('fa', 9), pg_temp.u('ea', 6), 'photograph_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 10), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (23, 5), (24, 11), (25, 7)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 10), 'in_progress', pg_temp.at(41));
SELECT pg_temp.move(pg_temp.u('fa', 10), 'completed', pg_temp.at(42));
SELECT pg_temp.run(pg_temp.u('fa', 11), pg_temp.u('ca', 8), pg_temp.u('fa', 9), pg_temp.u('ea', 10), 'photograph_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 11), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (26, 5), (27, 11), (28, 8)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 11), 'in_progress', pg_temp.at(43));
SELECT pg_temp.record(pg_temp.u('fa', 11), pg_temp.u('7a', 5), NULL, TRUE);
SELECT pg_temp.move(pg_temp.u('fa', 11), 'completed', pg_temp.at(44));
SELECT pg_temp.run(pg_temp.u('fa', 12), pg_temp.u('ca', 9), pg_temp.u('fa', 9), pg_temp.u('ea', 11), 'harvesting_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 12), pg_temp.u('da', 30), pg_temp.u('ba', 11));
SELECT pg_temp.bind_model(pg_temp.u('9b', 1), pg_temp.u('fa', 12), pg_temp.u('da', 31), NULL, pg_temp.u('aa', 9));
SELECT pg_temp.move(pg_temp.u('fa', 12), 'in_progress', pg_temp.at(45));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$UPDATE procedure_assets SET asset_namespace_id = pg_temp.ns(pg_temp.u('ba', 13)), asset_id = pg_temp.u('ba', 13), asset_organization_namespace_id = '30000000-0000-7000-8000-000000000001', asset_organization_id = '20000000-0000-7000-8000-000000000001' WHERE id = pg_temp.u('9b', 1);
  SELECT pg_temp.record_number(pg_temp.u('fa', 12), pg_temp.u('7a', 6), 0.002);
  SELECT pg_temp.move(pg_temp.u('fa', 12), 'completed', pg_temp.at(46)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'C11 cuts the first sample within the expected amount');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT asset_id FROM procedure_assets WHERE id = pg_temp.u('9a', 13)), pg_temp.u('ba', 13), 'the cut sample fills its place in the event''s stack');
SELECT pg_temp.run(pg_temp.u('fa', 13), pg_temp.u('ca', 10), pg_temp.u('fa', 9), pg_temp.u('ea', 12), 'packaging_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 13), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (32, 15), (33, 13)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 13), 'in_progress', pg_temp.at(47));
SELECT pg_temp.move(pg_temp.u('fa', 13), 'completed', pg_temp.at(48));
SELECT pg_temp.run(pg_temp.u('fa', 14), pg_temp.u('ca', 11), pg_temp.u('fa', 9), pg_temp.u('ea', 13), 'container_sealing_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 14), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (34, 1), (35, 17), (36, 13)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 14), 'in_progress', pg_temp.at(49));
SELECT pg_temp.move(pg_temp.u('fa', 14), 'completed', pg_temp.at(50));
SELECT pg_temp.run(pg_temp.u('fa', 15), pg_temp.u('ca', 12), pg_temp.u('fa', 9), pg_temp.u('ea', 14), 'storage_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 15), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (37, 1), (38, 3)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 15), 'in_progress', pg_temp.at(51));
UPDATE storage_procedures SET temperature_k = 194.65 WHERE id = pg_temp.u('fa', 15);
SELECT pg_temp.move(pg_temp.u('fa', 15), 'completed', pg_temp.at(52));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 9), 'completed', pg_temp.at(53)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the first sample''s loop completes once C14 preserved it');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT asset_id, container_id FROM asset_moves WHERE kind_id = 'into' AND asset_id IN (pg_temp.u('ba', 13), pg_temp.u('ba', 1)) ORDER BY asset_id$query$,
  $expected$VALUES (pg_temp.u('ba', 1), pg_temp.u('ba', 3)), (pg_temp.u('ba', 13), pg_temp.u('ba', 1))$expected$,
  'C13 puts the sample in its tube and C14 the tube in the box');

-- The second sample: too little tissue comes off at C11, so the cut fails and the sample leaves the loop.
SELECT pg_temp.bind_model(pg_temp.u('9a', 14), pg_temp.u('fa', 20), pg_temp.u('da', 56), NULL, pg_temp.u('aa', 9));
SELECT pg_temp.run(pg_temp.u('fa', 30), pg_temp.u('ca', 13), pg_temp.u('fa', 20), pg_temp.u('ea', 9));
SELECT pg_temp.bind_model(gen_random_uuid(), pg_temp.u('fa', 30), pg_temp.u('da', 40), NULL, pg_temp.u('aa', 9), pg_temp.u('9a', 14));
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 30), pg_temp.u('da', slot), pg_temp.u('ba', asset))
  FROM (VALUES (41, 12), (42, 2), (43, 3), (44, 5), (45, 16), (46, 18), (47, 9), (49, 10)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 30), 'in_progress', pg_temp.at(55));
SELECT pg_temp.run(pg_temp.u('fa', 31), pg_temp.u('ca', 7), pg_temp.u('fa', 30), pg_temp.u('ea', 6), 'photograph_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 31), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (23, 5), (24, 12), (25, 9)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 31), 'in_progress', pg_temp.at(56));
SELECT pg_temp.move(pg_temp.u('fa', 31), 'completed', pg_temp.at(57));
SELECT pg_temp.run(pg_temp.u('fa', 32), pg_temp.u('ca', 8), pg_temp.u('fa', 30), pg_temp.u('ea', 10), 'photograph_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 32), pg_temp.u('da', slot), pg_temp.u('ba', asset)) FROM (VALUES (26, 5), (27, 12), (28, 10)) bound (slot, asset);
SELECT pg_temp.move(pg_temp.u('fa', 32), 'in_progress', pg_temp.at(58));
SELECT pg_temp.record(pg_temp.u('fa', 32), pg_temp.u('7a', 5), NULL, TRUE);
SELECT pg_temp.move(pg_temp.u('fa', 32), 'completed', pg_temp.at(59));
SELECT pg_temp.run(pg_temp.u('fa', 33), pg_temp.u('ca', 9), pg_temp.u('fa', 30), pg_temp.u('ea', 11), 'harvesting_procedures');
SELECT pg_temp.bind(gen_random_uuid(), pg_temp.u('fa', 33), pg_temp.u('da', 30), pg_temp.u('ba', 12));
SELECT pg_temp.bind_model(pg_temp.u('9b', 2), pg_temp.u('fa', 33), pg_temp.u('da', 31), NULL, pg_temp.u('aa', 9));
SELECT pg_temp.move(pg_temp.u('fa', 33), 'in_progress', pg_temp.at(60));
UPDATE procedure_assets SET asset_namespace_id = pg_temp.ns(pg_temp.u('ba', 14)), asset_id = pg_temp.u('ba', 14), asset_organization_namespace_id = '30000000-0000-7000-8000-000000000001', asset_organization_id = '20000000-0000-7000-8000-000000000001' WHERE id = pg_temp.u('9b', 2);
SELECT pg_temp.record_number(pg_temp.u('fa', 33), pg_temp.u('7a', 6), 0.0001);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 33), 'completed', pg_temp.at(61)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000033 records parameter 7a000000-0000-7000-8000-000000000006 outside its strict range without a reason',
  'C11 cannot complete below the strict expected amount');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 33), 'failed', pg_temp.at(61), 'too little tissue on the leaf');
  SELECT pg_temp.move(pg_temp.u('fa', 30), 'failed', pg_temp.at(62), 'sample discarded at the cut'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the cut fails and the second sample''s loop fails with it');
SET CONSTRAINTS ALL DEFERRED;

-- The event closes with its derived values still pending, and they arrive afterwards.
SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 20), 'completed', pg_temp.at(70)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the event completes with one sample preserved, one failed and C4 still waiting');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT binding.asset_id, run.status_id FROM procedure_assets binding
    JOIN procedure_assets flowing ON (flowing.parent_procedure_asset_namespace_id, flowing.parent_procedure_asset_id) = (binding.namespace_id, binding.id)
    JOIN procedures run ON (run.namespace_id, run.id) = (flowing.procedure_namespace_id, flowing.procedure_id)
    WHERE binding.procedure_id = pg_temp.u('fa', 20) AND binding.slot_id = pg_temp.u('da', 56) AND run.step_id = pg_temp.u('ea', 9) ORDER BY run.started_at$query$,
  $expected$VALUES (pg_temp.u('ba', 13), 'completed'::text), (pg_temp.u('ba', 14), 'failed'::text)$expected$,
  'each sample of the event keeps its record and how its loop ended');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('fa', 5)), 'in_progress', 'C4 stays open after the event closed');
SELECT lives_ok($statement$SELECT pg_temp.record_number(pg_temp.u('fa', 5), pg_temp.u('7a', 3), 1561);
  SELECT pg_temp.move(pg_temp.u('fa', 5), 'completed', pg_temp.at(75)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the altitude above sea level arrives and C4 completes after the event');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.record(pg_temp.u('fa', 5), pg_temp.u('7a', 4), 'clear sky, 14 °C'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the weather arrives after C4 closed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$UPDATE procedure_parameter_values SET number_value = 1600 WHERE procedure_id = pg_temp.u('fa', 5) AND parameter_id = pg_temp.u('7a', 3);
  SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure fa000000-0000-7000-8000-000000000005 is completed, so its parameter values cannot change',
  'the altitude, not fillable after close, stays as C4 closed with it');
SET CONSTRAINTS ALL DEFERRED;

RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
