\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(87);

-- A scan model and one scan, whose file the founder attaches before the scan names it.
SELECT pg_temp.new_model('d1000000-0000-7000-8000-000000000001', 'scan model', NULL, 'digital_asset_models');
INSERT INTO digital_asset_models (namespace_id, id, organization_namespace_id, organization_id, mime_type) VALUES
  ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', 'application/pdf');
SELECT pg_temp.new_asset('d1000000-0000-7000-8000-000000000002', 'scan', 'd1000000-0000-7000-8000-000000000001', 'digital_assets');

SELECT lives_ok($$
  INSERT INTO connetto_file_attachments (organization_namespace_id, organization_id, resource_namespace_id, resource_id, file_id, attached_by_user_id)
    VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
      'd1000000-0000-7000-8000-000000000002', decode(repeat('ab', 32), 'hex'), '10000000-0000-7000-8000-000000000001');
  INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id,
      digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', decode(repeat('ab', 32), 'hex'))$$,
  'a writer attaches a file to a digital asset and then names it on the digital asset');
SELECT is((SELECT octet_length(file_id) FROM digital_assets WHERE id = 'd1000000-0000-7000-8000-000000000002'), 32,
  'a file identity of 32 bytes is stored');
RESET ROLE;

CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
CREATE FUNCTION pg_temp.key(prefix TEXT, identifier UUID) RETURNS JSONB LANGUAGE sql IMMUTABLE AS $$
  SELECT jsonb_build_object(prefix || '_namespace_id',
    CASE WHEN identifier IS NOT NULL THEN '30000000-0000-7000-8000-000000000001' END, prefix || '_id', identifier)
$$;
CREATE FUNCTION pg_temp.entity(identifier UUID) RETURNS JSONB LANGUAGE sql IMMUTABLE AS $$
  SELECT jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000001', 'id', identifier,
    'organization_namespace_id', '30000000-0000-7000-8000-000000000001', 'organization_id', '20000000-0000-7000-8000-000000000001')
$$;
CREATE FUNCTION pg_temp.insert_row(target REGCLASS, fields JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  columns TEXT;
BEGIN
  SELECT string_agg(format('%I', name), ', ' ORDER BY name) INTO columns FROM jsonb_object_keys(fields) name;
  EXECUTE format('INSERT INTO %s (%s) SELECT %s FROM jsonb_populate_record(NULL::%s, $1)', target, columns, columns, target) USING fields;
END
$$;
CREATE FUNCTION pg_temp.declare(identifier UUID, resource UUID, owner_table TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('value_declarations', pg_temp.entity(identifier) || pg_temp.key('owner', resource)
    || jsonb_build_object('table_name_id', owner_table, 'ucum_code',
        (SELECT ucum_code FROM quantity_kinds WHERE id = limits->>'quantity_kind_id'))
    || CASE WHEN limits->>'asset_model_id' IS NOT NULL THEN jsonb_build_object(
        'asset_model_organization_namespace_id', '30000000-0000-7000-8000-000000000001',
        'asset_model_organization_id', '20000000-0000-7000-8000-000000000001') ELSE '{}' END || limits)
$$;
CREATE FUNCTION pg_temp.variable(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.declare(pg_temp.u('b1', number), pg_temp.u('cb', template), 'procedure_template_variables', limits);
  SELECT pg_temp.insert_row('procedure_template_variables',
    (pg_temp.entity(pg_temp.u('b1', number)))
    || pg_temp.key('procedure_template', pg_temp.u('cb', template)) || jsonb_build_object('name', variable_name, 'direction_id', direction))
$$;
CREATE FUNCTION pg_temp.value(identifier UUID, declaration UUID, resource UUID, owner_table TEXT, payload JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('public.values', pg_temp.entity(identifier) || pg_temp.key('resource', resource)
    || jsonb_build_object('table_name_id', owner_table, 'declaration_namespace_id', declared.namespace_id, 'declaration_id', declared.id,
      'declaration_owner_namespace_id', declared.owner_namespace_id, 'declaration_owner_id', declared.owner_id,
      'value_kind_id', declared.value_kind_id, 'storage_id', declared.storage_id, 'role_id', declared.role_id,
      'maximum_length', declared.maximum_length, 'clock_checked', declared.clock_checked) || payload)
    FROM value_declarations declared WHERE declared.id = declaration
$$;
CREATE FUNCTION pg_temp.record(number INTEGER, run INTEGER, variable INTEGER, version INTEGER, payload JSONB,
    recorder UUID DEFAULT '10000000-0000-7000-8000-000000000001') RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b1', variable), pg_temp.u('cc', run), 'procedure_values', payload);
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', number))
    || pg_temp.key('procedure', executed.id) || pg_temp.key('procedure_template', executed.procedure_template_id)
    || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', version, 'recorded_by_id', recorder, 'recorded_at', '2000-01-01T00:00:00Z'))
    FROM procedures executed WHERE executed.id = pg_temp.u('cc', run)
$$;
CREATE FUNCTION pg_temp.element(collection INTEGER, asset INTEGER, element_position INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('asset_collection_elements', pg_temp.entity(gen_random_uuid())
    || pg_temp.key('collection', stored.id) || pg_temp.key('collection_resource', stored.resource_id)
    || pg_temp.key('asset', pg_temp.u('da', asset)) || jsonb_build_object('position', element_position))
    FROM public.values stored WHERE stored.id = pg_temp.u('a1', collection)
$$;
CREATE FUNCTION pg_temp.complete(run INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = pg_temp.u('cc', run);
  RESET ROLE;
END
$$;

CREATE FUNCTION pg_temp.start_run(run UUID, template UUID, status TEXT, parent UUID, step UUID, pass BIGINT DEFAULT 1)
RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.new_procedure(run, template, status, parent, step, pass);
  RESET ROLE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER) TO authenticated;
SET ROLE authenticated;
-- A laboratory weighs tubes, dries loads and records the instrument settings.
SELECT pg_temp.new_model(pg_temp.u('d2', 1), 'sample tube', NULL);
SELECT pg_temp.new_model(pg_temp.u('d2', 2), 'graduated sample tube', pg_temp.u('d2', 1));
SELECT pg_temp.new_model(pg_temp.u('d2', 3), 'drying oven', NULL);
SELECT pg_temp.new_model(pg_temp.u('d2', 4), 'unused tube design', pg_temp.u('d2', 1));
SELECT pg_temp.new_asset(pg_temp.u('da', number), 'tube ' || number, pg_temp.u('d2', 2)) FROM generate_series(1, 14) number;
SELECT pg_temp.new_template(pg_temp.u('cb', number), name)
  FROM (VALUES (1, 'weigh'), (2, 'weigh again'), (3, 'dry'), (10, 'sample protocol'), (11, 'follow-up protocol'),
    (12, 'delayed analysis')) templates(number, name);
RESET ROLE;

SELECT lives_ok($$
  SELECT pg_temp.variable(number, 1, name, 'output', limits::jsonb) FROM (VALUES
    (1, 'mass', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100,"range_enforcement_id":"strict","tolerance_percentage":5}'),
    (2, 'piece count', '{"value_kind_id":"integer","storage_id":"integer","minimum_integer":0,"maximum_integer":9223372036854775807}'),
    (3, 'sterile', '{"value_kind_id":"boolean","storage_id":"boolean"}'),
    (4, 'label', '{"value_kind_id":"text","storage_id":"text","maximum_length":4}'),
    (5, 'calibrated at', '{"value_kind_id":"instant","storage_id":"instant","clock_checked":true}'),
    (6, 'sampling location', '{"value_kind_id":"point","storage_id":"point"}'),
    (7, 'external identifier', '{"value_kind_id":"uuid","storage_id":"uuid"}'),
    (8, 'formula', '{"value_kind_id":"molecular_formula","storage_id":"text"}'),
    (9, 'colour', '{"value_kind_id":"choice","storage_id":"text"}'),
    (10, 'gradient', '{"value_kind_id":"json","storage_id":"text","maximum_length":4096}')
  ) declarations(number, name, limits);
  INSERT INTO declaration_choices (namespace_id, id, declaration_namespace_id, declaration_id, resource_namespace_id, resource_id, choice, position, is_default,
      organization_namespace_id, organization_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('a3', 1), '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 9),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 1), 'blue', 1, true,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
  SELECT pg_temp.variable(11, 1, 'sample', 'input',
    jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'input', 'requires_asset', false)
    || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(12, 1, 'chosen model', 'input',
    jsonb_build_object('value_kind_id', 'asset_model', 'storage_id', 'asset_model') || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(13, 1, 'replicates', 'output',
    jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'produced',
      'minimum_count', 0, 'maximum_count', 3, 'shortfall_fails', true) || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(14, 1, 'instrument', 'input',
    jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'instrument', 'requires_asset', false)
    || pg_temp.key('asset_model', pg_temp.u('d2', 3)));
  SELECT pg_temp.variable(15, 1, 'product', 'output',
    jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'produced', 'requires_asset', true)
    || pg_temp.key('typing_declaration', pg_temp.u('b1', 12)));
  SELECT pg_temp.variable(16, 1, 'instruction', 'input',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"default_float":10}');
  SELECT pg_temp.variable(17, 1, 'later reading', 'output',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}');
  UPDATE procedure_template_variables SET fillable_after_close = true WHERE id = pg_temp.u('b1', 17);
  SELECT pg_temp.variable(18, 1, 'guideline mass', 'output',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"range_enforcement_id":"guideline","nullable":true}');
  SELECT pg_temp.variable(31, 10, 'batch', 'input',
    jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'input',
      'minimum_count', 0, 'maximum_count', 14, 'shortfall_fails', false) || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(32, 10, 'reference sample', 'input',
    jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'input', 'requires_asset', true)
    || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(33, 10, 'expected mass', 'input',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.variable(34, 10, 'optional observation', 'local',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.variable(41, 3, 'load', 'input',
    jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'input',
      'minimum_count', 3, 'maximum_count', 4, 'shortfall_fails', false) || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(42, 3, 'speed', 'output',
    '{"value_kind_id":"number","storage_id":"float","unit":"{rpm}","minimum_float":0,"maximum_float":10000}');
  SELECT pg_temp.variable(43, 3, 'duration', 'output',
    '{"value_kind_id":"number","storage_id":"float","unit":"s","minimum_float":0,"maximum_float":10000}');
  SELECT pg_temp.variable(44, 3, 'plate', 'input',
    jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'input',
      'minimum_count', 0, 'maximum_count', 5, 'shortfall_fails', false) || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(45, 3, 'strict load', 'input',
    jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'input',
      'minimum_count', 6, 'maximum_count', 8, 'shortfall_fails', true) || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(51, 11, 'previous mass', 'input',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the protocol declares its readings, samples, loads and instructions');
SET CONSTRAINTS ALL DEFERRED;

INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id, required)
  SELECT '30000000-0000-7000-8000-000000000001', pg_temp.u('7b', number), '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', number),
    'note', 'number', 'ratio', false FROM unnest(ARRAY[1, 2, 3, 11]) number;
SELECT pg_temp.variable(21, 2, 'sample', 'input',
  jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'input', 'requires_asset', false)
  || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 1), pg_temp.u('cb', 2), pg_temp.u('cb', 3));
SET ROLE authenticated;
SELECT pg_temp.new_step(pg_temp.u('b3', 1), pg_temp.u('cb', 10), pg_temp.u('cb', 1), 'weigh each', 0);
SELECT pg_temp.new_alternative(pg_temp.u('b3', 1), pg_temp.u('cb', 2), 1);
SELECT pg_temp.new_step(pg_temp.u('b3', 2), pg_temp.u('cb', 10), pg_temp.u('cb', 3), 'dry loads', 1);
SELECT pg_temp.new_step(pg_temp.u('b3', 3), pg_temp.u('cb', 10), pg_temp.u('cb', 1), 'store tubes', 2);
SELECT pg_temp.new_step(pg_temp.u('b3', 4), pg_temp.u('cb', 10), pg_temp.u('cb', 1), 'retrieve tubes', 3);
SELECT pg_temp.new_step(pg_temp.u('b3', 5), pg_temp.u('cb', 10), pg_temp.u('cb', 1), 'discard tubes', 4);
SELECT pg_temp.new_step(pg_temp.u('b3', 7), pg_temp.u('cb', 12), pg_temp.u('cb', 1), 'send for later analysis', 0);
SELECT pg_temp.new_step(pg_temp.u('b3', 8), pg_temp.u('cb', 12), pg_temp.u('cb', 1), 'record the dispatch', 1);
SELECT pg_temp.new_edge(pg_temp.u('b3', 7), pg_temp.u('b3', 8));
RESET ROLE;
UPDATE procedure_template_steps SET blocking = false WHERE id = pg_temp.u('b3', 7);
UPDATE procedure_template_steps SET optional = true WHERE id = pg_temp.u('b3', 3);
UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001',
  for_each_variable_id = pg_temp.u('b1', 31) WHERE parent_template_id = pg_temp.u('cb', 10);
SELECT pg_temp.new_rule(pg_temp.u('b2', 1), pg_temp.u('cb', 10), 'iteration < 8');
SELECT pg_temp.alternative_rule(pg_temp.u('b3', 1), 0, pg_temp.u('b2', 1));
UPDATE procedure_template_steps SET repeated = true, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001',
  decision_rule_id = pg_temp.u('b2', 1) WHERE id = pg_temp.u('b3', 2);

SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 80), pg_temp.u('b1', 16), pg_temp.u('cb', 10), 'procedure_template_argument_values', '{"float_value":10}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 80))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('step', pg_temp.u('b3', 1))
    || pg_temp.key('child_template', pg_temp.u('cb', 1)) || pg_temp.key('child_variable', pg_temp.u('b1', 16)));
  UPDATE public.values SET float_value = 12 WHERE id = pg_temp.u('a1', 80);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a draft call stores and replaces its fixed mass instruction');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id)
    VALUES ('sample_minimum', 'boolean', 'constraint', 'Minimum sample mass', 'Compares the mass with a minimum.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      'a4f00000-0000-7000-8000-000000000011');
  SELECT pg_temp.insert_row('value_declarations',
    jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', pg_temp.u('b7', 1),
      'table_name_id', 'catalog_function_parameters', 'owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      'owner_id', 'a4f00000-0000-7000-8000-000000000011', 'organization_namespace_id', NULL, 'organization_id', NULL, 'value_kind_id', 'number', 'storage_id', 'float',
      'minimum_float', 0, 'maximum_float', 100));
  SELECT pg_temp.insert_row('catalog_function_parameters',
    jsonb_build_object('owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'owner_id', 'a4f00000-0000-7000-8000-000000000011',
      'namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', pg_temp.u('b7', 1),
      'catalog_function_id', 'sample_minimum', 'position', 1, 'name', 'minimum', 'label', 'Minimum',
      'description', 'Minimum sample mass.', 'value_kind_id', 'number', 'unit_text', '', 'unit_rule_id', 'any', 'ratio_scale', false));
  SELECT pg_temp.insert_row('procedure_template_constraints', pg_temp.entity(pg_temp.u('b8', 1))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 10)) || '{"catalog_function_id":"sample_minimum"}');
  SELECT pg_temp.insert_row('procedure_template_constraint_arguments', pg_temp.entity(pg_temp.u('b8', 2))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 10)) || pg_temp.key('constraint', pg_temp.u('b8', 1)) || '{"position":1,"fixed":true}');
  SELECT pg_temp.value(pg_temp.u('a1', 81), pg_temp.u('b7', 1), pg_temp.u('cb', 10), 'procedure_template_constraint_argument_values', '{"float_value":2}');
  SELECT pg_temp.insert_row('procedure_template_constraint_argument_values', pg_temp.entity(pg_temp.u('a1', 81))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 10)) || pg_temp.key('constraint', pg_temp.u('b8', 1))
    || jsonb_build_object('declaration_owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      'declaration_owner_id', 'a4f00000-0000-7000-8000-000000000011', 'declaration_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'declaration_id', pg_temp.u('b7', 1),
      'catalog_function_id', 'sample_minimum', 'position', 1));
  UPDATE public.values SET float_value = 3 WHERE id = pg_temp.u('a1', 81);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a draft constraint stores and replaces a fixed value declared by its catalog parameter');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_template_origin_requirements', pg_temp.entity(pg_temp.u('b9', number))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 11)) || pg_temp.key('input_variable', pg_temp.u('b1', 51))
    || pg_temp.key('required_template', pg_temp.u('cb', 1)) || pg_temp.key('required_template_organization', '20000000-0000-7000-8000-000000000001') || pg_temp.key('required_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('input_value_kind_id', 'number', 'presence_id', presence, 'through_sources', false, 'range_enforcement_id', enforcement,
      'maximum_age', CASE WHEN presence = 'required' THEN 86400 END)
    || pg_temp.key('hidden_variable', CASE WHEN presence = 'hidden' THEN pg_temp.u('b1', 9) END))
    FROM (VALUES (1, 'required', 'strict'), (2, 'hidden', 'guideline'), (3, 'hidden', 'strict')) requirements(number, presence, enforcement);
  SELECT pg_temp.insert_row('procedure_template_origin_conditions', pg_temp.entity(pg_temp.u('b8', 3))
    || pg_temp.key('requirement', pg_temp.u('b9', 1)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('required_template', pg_temp.u('cb', 1)) || pg_temp.key('required_template_organization', '20000000-0000-7000-8000-000000000001') || '{"catalog_function_id":"sample_minimum"}');
  SELECT pg_temp.insert_row('procedure_template_origin_condition_arguments', pg_temp.entity(pg_temp.u('b8', 4))
    || pg_temp.key('condition', pg_temp.u('b8', 3)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('required_template', pg_temp.u('cb', 1)) || pg_temp.key('required_template_organization', '20000000-0000-7000-8000-000000000001') || '{"position":1,"fixed":true}');
  SELECT pg_temp.value(pg_temp.u('a1', 82), pg_temp.u('b7', 1), pg_temp.u('cb', 11), 'procedure_template_origin_condition_values', '{"float_value":60}');
  SELECT pg_temp.insert_row('procedure_template_origin_condition_values', pg_temp.entity(pg_temp.u('a1', 82))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 11)) || pg_temp.key('condition', pg_temp.u('b8', 3))
    || jsonb_build_object('declaration_owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      'declaration_owner_id', 'a4f00000-0000-7000-8000-000000000011', 'declaration_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'declaration_id', pg_temp.u('b7', 1),
      'catalog_function_id', 'sample_minimum', 'position', 1));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an origin condition stores a fixed minimum under the parameter declaration of its catalog function');
SET CONSTRAINTS ALL DEFERRED;

UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 11), pg_temp.u('cb', 12));
SELECT pg_temp.insert_row('procedure_template_call_bindings', pg_temp.entity(pg_temp.u('b4', binding))
  || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('step', pg_temp.u('b3', step))
  || pg_temp.key('child_template', pg_temp.u('cb', child)) || pg_temp.key('child_variable', pg_temp.u('b1', variable))
  || pg_temp.key('child_template_organization', '20000000-0000-7000-8000-000000000001')
  || pg_temp.key('parent_variable', pg_temp.u('b1', 31))
  || jsonb_build_object('child_direction_id', (SELECT direction_id FROM procedure_template_variables WHERE id = pg_temp.u('b1', variable)))
  || (SELECT jsonb_build_object('child_has_asset_model', declaration.asset_model_id IS NOT NULL, 'child_has_role', declaration.role_id IS NOT NULL,
      'child_asset_model_namespace_id', declaration.asset_model_namespace_id, 'child_asset_model_id', declaration.asset_model_id, 'child_role_id', declaration.role_id,
      'child_value_kind_id', declaration.value_kind_id, 'parent_value_kind_id', parent_declaration.value_kind_id,
      'batch_asset_model_namespace_id', CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_namespace_id END,
      'batch_asset_model_id', CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_id END,
      'batch_asset_model_organization_namespace_id', CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_organization_namespace_id END,
      'batch_asset_model_organization_id', CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_organization_id END)
      FROM value_declarations declaration CROSS JOIN value_declarations parent_declaration
      WHERE declaration.id = pg_temp.u('b1', variable) AND parent_declaration.id = pg_temp.u('b1', 31)))
  FROM (VALUES (1, 1, 1, 11), (2, 1, 2, 21), (3, 2, 3, 41), (4, 3, 1, 11), (5, 4, 1, 11), (6, 5, 1, 11))
    bindings(binding, step, child, variable);
SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 1)) || pg_temp.key('procedure_template', pg_temp.u('cb', 10))
  || '{"case_id":"failure","action_id":"nothing"}');
UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 10);
SELECT pg_temp.start_run(pg_temp.u('cc', 10), pg_temp.u('cb', 10), 'in_progress', NULL, NULL);
SELECT pg_temp.start_run(pg_temp.u('cc', 1), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);

SELECT lives_ok($$
  SELECT pg_temp.record(1, 1, 1, 1, '{"float_value":12.5}');
  SELECT pg_temp.record(2, 1, 2, 1, '{"integer_value":9223372036854775807}');
  SELECT pg_temp.record(3, 1, 3, 1, '{"boolean_value":true}');
  SELECT pg_temp.record(4, 1, 4, 1, '{"text_value":"tube"}');
  SELECT pg_temp.record(5, 1, 5, 1, jsonb_build_object('instant_value', now() + interval '5 minutes'));
  SELECT pg_temp.record(6, 1, 6, 1, '{"point_value":"SRID=4326;POINT(9 45)"}');
  SELECT pg_temp.record(7, 1, 7, 1, jsonb_build_object('uuid_value', pg_temp.u('ef', 1)));
  SELECT pg_temp.record(8, 1, 8, 1, '{"text_value":"C6H12O6"}');
  SELECT pg_temp.record(9, 1, 9, 1, '{"text_value":"blue"}');
  SELECT pg_temp.record(10, 1, 10, 1, jsonb_build_object('text_value', '[{"time":0,"B":5},{"time":1,"B":20},{"time":2,"B":80},{"time":3,"B":5}]'));
  SELECT pg_temp.record(11, 1, 11, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)));
  SELECT pg_temp.record(12, 1, 12, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)));
  SELECT pg_temp.record(13, 1, 13, 1, '{}');
  SELECT pg_temp.record(14, 1, 14, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)));
  SELECT pg_temp.record(15, 1, 15, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 12)));
  SELECT pg_temp.record(16, 1, 16, 1, '{"float_value":12}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a weighing stores each payload under its declaration and its matching run owner');
SELECT is((SELECT float_value FROM public.values WHERE id = pg_temp.u('a1', 1)), 12.5::DOUBLE PRECISION, 'the measured mass round trips');
SELECT is((SELECT integer_value FROM public.values WHERE id = pg_temp.u('a1', 2)), 9223372036854775807::BIGINT, 'a whole piece count retains its integer payload');
SELECT is((SELECT boolean_value FROM public.values WHERE id = pg_temp.u('a1', 3)), true, 'the sterility reading retains its boolean payload');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 4)), 'tube', 'a label at its declared maximum length round trips');
SELECT is((SELECT instant_value FROM public.values WHERE id = pg_temp.u('a1', 5)), now() + interval '5 minutes', 'a checked calibration instant at the clock bound round trips');
SELECT is((SELECT postgis.ST_AsText(point_value::postgis.geometry) FROM public.values WHERE id = pg_temp.u('a1', 6)), 'POINT(9 45)', 'the sampling location retains its coordinates');
SELECT is((SELECT uuid_value FROM public.values WHERE id = pg_temp.u('a1', 7)), pg_temp.u('ef', 1), 'the external identifier round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 8)), 'C6H12O6', 'the molecular formula round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 9)), 'blue', 'the declared colour round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 10)),
  '[{"time":0,"B":5},{"time":1,"B":20},{"time":2,"B":80},{"time":3,"B":5}]', 'the four gradient rows retain their written text');
SELECT is((SELECT recorded_at FROM procedure_values WHERE id = pg_temp.u('a1', 1)), now(), 'the server stamps the receipt time instead of the supplied time');
SELECT is((SELECT role_id FROM public.values WHERE id = pg_temp.u('a1', 14)), 'instrument', 'an unnamed instrument retains its declared role');
SELECT is((SELECT bound_asset_model_copy_id FROM public.values WHERE id = pg_temp.u('a1', 15)), pg_temp.u('d2', 2),
  'the produced tube names the model chosen by the model input');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(20, 1, 10, 2, jsonb_build_object('text_value', '{ "time": 0, "B": 5 }'));
  SELECT pg_temp.record(21, 1, 10, 3, jsonb_build_object('text_value', '{"B":5,"time":0}'));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', version))
    || pg_temp.key('procedure', pg_temp.u('cc', 1)) || pg_temp.key('variable', pg_temp.u('b1', 10))
    || jsonb_build_object('version', version, 'reason', 'The gradient was entered again from the instrument.', 'flips_decisions', false))
    FROM generate_series(2, 3) version;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'gradient corrections append versions with their reasons');
SELECT results_eq($$SELECT text_value FROM public.values WHERE id IN (pg_temp.u('a1', 20), pg_temp.u('a1', 21)) ORDER BY id$$,
  $$VALUES ('{ "time": 0, "B": 5 }'::text), ('{"B":5,"time":0}'::text)$$, 'spacing and key order survive separate gradient versions');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(31, 10, 31, 1, '{}');
  SELECT pg_temp.record(32, 10, 32, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)));
  SELECT pg_temp.record(33, 10, 33, 1, '{"float_value":12}');
  SELECT pg_temp.element(31, number, number) FROM generate_series(1, 10) number;
  SELECT pg_temp.element(13, number, number - 11) FROM generate_series(12, 14) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the batch holds ten distinct tubes and the weighing produces a collection of three replicates');
SELECT is((SELECT count(*) FROM asset_collection_elements WHERE collection_id = pg_temp.u('a1', 31)), 10::BIGINT,
  'each batch position names one real tube');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(35, 10, 31, 2, '{}');
  SELECT pg_temp.element(35, number, number) FROM generate_series(1, 11) number;
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 4))
    || pg_temp.key('procedure', pg_temp.u('cc', 10)) || pg_temp.key('variable', pg_temp.u('b1', 31))
    || '{"version":2,"reason":"One more tube arrived before the batch step started.","flips_decisions":false}');
  SELECT pg_temp.record(36, 10, 31, 3, '{}');
  SELECT pg_temp.element(36, number, number) FROM generate_series(1, 10) number;
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 5))
    || pg_temp.key('procedure', pg_temp.u('cc', 10)) || pg_temp.key('variable', pg_temp.u('b1', 31))
    || '{"version":3,"reason":"The unused extra tube was withdrawn from the batch.","flips_decisions":false}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'adding a tube and removing an unused tube each store a new batch version');
SELECT is((SELECT count(*) FROM asset_collection_elements WHERE collection_id = pg_temp.u('a1', 31)), 10::BIGINT,
  'the first batch version keeps its recorded membership');
SET CONSTRAINTS ALL DEFERRED;

CREATE FUNCTION pg_temp.sample_run(run INTEGER, sample INTEGER, step INTEGER, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 1), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', step), pass);
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 36),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', sample)
    WHERE id = pg_temp.u('cc', run)
$$;
SELECT lives_ok($$
  SELECT pg_temp.sample_run(100 + number, number, 1) FROM generate_series(1, 10) number;
  SELECT pg_temp.record(100 + number, 100 + number, 1, 1, jsonb_build_object('float_value', number + 10)) FROM generate_series(1, 10) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'ten weighing calls name their batch members and store a mass in each called run');
SELECT lives_ok($$
  SELECT pg_temp.record(111, 101, 11, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)));
  SELECT pg_temp.insert_row('asset_value_inheritances', pg_temp.entity(pg_temp.u('ad', 1))
    || pg_temp.key('value', pg_temp.u('a1', 111)) || pg_temp.key('resource', pg_temp.u('cc', 101))
    || pg_temp.key('parent_value', pg_temp.u('a1', 32)) || pg_temp.key('parent_resource', pg_temp.u('cc', 10)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an inherited sample names its caller value with the same model, asset and input role');
SET CONSTRAINTS ALL DEFERRED;

CREATE FUNCTION pg_temp.load_sample(load INTEGER, sample INTEGER, pass BIGINT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_load_samples', pg_temp.entity(gen_random_uuid())
    || pg_temp.key('load', stored.id) || pg_temp.key('load_resource', stored.resource_id)
    || pg_temp.key('batch', pg_temp.u('a1', 36)) || pg_temp.key('batch_resource', pg_temp.u('cc', 10))
    || pg_temp.key('asset', pg_temp.u('da', sample)) || jsonb_build_object('iteration', pass))
    FROM public.values stored WHERE stored.id = pg_temp.u('a1', load)
$$;
SELECT pg_temp.complete(100 + number) FROM generate_series(1, 10) number;
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2))
    FROM generate_series(201, 203) number;
  SELECT pg_temp.record(number, number, 41, 1, '{}') FROM generate_series(201, 203) number;
  SELECT pg_temp.element(201 + (number - 1) / 4, number, 1 + (number - 1) % 4) FROM generate_series(1, 10) number;
  SELECT pg_temp.load_sample(201 + (number - 1) / 4, number, 1) FROM generate_series(1, 10) number;
  SELECT pg_temp.record(211, 201, 42, 1, '{"float_value":1200}');
  SELECT pg_temp.record(212, 201, 43, 1, '{"float_value":300}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'ten batch samples occupy disjoint loads of four, four and two with one speed and duration per load');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 1))
    || pg_temp.key('value', pg_temp.u('a1', 203)) || pg_temp.key('resource', pg_temp.u('cc', 203))
    || '{"reason":"Only two tubes remain in the batch."}');
  SELECT pg_temp.complete(203);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the short final load stores its deviation and completion');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'aborted', ended_at = now(), note = 'The oven lost power.' WHERE id = pg_temp.u('cc', 201);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 204), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2));
  SELECT pg_temp.record(204, 204, 41, 1, '{}');
  SELECT pg_temp.element(204, number, number) FROM generate_series(1, 4) number;
  SELECT pg_temp.load_sample(204, number, 1) FROM generate_series(1, 4) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the aborted load remains recorded beside a new attempt for its four samples');
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 205), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2));
  SELECT pg_temp.record(205, 205, 41, 1, '{}');
  SELECT pg_temp.element(205, number, position) FROM (VALUES (7, 1), (8, 2), (11, 3)) members(number, position);
  SELECT pg_temp.load_sample(205, 7, 1), pg_temp.load_sample(205, 8, 3);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a load records a first pass and a third pass beside a blank without a batch sample row');
SELECT is((SELECT iteration FROM procedures WHERE id = pg_temp.u('cc', 205)), 1::BIGINT, 'a mixed-pass load keeps pass one on its run');
SELECT is((SELECT count(*) FROM procedure_load_samples WHERE load_id = pg_temp.u('a1', 205) AND asset_id = pg_temp.u('da', 11)),
  0::BIGINT, 'the blank has no source-batch row');
SET CONSTRAINTS ALL DEFERRED;

CREATE FUNCTION pg_temp.decision(number INTEGER, kind TEXT, step INTEGER, sample INTEGER, pass BIGINT, attempt INTEGER,
    reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', 36))
    || pg_temp.key('for_each_asset', pg_temp.u('da', sample))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', attempt, 'override_reason', reason,
      'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()))
$$;
SELECT lives_ok($$
  SELECT pg_temp.decision(1, 'branch', 1, 1, 1, 1, 'The calibrated balance is available.');
  SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', 1))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('chosen_template', pg_temp.u('cb', 1)) || pg_temp.key('proposed_template', pg_temp.u('cb', 2)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a branch decision stores its chosen and proposed alternatives with an override reason');
SELECT lives_ok($$
  SELECT pg_temp.decision(2, 'loop', 2, 1, 1, 1, 'Another drying pass is required.');
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 2))
    || '{"outcome_id":"again","proposed_outcome_id":"done"}');
  SELECT pg_temp.decision(3, 'loop', 2, 2, 1, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 3))
    || '{"outcome_id":"done","proposed_outcome_id":"done"}');
  SELECT pg_temp.decision(4, 'loop', 2, 3, 1, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 4))
    || '{"outcome_id":"failed","proposed_outcome_id":"failed","note":"The tube cracked."}');
  SELECT pg_temp.decision(5, 'loop', 2, 1, 6, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 5))
    || '{"outcome_id":"again","proposed_outcome_id":"again"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'loop decisions store repetition, completion and failure per sample and a repetition beyond five passes');
SELECT lives_ok($$
  SELECT pg_temp.decision(6, 'failure', 2, 4, 1, 1, 'The tube was kept cold during the delay.');
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 6))
    || '{"failed":false,"proposed_failed":true}');
  SELECT pg_temp.decision(7, 'failure', 2, 4, 1, 2);
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 7))
    || '{"failed":true,"note":"Contamination was observed."}');
  SELECT pg_temp.decision(8, 'failure', 2, 5, 1, 1);
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 8))
    || '{"failed":true,"proposed_failed":true,"note":"The sample exceeded its storage time."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'failure decisions store a declined proposal, a later manual failure and a confirmed proposal for another sample');
SELECT lives_ok($$
  SELECT pg_temp.decision(9, 'skip', 1, 6, 1, 1);
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 9)) || '{"note":"Insufficient material for weighing."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a skipped sample stores its note under a skip decision at attempt one');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 1))
    || pg_temp.key('decision', pg_temp.u('de', 2)) || pg_temp.key('value', pg_temp.u('a1', 101))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}');
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 2))
    || pg_temp.key('decision', pg_temp.u('de', 8)) || jsonb_build_object('read_name', 'now', 'now_instant', now() - interval '2 days'));
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 3))
    || pg_temp.key('decision', pg_temp.u('de', 6)) || jsonb_build_object('read_name', 'now', 'now_instant', now() + interval '5 minutes'));
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 4))
    || pg_temp.key('decision', pg_temp.u('de', 1)) || pg_temp.key('unwritten_variable', pg_temp.u('b1', 34))
    || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 10)) || '{"read_name":"optional observation"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'decision inputs store an exact reading, device instants and an unwritten variable as separate forms');

SELECT lives_ok($$
  SELECT pg_temp.record(301, 101, 1, 2, '{"float_value":13.5}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 6))
    || pg_temp.key('procedure', pg_temp.u('cc', 101)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":2,"reason":"The balance tare was corrected.","flips_decisions":true}');
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 1))
    || pg_temp.key('decision', pg_temp.u('de', 2)) || pg_temp.key('step', pg_temp.u('b3', 2))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101))
    || jsonb_build_object('outcome_id', 'done', 'reason', 'The corrected mass meets the dry threshold.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000001', 'confirmed_at', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 1))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}');
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 2))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || jsonb_build_object('read_name', 'now', 'now_instant', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 3))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || pg_temp.key('unwritten_variable', pg_temp.u('b1', 34))
    || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 10)) || '{"read_name":"optional observation"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a correction stores its flip flag, confirmed evaluation, reason and current inputs in all three forms');
SELECT is((SELECT outcome_id FROM procedure_loop_decisions WHERE id = pg_temp.u('de', 2)), 'again',
  'the recorded decision retains its outcome beside the correction evaluation');
SET CONSTRAINTS ALL DEFERRED;

CREATE FUNCTION pg_temp.stop(number INTEGER, kind TEXT, reason TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', number))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', 2)) || jsonb_build_object('stop_kind_id', kind, 'reason', reason,
      'stopped_by_id', '10000000-0000-7000-8000-000000000001', 'stopped_at', now(), 'recorded_at', '2000-01-01T00:00:00Z'))
$$;
CREATE FUNCTION pg_temp.stop_sample(number INTEGER, stop INTEGER, kind TEXT, sample INTEGER, pass BIGINT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_step_stop_samples', pg_temp.entity(pg_temp.u('e4', number))
    || pg_temp.key('stop', pg_temp.u('e3', stop)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('for_each_value', pg_temp.u('a1', 36)) || pg_temp.key('asset', pg_temp.u('da', sample))
    || jsonb_build_object('stop_kind_id', kind, 'iteration', pass))
$$;
SELECT lives_ok($$
  SELECT pg_temp.stop(1, 'ended', 'The tubes cracked in the oven.');
  SELECT pg_temp.stop_sample(number, 1, 'ended', number, 2) FROM generate_series(1, 6) number;
  SELECT pg_temp.stop(2, 'ended', 'The drying oven is unavailable.');
  SELECT pg_temp.stop_sample(number + 10, 2, 'ended', number, 2) FROM generate_series(1, 6) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an active parent records two ends with six distinct sample passes each');
SELECT is((SELECT recorded_at FROM procedure_step_stops WHERE id = pg_temp.u('e3', 2)), now(),
  'the server stamps the receipt of the stop separately from the device instant');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', number))
    || pg_temp.key('stop_sample', pg_temp.u('e4', number + 10))
    || jsonb_build_object('reason', 'The tube was already in the backup oven.',
      'reversed_by_id', '10000000-0000-7000-8000-000000000001', 'reversed_at', now()))
    FROM generate_series(1, 2) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'two ended sample rows each retain one attributed reversal with its reason while the parent remains open');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(302, 1, 1, 2, '{"float_value":120}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 7))
    || pg_temp.key('procedure', pg_temp.u('cc', 1)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":2,"reason":"The sample was weighed with its cap.","flips_decisions":false}');
  SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 2))
    || pg_temp.key('value', pg_temp.u('a1', 302)) || pg_temp.key('resource', pg_temp.u('cc', 1))
    || '{"reason":"The capped sample exceeds the usual range."}');
  SELECT pg_temp.complete(1);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a strict-range reading stores its reason before the weighing completes');
SELECT lives_ok($$
  SELECT pg_temp.record(303, 1, 17, 1, '{"float_value":20}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the completed weighing stores its fillable later reading');
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.start_run(pg_temp.u('cc', 11), pg_temp.u('cb', 11), 'in_progress', NULL, NULL);
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('variable', pg_temp.u('b1', 51)) || pg_temp.key('source_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('source_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('source_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now()));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a root input binds a matching variable of a completed run in another root without selecting a version');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 1))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"reason":"The reference weighing used a capped tube."}');
  SELECT pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', number + 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 2))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || jsonb_build_object('person_id', ('10000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid))
    FROM generate_series(1, 2) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an origin miss stores its reason and a hidden guideline stores a separate row for each of two recorders');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 1))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"flagged_at":"2000-01-01T00:00:00Z"}');
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 2))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 3))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"person_id":"10000000-0000-7000-8000-000000000001"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an ordinary origin flag names no person and a hidden origin flag names its recorder');
SELECT is((SELECT flagged_at FROM procedure_origin_flags WHERE id = pg_temp.u('e8', 1)), now(), 'the server stamps the origin flag');
SELECT lives_ok($$
  SELECT pg_temp.complete(11);
  SELECT pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', 4))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 3))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"person_id":"10000000-0000-7000-8000-000000000001","reason":"The recorder reviewed the allocation before weighing."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a completed run stores the flagged recorder reason without changing its completion');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.declare(pg_temp.u('b6', 1), pg_temp.u('d2', 1), 'model_property_declarations',
    '{"value_kind_id":"number","storage_id":"float","unit":"mL","quantity_kind_id":"volume","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.insert_row('model_property_declarations',
    (pg_temp.entity(pg_temp.u('b6', 1)))
    || pg_temp.key('model', pg_temp.u('d2', 1)) || '{"name":"capacity"}');
  SELECT pg_temp.value(pg_temp.u('a1', 401), pg_temp.u('b6', 1), pg_temp.u('d2', 1), 'model_property_values', '{"float_value":10}');
  SELECT pg_temp.value(pg_temp.u('a1', 402), pg_temp.u('b6', 1), pg_temp.u('d2', 2), 'model_property_values', '{"float_value":15}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 400 + number))
    || pg_temp.key('asset_model', pg_temp.u('d2', number)) || pg_temp.key('declaration', pg_temp.u('b6', 1))
    || pg_temp.key('declaration_model', pg_temp.u('d2', 1))) FROM generate_series(1, 2) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a model and its descendant each store a positive capacity under the ancestor declaration');
SELECT lives_ok($$
  SELECT pg_temp.declare(pg_temp.u('b6', 2), pg_temp.u('d2', 1), 'model_property_declarations',
    '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.insert_row('model_property_declarations',
    (pg_temp.entity(pg_temp.u('b6', 2)))
    || pg_temp.key('model', pg_temp.u('d2', 1)) || '{"name":"tare","applies_to_assets":true}');
  SELECT pg_temp.value(pg_temp.u('a1', 403), pg_temp.u('b6', 2), pg_temp.u('da', 1), 'asset_property_values', '{"float_value":2}');
  SELECT pg_temp.value(pg_temp.u('a1', 404), pg_temp.u('b6', 2), pg_temp.u('da', 1), 'asset_property_values', '{"float_value":2.1}');
  SELECT pg_temp.value(pg_temp.u('a1', 405), pg_temp.u('b6', 2), pg_temp.u('da', 1), 'asset_property_values', '{"float_value":2.2}');
  SELECT pg_temp.insert_row('asset_property_values', pg_temp.entity(pg_temp.u('a1', number))
    || pg_temp.key('asset', pg_temp.u('da', 1)) || pg_temp.key('declaration', pg_temp.u('b6', 2))
    || pg_temp.key('declaration_model', pg_temp.u('d2', 1))
    || jsonb_build_object('holds_from', instant, 'version', version))
    FROM (VALUES (403, '2026-03-01T00:00:00Z', 1), (404, '2026-03-01T00:00:00Z', 2), (405, '2026-06-01T00:00:00Z', 1))
      measurements(number, instant, version);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an asset stores an inherited tare, a correction at the same instant and a later measurement');
SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 406), pg_temp.u('b6', 2), pg_temp.u('da', 2), 'asset_property_values', '{"float_value":12.5}');
  SELECT pg_temp.insert_row('asset_property_values', pg_temp.entity(pg_temp.u('a1', 406))
    || pg_temp.key('asset', pg_temp.u('da', 2)) || pg_temp.key('declaration', pg_temp.u('b6', 2))
    || pg_temp.key('declaration_model', pg_temp.u('d2', 1)) || pg_temp.key('writing_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('writing_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('writing_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('holds_from', now(), 'version', 1));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an asset property stores its writing run and variable with the instant it holds from');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(501, 1, 15, 2, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 13)));
  SELECT pg_temp.record(502, 1, 15, 3, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 12)));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number + 10))
    || pg_temp.key('procedure', pg_temp.u('cc', 1)) || pg_temp.key('variable', pg_temp.u('b1', 15))
    || jsonb_build_object('version', number, 'reason', 'The product label was checked against the notebook.', 'flips_decisions', false))
    FROM generate_series(2, 3) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'product corrections retain the original tube, another tube and a return to the original tube as separate versions');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 501), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(503, 501, 11, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)));
  UPDATE public.values SET bound_asset_namespace_id = '30000000-0000-7000-8000-000000000001', bound_asset_id = pg_temp.u('da', 2)
    WHERE id = pg_temp.u('a1', 503);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an open weighing fills the asset identity of its model-only sample without another value version');

SELECT lives_ok($$
  SELECT pg_temp.record(504, 501, 1, 1, '{"float_value":9}', '10000000-0000-7000-8000-000000000002');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a second recorder stores a mass with their own attribution');
SELECT is((SELECT recorded_by_id FROM procedure_values WHERE id = pg_temp.u('a1', 504)),
  '10000000-0000-7000-8000-000000000002'::UUID, 'the second recorder remains named on the reading');

SELECT lives_ok($$
  SELECT pg_temp.insert_row('public.values',
    (pg_temp.entity(pg_temp.u('a1', 505)) || '{"namespace_id":"30000000-0000-7000-8000-000000000002"}')
    || pg_temp.key('resource', pg_temp.u('cc', 501)) || pg_temp.key('declaration', pg_temp.u('b1', 3))
    || pg_temp.key('declaration_owner', pg_temp.u('cb', 1))
    || '{"table_name_id":"procedure_values","value_kind_id":"boolean","storage_id":"boolean","boolean_value":false}');
  SELECT pg_temp.insert_row('procedure_values',
    (pg_temp.entity(pg_temp.u('a1', 505)) || '{"namespace_id":"30000000-0000-7000-8000-000000000002"}')
    || pg_temp.key('procedure', pg_temp.u('cc', 501)) || pg_temp.key('procedure_template', pg_temp.u('cb', 1))
    || pg_temp.key('variable', pg_temp.u('b1', 3))
    || '{"version":1,"recorded_by_id":"10000000-0000-7000-8000-000000000002"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a colleague reading is stored under the colleague namespace while the run keeps its owner');

SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 2))
    || pg_temp.key('decision', pg_temp.u('de', 1)) || pg_temp.key('step', pg_temp.u('b3', 1))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || pg_temp.key('chosen_template', pg_temp.u('cb', 2))
    || jsonb_build_object('reason', 'The corrected mass requires the other balance.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000002', 'confirmed_at', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 3))
    || pg_temp.key('decision', pg_temp.u('de', 8)) || pg_temp.key('step', pg_temp.u('b3', 2))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101))
    || jsonb_build_object('failed', false, 'reason', 'The corrected reading admits the sample.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000002', 'confirmed_at', now()));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'confirmed evaluations store branch and failure outcomes beside the original decisions');

SELECT lives_ok($$
  SELECT pg_temp.decision(10, 'branch', 1, 7, 1, 1, 'The optional observation has not been recorded.');
  SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', 10))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('chosen_template', pg_temp.u('cb', 1)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a manual branch choice stores a reason with no proposed alternative');

SELECT lives_ok($$
  SELECT pg_temp.stop(3, 'ended', 'The tube was dropped.');
  SELECT pg_temp.stop_sample(31, 3, 'ended', 1, 3);
  SELECT pg_temp.sample_run(601, 1, 3, 1);
  SELECT pg_temp.complete(601);
  SELECT pg_temp.sample_run(602, 1, 4, 1);
  SELECT pg_temp.complete(602);
  SELECT pg_temp.sample_run(603, 3, 5, 1);
  SELECT pg_temp.complete(603);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a third end and the storage, retrieval and disposal runs remain separate records');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 604), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2), 7);
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 36),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', 1)
    WHERE id = pg_temp.u('cc', 604);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a repeated drying run stores a seventh pass for one sample');

SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'failed', ended_at = now(), note = 'The sample leaked.'
    WHERE id IN (pg_temp.u('cc', 604), pg_temp.u('cc', 204));
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a sampled run and a load retain their performer, start and end when recorded as failed');

SELECT lives_ok($$
  SELECT pg_temp.record(506, 501, 1, 2, '{"float_value":10}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 20))
    || pg_temp.key('procedure', pg_temp.u('cc', 501)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":2,"reason":"The tare was entered incorrectly.","flips_decisions":false}');
  SELECT pg_temp.record(507, 101, 1, 3, '{"float_value":14}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 21))
    || pg_temp.key('procedure', pg_temp.u('cc', 101)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":3,"reason":"The transcription was checked.","flips_decisions":false}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'open and completed weighings both retain successive corrections with their reasons');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 701), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(701, 701, 1, 1, '{"float_value":120}');
  SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 3))
    || pg_temp.key('value', pg_temp.u('a1', 701)) || pg_temp.key('resource', pg_temp.u('cc', 701))
    || '{"reason":"The control tube includes its cap."}');
  DELETE FROM resources WHERE id = pg_temp.u('cc', 701);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'deleting a control run through its resource removes its value and deviation');
SELECT is((SELECT count(*) FROM public.values WHERE resource_id = pg_temp.u('cc', 701)), 0::BIGINT,
  'the deleted control run leaves no value');
SELECT is((SELECT count(*) FROM value_deviations WHERE resource_id = pg_temp.u('cc', 701)), 0::BIGINT,
  'the deleted control run leaves no value reason');

SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 801), pg_temp.u('b6', 1), pg_temp.u('d2', 4), 'model_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 801))
    || pg_temp.key('asset_model', pg_temp.u('d2', 4)) || pg_temp.key('declaration', pg_temp.u('b6', 1))
    || pg_temp.key('declaration_model', pg_temp.u('d2', 1)));
  DELETE FROM public.values WHERE id = pg_temp.u('a1', 801);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an unused tube design acquires and removes a capacity value');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  INSERT INTO apps (namespace_id, id, organization_namespace_id, organization_id, name) VALUES
    ('30000000-0000-7000-8000-000000000001', pg_temp.u('f1', 1), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', 'balance recorder');
  INSERT INTO app_list_versions (app_namespace_id, app_id, organization_namespace_id, organization_id, version) VALUES
    ('30000000-0000-7000-8000-000000000001', pg_temp.u('f1', 1), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', 1);
  INSERT INTO app_installations (namespace_id, id, app_namespace_id, app_id, organization_namespace_id, organization_id, accepted_version, owned_namespace_id) VALUES
    ('30000000-0000-7000-8000-000000000001', pg_temp.u('f2', 1), '30000000-0000-7000-8000-000000000001', pg_temp.u('f1', 1),
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1, '30000000-0000-7000-8000-000000000003');
  SELECT pg_temp.value(pg_temp.u('a1', 802), pg_temp.u('b1', 2), pg_temp.u('cc', 501), 'procedure_values', '{"integer_value":40}');
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 802))
    || pg_temp.key('procedure', pg_temp.u('cc', 501)) || pg_temp.key('procedure_template', pg_temp.u('cb', 1))
    || pg_temp.key('variable', pg_temp.u('b1', 2)) || pg_temp.key('recorded_by_installation', pg_temp.u('f2', 1)) || '{"version":1}');
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', 20))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('for_each_value', pg_temp.u('a1', 36))
    || pg_temp.key('for_each_asset', pg_temp.u('da', 10)) || pg_temp.key('decided_by_installation', pg_temp.u('f2', 1))
    || jsonb_build_object('decision_kind_id', 'skip', 'iteration', 1, 'attempt', 1, 'decided_at', now()));
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 20)) || '{"note":"The automatic balance has no reading."}');
  SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', 4))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', 2)) || pg_temp.key('stopped_by_installation', pg_temp.u('f2', 1))
    || jsonb_build_object('stop_kind_id', 'ended', 'reason', 'The instrument stopped responding.', 'stopped_at', now()));
  SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', 3))
    || pg_temp.key('stop_sample', pg_temp.u('e4', 13)) || pg_temp.key('reversed_by_installation', pg_temp.u('f2', 1))
    || jsonb_build_object('reason', 'The instrument recovered its buffered readings.', 'reversed_at', now()));
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 2))
    || pg_temp.key('procedure', pg_temp.u('cc', 501)) || pg_temp.key('procedure_template', pg_temp.u('cb', 1))
    || pg_temp.key('variable', pg_temp.u('b1', 16)) || pg_temp.key('source_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('source_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('source_variable', pg_temp.u('b1', 16))
    || pg_temp.key('bound_by_installation', pg_temp.u('f2', 1)) || jsonb_build_object('bound_at', now()));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an installation is the sole recorded actor of its reading, decision, stop, reversal and binding');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2))
    FROM generate_series(206, 207) number;
  SELECT pg_temp.record(number, number, 44, 1, '{}') FROM generate_series(206, 207) number;
  SELECT pg_temp.element(206 + (number - 1) / 5, number, 1 + (number - 1) % 5) FROM generate_series(1, 10) number;
  SELECT pg_temp.load_sample(206 + (number - 1) / 5, number, 1) FROM generate_series(1, 10) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the same ten batch samples are also recorded on two five-sample plates');

SELECT lives_ok($$
  SELECT pg_temp.decision(21, 'skip', 3, 10, 1, 1);
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 21)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an optional storage step stores a skip without a note for an unstarted sample');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 502), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(803, 502, 18, 1, '{"float_value":120}');
  SELECT pg_temp.complete(502);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a weighing stores an out-of-range guideline reading and completion without a value reason');

SELECT lives_ok($$
  SELECT pg_temp.sample_run(703, 8, 4);
  SELECT pg_temp.sample_run(704, 9, 3);
  SELECT pg_temp.complete(703);
  SELECT pg_temp.complete(704);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'independent steps record runs in the reverse of their display positions');

SELECT lives_ok($$
  SELECT pg_temp.complete(202);
  SELECT pg_temp.decision(22, 'loop', 2, 8, 1, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 22)) || '{"outcome_id":"done","proposed_outcome_id":"done"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a load open when its step ended later stores completion and a done decision');

SELECT lives_ok($$
  SELECT pg_temp.stop_sample(32, 2, 'ended', 9, 1);
  SELECT pg_temp.sample_run(705, 4, 4);
  SELECT pg_temp.sample_run(706, 5, 4);
  SELECT pg_temp.sample_run(707, 6, 4);
  SELECT pg_temp.sample_run(708, 7, 4);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an end retains a later sample row while four weighed tubes have downstream calls');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 12), pg_temp.u('cb', 12), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 901), pg_temp.u('cb', 1), 'planned', pg_temp.u('cc', 12), pg_temp.u('b3', 7));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an active parent records its planned nonblocking analysis child');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() WHERE id = pg_temp.u('cc', 901);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 902), pg_temp.u('cb', 1), 'in_progress', pg_temp.u('cc', 12), pg_temp.u('b3', 8));
  SELECT pg_temp.complete(902);
  SELECT pg_temp.complete(12);
  SELECT pg_temp.record(804, 901, 17, 1, '{"float_value":21}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the successor and parent complete while the nonblocking analysis remains open and records its later reading');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('cc', 901)), 'in_progress',
  'the nonblocking analysis remains in progress after its parent completed');

SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  INSERT INTO organizations (namespace_id, id, created_by_id) VALUES
    ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000001');
  INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id) VALUES
    ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002', 'organization',
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002');
  INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES
    ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000001', 'active');
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind) VALUES
    ('30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'project',
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002',
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000002', 'organization');
  RESET ROLE;
  INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind, created_by_id)
    SELECT '30000000-0000-7000-8000-000000000001', identifier, 'ownable', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002',
      'project', '10000000-0000-7000-8000-000000000001' FROM unnest(ARRAY[pg_temp.u('cb', 20), pg_temp.u('d2', 20)]) identifier;
  SELECT pg_temp.insert_row('procedure_templates', pg_temp.entity(pg_temp.u('cb', 20))
    || '{"organization_id":"20000000-0000-7000-8000-000000000002","table_name_id":"procedure_templates","name":"shared reference weighing"}'
    || pg_temp.key('project', '50000000-0000-7000-8000-000000000002') || pg_temp.key('first_version', pg_temp.u('cb', 20)) || pg_temp.key('live', pg_temp.u('cb', 20)));
  SELECT pg_temp.insert_row('asset_models', pg_temp.entity(pg_temp.u('d2', 20))
    || '{"organization_id":"20000000-0000-7000-8000-000000000002","table_name_id":"asset_models","name":"shared reference balance"}'
    || pg_temp.key('project', '50000000-0000-7000-8000-000000000002'));
  SELECT pg_temp.insert_row('value_declarations', pg_temp.entity(pg_temp.u('b1', 90))
    || pg_temp.key('owner', pg_temp.u('cb', 20))
    || '{"organization_id":"20000000-0000-7000-8000-000000000002","table_name_id":"procedure_template_variables","value_kind_id":"number",
      "storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.insert_row('procedure_template_variables',
    (pg_temp.entity(pg_temp.u('b1', 90)))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 20))
    || '{"organization_id":"20000000-0000-7000-8000-000000000002","name":"reference mass","direction_id":"output"}');
  SELECT pg_temp.insert_row('procedure_template_parameters', pg_temp.entity(pg_temp.u('7b', 20))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 20))
    || '{"organization_id":"20000000-0000-7000-8000-000000000002","name":"note","value_kind_id":"number","quantity_kind_id":"ratio","required":false}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 20);
  SELECT pg_temp.start_run(pg_temp.u('cc', 903), pg_temp.u('cb', 20), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(805, 903, 90, 1, '{"float_value":10}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a local run stores a reading declared by a template owned by another organization');

SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 21), 'local reference weighing');
  RESET ROLE;
  SELECT pg_temp.variable(91, 21, 'external balance', 'input',
    jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'instrument', 'requires_asset', false)
    || pg_temp.key('asset_model', pg_temp.u('d2', 20)) || '{"asset_model_organization_id":"20000000-0000-7000-8000-000000000002"}');
  SELECT pg_temp.insert_row('procedure_template_parameters', pg_temp.entity(pg_temp.u('7b', 21))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 21))
    || '{"name":"note","value_kind_id":"number","quantity_kind_id":"ratio","required":false}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 21);
  SELECT pg_temp.start_run(pg_temp.u('cc', 904), pg_temp.u('cb', 21), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(806, 904, 91, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 20)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a local instrument value names a model owned by another organization');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 208), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2));
  SELECT pg_temp.record(208, 208, 45, 1, '{}');
  SELECT pg_temp.element(208, number, number) FROM generate_series(1, 8) number;
  SELECT pg_temp.load_sample(208, number, 2) FROM generate_series(1, 8) number;
  SELECT pg_temp.decision(30 + number, 'failure', 2, number, 2, 1) FROM generate_series(1, 2) number;
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 30 + number))
    || '{"failed":true,"note":"The tube leaked during drying."}') FROM generate_series(1, 2) number;
  SELECT pg_temp.complete(208);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an eight-sample strict load stores two sample failures and its completion');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 503), pg_temp.u('cb', 11), 'in_progress', NULL, NULL);
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 3))
    || pg_temp.key('procedure', pg_temp.u('cc', 503)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('variable', pg_temp.u('b1', 51)) || pg_temp.key('source_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('source_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('source_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now()));
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 3))
    || pg_temp.key('procedure', pg_temp.u('cc', 503)) || pg_temp.key('requirement', pg_temp.u('b9', 2))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"person_id":"10000000-0000-7000-8000-000000000001"}');
  SELECT pg_temp.complete(503);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a completed follow-up retains its guideline flag without a recorder reason');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 13), pg_temp.u('cb', 12), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 905), pg_temp.u('cb', 1), 'in_progress', pg_temp.u('cc', 13), pg_temp.u('b3', 7));
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'aborted', ended_at = now(), note = 'The shipment was cancelled.' WHERE id = pg_temp.u('cc', 13);
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a parent with an open analysis child records its abort');

SELECT lives_ok($$
  SELECT pg_temp.record(807, 10, 34, 1, '{"float_value":9}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the optional observation gains its first value after a decision recorded an unwritten read');

SELECT lives_ok($$
  DELETE FROM resources WHERE id = 'd1000000-0000-7000-8000-000000000002';
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'deleting the scan resource removes its attached digital asset');
SELECT is((SELECT count(*) FROM connetto_file_attachments WHERE resource_id = 'd1000000-0000-7000-8000-000000000002'), 0::BIGINT,
  'the deleted scan leaves no attachment');
SELECT * FROM finish();
ROLLBACK;
