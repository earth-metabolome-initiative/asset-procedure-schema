\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(1014);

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
  'T654 a writer attaches a file to a digital asset and then names it on the digital asset');
SELECT is((SELECT octet_length(file_id) FROM digital_assets WHERE id = 'd1000000-0000-7000-8000-000000000002'), 32,
  'T655 a file identity of 32 bytes is stored');
RESET ROLE;
-- A digital asset names a file attached to it.
SAVEPOINT digital_files;
SET ROLE authenticated;
SELECT pg_temp.new_asset('d1000000-0000-7000-8000-000000000003', 'second scan', 'd1000000-0000-7000-8000-000000000001', 'digital_assets');
RESET ROLE;
SELECT throws_ok($$
  INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id,
      digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', decode(repeat('ab', 32), 'hex'))$$, '23503',
  'insert or update on table "digital_assets" violates foreign key constraint "digital_assets_file_id_fkey"', 'T654 refuses a file attached to another asset alone');
SELECT throws_ok($$
  INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id,
      digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', decode(repeat('cd', 32), 'hex'))$$, '23503',
  'insert or update on table "digital_assets" violates foreign key constraint "digital_assets_file_id_fkey"', 'T654 refuses a file attached nowhere');
SELECT throws_ok($$
  INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id,
      digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', decode(repeat('ab', 31), 'hex'))$$, '23514',
  'new row for relation "digital_assets" violates check constraint "digital_assets_file_id_length"', 'T655 refuses a file identity of 31 bytes');
SELECT throws_like($$DELETE FROM connetto_file_attachments WHERE resource_id = 'd1000000-0000-7000-8000-000000000002'$$, '%foreign key constraint "digital_assets_file_id_fkey"%',
  'T656 keeps an attachment a digital asset names');
ROLLBACK TO digital_files;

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
  SET CONSTRAINTS public.values_owner_row DEFERRED;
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
  'T114 T115 T118 T379 T382 a model and its descendant each store a positive capacity under the ancestor declaration');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SELECT pg_temp.declare(pg_temp.u('b6', number), pg_temp.u('d2', 1), 'model_property_declarations', limits::JSONB), pg_temp.insert_row('model_property_declarations', pg_temp.entity(pg_temp.u('b6', number)) || pg_temp.key('model', pg_temp.u('d2', 1)) || jsonb_build_object('name', name))
    FROM (VALUES (3, 'diameter', '{"value_kind_id":"number","storage_id":"float","unit":"mm","quantity_kind_id":"length","minimum_float":0.1,"maximum_float":100}'), (4, 'media type', '{"value_kind_id":"text","storage_id":"text","maximum_length":255}')) declared(number, name, limits);
  SELECT pg_temp.value(pg_temp.u('a1', 400 + number), pg_temp.u('b6', number), pg_temp.u('d2', 2), 'model_property_values', payload::JSONB), pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 400 + number)) || pg_temp.key('asset_model', pg_temp.u('d2', 2))
      || pg_temp.key('declaration', pg_temp.u('b6', number)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1))) FROM (VALUES (3, '{"float_value":12}'), (4, '{"text_value":"image/svg+xml"}')) held(number, payload);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a tube model stores a diameter and a media type');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT named.name, coalesce(stored.float_value::TEXT, stored.text_value), declared.unit FROM model_property_values held JOIN public.values stored ON stored.id = held.id
    JOIN model_property_declarations named ON named.id = held.declaration_id JOIN value_declarations declared ON declared.id = held.declaration_id WHERE held.asset_model_id = pg_temp.u('d2', 2) ORDER BY named.name$$,
  $$VALUES ('capacity', '15', 'mL'), ('diameter', '12', 'mm'), ('media type', 'image/svg+xml', NULL)$$, 'T382 reads each property in its unit');
SELECT throws_ok($$SELECT pg_temp.value(gen_random_uuid(), pg_temp.u('b6', 3), pg_temp.u('d2', 2), 'model_property_values', '{"float_value":0}')$$, '23514', 'Property or argument is outside its declared range', 'T382 refuses a diameter of zero');
-- The runs below record only the outputs their case is about.
UPDATE value_declarations SET nullable = TRUE WHERE (namespace_id, id) IN (SELECT namespace_id, id FROM procedure_template_variables
  WHERE direction_id = 'output' AND procedure_template_id IN (pg_temp.u('cb', 1), pg_temp.u('cb', 3)));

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
SELECT pg_temp.insert_row('procedure_template_rule_reads', pg_temp.entity(pg_temp.u('b5', 1)) || pg_temp.key('procedure_template', pg_temp.u('cb', 10))
  || pg_temp.key('rule', pg_temp.u('b2', 1)) || '{"name":"optional observation"}');
UPDATE procedure_template_steps SET repeated = true, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001',
  decision_rule_id = pg_temp.u('b2', 1) WHERE id = pg_temp.u('b3', 2);

SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 80), pg_temp.u('b1', 16), pg_temp.u('cb', 10), 'procedure_template_argument_values', '{"float_value":10}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 80))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('step', pg_temp.u('b3', 1))
    || pg_temp.key('child_template', pg_temp.u('cb', 1)) || pg_temp.key('child_variable', pg_temp.u('b1', 16)));
  UPDATE public.values SET float_value = 12 WHERE id = pg_temp.u('a1', 80);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T46 T114 T115 T118 a draft call stores and replaces its fixed mass instruction');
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
  'T114 T115 T611 T612 T613 a draft constraint stores and replaces a fixed value declared by its catalog parameter');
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
  'T114 T115 T613 an origin condition stores a fixed minimum under the parameter declaration of its catalog function');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_like($$SELECT pg_temp.variable(99, 11, 'aside', 'sideways', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_template_variables_direction_id_fkey"%', 'T7 refuses an unlisted direction');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 99)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11)) || '{"case_id":"delay","action_id":"nothing"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_template_statements_case_id_fkey"%', 'T7 refuses an unlisted case');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 99)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11)) || '{"case_id":"failure","action_id":"shout"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_template_statements_action_id_fkey"%', 'T7 refuses an unlisted action');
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
  'T94 T100 T106 T108 T111 T112 T113 T114 T115 T116 T117 T118 T124 T126 T127 T376 T435 a weighing stores each payload under its declaration and its matching run owner');
SELECT is((SELECT float_value FROM public.values WHERE id = pg_temp.u('a1', 1)), 12.5::DOUBLE PRECISION, 'T94 T95 the measured mass round trips');
SELECT is((SELECT integer_value FROM public.values WHERE id = pg_temp.u('a1', 2)), 9223372036854775807::BIGINT, 'T102 a whole piece count retains its integer payload');
SELECT is((SELECT boolean_value FROM public.values WHERE id = pg_temp.u('a1', 3)), true, 'T103 the sterility reading retains its boolean payload');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 4)), 'tube', 'T96 T108 a label at its declared maximum length round trips');
SELECT is((SELECT instant_value FROM public.values WHERE id = pg_temp.u('a1', 5)), now() + interval '5 minutes', 'T100 T111 a checked calibration instant at the clock bound round trips');
SELECT is((SELECT postgis.ST_AsText(point_value::postgis.geometry) FROM public.values WHERE id = pg_temp.u('a1', 6)), 'POINT(9 45)', 'T104 the sampling location retains its coordinates');
SELECT is((SELECT uuid_value FROM public.values WHERE id = pg_temp.u('a1', 7)), pg_temp.u('ef', 1), 'T105 the external identifier round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 8)), 'C6H12O6', 'T34 T98 T335 the molecular formula round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 9)), 'blue', 'T99 the declared colour round trips');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('a1', 10)),
  '[{"time":0,"B":5},{"time":1,"B":20},{"time":2,"B":80},{"time":3,"B":5}]', 'T435 the four gradient rows retain their written text');
SELECT is((SELECT recorded_at FROM procedure_values WHERE id = pg_temp.u('a1', 1)), now(), 'T123 the server stamps the receipt time instead of the supplied time');
SET CONSTRAINTS ALL DEFERRED;
-- What a value row refuses, each write built from the declaration of its variable with the fields the case changes.
CREATE FUNCTION pg_temp.refused_value(variable INTEGER, payload JSONB, refusing_constraint TEXT, description TEXT, owner_table TEXT DEFAULT 'procedure_values')
RETURNS TEXT LANGUAGE sql AS $$
  SELECT throws_like(format('SELECT pg_temp.value(gen_random_uuid(), pg_temp.u(''b1'', %s), pg_temp.u(''cc'', 1), %L, %L); SET CONSTRAINTS ALL IMMEDIATE',
    variable, owner_table, payload), '%constraint "' || refusing_constraint || '"%', description)
$$;
SELECT pg_temp.refused_value(1, '{}', 'values_exact_storage', 'T94 a number without its payload is refused');
SELECT pg_temp.refused_value(1, '{"text_value":"12"}', 'values_exact_storage', 'T94 a number held as a text is refused');
SELECT pg_temp.refused_value(1, '{"float_value":1,"integer_value":1}', 'values_exact_storage', 'T94 a number with a second payload is refused');
SELECT pg_temp.refused_value(2, '{"float_value":1}', 'values_exact_storage', 'T102 an integer held as a number is refused');
SELECT pg_temp.refused_value(3, '{"text_value":"true"}', 'values_exact_storage', 'T103 a boolean held as a text is refused');
SELECT pg_temp.refused_value(5, '{"text_value":"2026-01-01"}', 'values_exact_storage', 'an instant held as a text is refused');
SELECT pg_temp.refused_value(6, '{"text_value":"POINT(9 45)"}', 'values_exact_storage', 'T104 a point held as a text is refused');
SELECT pg_temp.refused_value(7, '{"text_value":"d2000000-0000-7000-8000-000000000001"}', 'values_exact_storage', 'T105 an identifier held as a text is refused');
SELECT pg_temp.refused_value(11, '{}', 'values_exact_storage', 'T94 an asset value without a model is refused');
SELECT pg_temp.refused_value(12, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)), 'values_exact_storage',
  'a model value naming an asset is refused');
SELECT pg_temp.refused_value(13, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)), 'values_exact_storage', 'T94 T137 a collection value with a payload is refused');
SELECT pg_temp.refused_value(1, '{"float_value":"Infinity"}', 'values_float_finite', 'T95 an infinite number is refused');
SELECT pg_temp.refused_value(1, '{"float_value":"NaN"}', 'values_float_finite', 'T95 a number that is not a number is refused');
SELECT pg_temp.refused_value(4, '{"text_value":"tubes"}', 'values_text_length', 'T96 a text longer than its declared maximum is refused');
SELECT pg_temp.refused_value(10, '{"text_value":"[1, 2"}', 'values_json', 'T435 a text that is no JSON is refused under the kind json');
SELECT pg_temp.refused_value(8, '{"text_value":"C6H12Ox"}', 'values_molecular_formula', 'T98 T335 a text that is no molecular formula is refused under its kind');
SELECT pg_temp.refused_value(4, '{"text_value":"tube","maximum_length":null}', 'values_kind_metadata', 'T106 a text without the copied maximum length is refused');
SELECT pg_temp.refused_value(1, '{"float_value":1,"maximum_length":4}', 'values_kind_metadata', 'T106 a number with a maximum length is refused');
SELECT pg_temp.refused_value(5, '{"instant_value":"2026-01-01T00:00:00Z","clock_checked":null}', 'values_kind_metadata', 'T106 an instant without the copied clock flag is refused');
SELECT pg_temp.refused_value(1, '{"float_value":1,"clock_checked":true}', 'values_kind_metadata', 'T106 a number with a clock flag is refused');
SELECT pg_temp.refused_value(14, pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)) || '{"role_id":null}', 'values_kind_metadata',
  'T106 an asset value without the copied role is refused');
SELECT pg_temp.refused_value(1, '{"float_value":1,"role_id":"input"}', 'values_kind_metadata', 'T106 a number with a role is refused');
SELECT pg_temp.refused_value(14, pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)) || '{"role_id":"input"}', 'values_declaration_role_fkey',
  'T107 a role other than the declared one is refused');
SELECT pg_temp.refused_value(4, '{"text_value":"tubes","maximum_length":5}', 'values_declaration_maximum_length_fkey', 'T108 a maximum length larger than the declared one is refused');
SELECT pg_temp.refused_value(5, '{"instant_value":"2026-01-01T00:00:00Z","clock_checked":false}', 'values_declaration_clock_checked_fkey',
  'T111 a clock flag other than the declared one is refused');
SELECT pg_temp.refused_value(2, '{"float_value":1,"integer_value":null,"value_kind_id":"number","storage_id":"float"}', 'values_declaration_fkey',
  'T112 a value of another kind than its declaration is refused');
-- An owner row differing from its value in one field.
CREATE FUNCTION pg_temp.refused_owner(owner_table TEXT, changed JSONB, refusing_constraint TEXT, description TEXT) RETURNS TEXT LANGUAGE sql AS $$
  SELECT throws_like(format($statement$
    SELECT pg_temp.value(%L, pg_temp.u('b1', 2), pg_temp.u('cc', 1), %L, '{"integer_value":1}');
    SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(%L) || pg_temp.key('procedure', pg_temp.u('cc', 1))
      || pg_temp.key('procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('variable', pg_temp.u('b1', 2))
      || '{"version":90,"recorded_by_id":"10000000-0000-7000-8000-000000000001"}' || %L::jsonb);
    SET CONSTRAINTS ALL IMMEDIATE$statement$, identifier, owner_table, identifier, changed), '%constraint "' || refusing_constraint || '"%', description)
    FROM gen_random_uuid() identifier
$$;
SELECT pg_temp.refused_owner('model_property_values', '{}', 'procedure_values_value_fkey', 'T115 an owner row of another kind than the value names is refused');
SELECT pg_temp.refused_owner('procedure_values', pg_temp.key('variable', pg_temp.u('b1', 1)), 'procedure_values_value_owner_fkey',
  'T117 an owner row naming another variable than its value is refused');
SELECT pg_temp.refused_owner('procedure_values', '{"organization_id":"20000000-0000-7000-8000-000000000009"}', 'procedure_values_procedure_fkey',
  'T116 an owner row of another organization than its run is refused');
SELECT pg_temp.refused_owner('procedure_values', pg_temp.key('procedure', pg_temp.u('cc', 99)), 'procedure_values_value_fkey',
  'T118 an owner row naming another run than its value is refused');
SELECT pg_temp.refused_owner('procedure_values', pg_temp.key('variable', pg_temp.u('b1', 42)), 'procedure_values_variable_fkey',
  'T113 a value of a variable of another template than the run is refused');
-- What a trigger refuses, naming the refusal in its message.
CREATE FUNCTION pg_temp.refused_by_message(variable INTEGER, payload JSONB, message TEXT, description TEXT) RETURNS TEXT LANGUAGE sql AS $$
  SELECT throws_ok(format('SELECT pg_temp.value(gen_random_uuid(), pg_temp.u(''b1'', %s), pg_temp.u(''cc'', 1), ''procedure_values'', %L)', variable, payload),
    '23514', message, description)
$$;
SELECT pg_temp.refused_by_message(9, '{"text_value":"red"}', 'Undeclared choice', 'T99 a colour outside the declared choices is refused');
SELECT pg_temp.refused_by_message(5, jsonb_build_object('instant_value', now() + interval '5 minutes 1 second'), 'Instant exceeds clock tolerance',
  'T100 a checked instant past the tolerance of the server clock is refused');
SAVEPOINT nested_json;
SELECT lives_ok($$SELECT pg_temp.record(91, 1, 10, 2, jsonb_build_object('text_value', repeat('[', 1000) || repeat(']', 1000)))$$,
  'T642 a JSON value nested 1000 deep is stored');
SELECT pg_temp.refused_by_message(10, jsonb_build_object('text_value', repeat('[', 1001) || repeat(']', 1001)), 'JSON value exceeds nesting bound',
  'T642 a JSON value nested 1001 deep is refused');
SELECT lives_ok($$SELECT pg_temp.record(92, 1, 10, 3, jsonb_build_object('text_value', '["' || repeat('[\"', 1200) || '"]'))$$,
  'brackets inside the strings of a JSON value do not count as nesting');
ROLLBACK TO nested_json;
SELECT throws_ok(format($$SELECT pg_temp.value(gen_random_uuid(), pg_temp.u('b1', 2), pg_temp.u('cc', 1), %L, '{"integer_value":1}'); SET CONSTRAINTS ALL IMMEDIATE$$,
    owner_table), '23514', 'Value requires its owner row', 'T114 T611 a value naming ' || owner_table || ' without its row there is refused')
  FROM unnest(ARRAY['procedure_values', 'model_property_values', 'asset_property_values', 'procedure_template_argument_values',
    'procedure_template_origin_condition_values', 'procedure_template_constraint_argument_values']) owner_table;
SELECT is((SELECT count(*) FROM unnest(ARRAY['procedure_values', 'model_property_values', 'asset_property_values', 'procedure_template_argument_values',
    'procedure_template_origin_condition_values', 'procedure_template_constraint_argument_values']) owner_table,
    unnest(ARRAY['authenticated', 'bot_installation', 'delegated']) client WHERE has_table_privilege(client, owner_table, 'DELETE')), 0::BIGINT,
  'no client deletes an owner row apart from its value');
SELECT lives_ok($$SET LOCAL ROLE authenticated; DELETE FROM public.values WHERE id = pg_temp.u('a1', 1); RESET ROLE$$,
  'T438 a client deleting a value of a run raises no error');
RESET ROLE;
SELECT is((SELECT count(*) FROM public.values WHERE id = pg_temp.u('a1', 1)), 1::BIGINT, 'T438 the value of the run stays');
-- A recorded value and its owner row take no other content.
CREATE FUNCTION pg_temp.refused_change(statement TEXT, description TEXT) RETURNS TEXT LANGUAGE sql AS $$
  SELECT throws_ok(statement, '23514', 'Recorded values require a new version', description)
$$;
SELECT pg_temp.refused_change($$UPDATE public.values SET float_value = 13 WHERE id = pg_temp.u('a1', 1)$$, 'T120 a recorded payload is not changed');
SELECT pg_temp.refused_change($$UPDATE public.values SET resource_id = pg_temp.u('cc', 2) WHERE id = pg_temp.u('a1', 1)$$, 'T120 a recorded value keeps its owner');
SELECT pg_temp.refused_change($$UPDATE public.values SET bound_asset_model_id = pg_temp.u('d2', 1) WHERE id = pg_temp.u('a1', 14)$$,
  'a recorded asset value keeps its model');
SELECT pg_temp.refused_change($$UPDATE procedure_values SET version = 7 WHERE id = pg_temp.u('a1', 1)$$, 'the owner row of a recorded value keeps its version');
SELECT pg_temp.refused_change($$UPDATE procedure_values SET iteration = 2 WHERE id = pg_temp.u('a1', 1)$$, 'the owner row of a recorded value keeps its pass');
SELECT is((SELECT role_id FROM public.values WHERE id = pg_temp.u('a1', 14)), 'instrument', 'T106 T107 an unnamed instrument retains its declared role');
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
  'T120 T436 T437 T439 gradient corrections append versions with their reasons');
SELECT results_eq($$SELECT text_value FROM public.values WHERE id IN (pg_temp.u('a1', 20), pg_temp.u('a1', 21)) ORDER BY id$$,
  $$VALUES ('{ "time": 0, "B": 5 }'::text), ('{"B":5,"time":0}'::text)$$, 'T120 T436 spacing and key order survive separate gradient versions');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$
  SELECT pg_temp.record(31, 10, 31, 1, '{}');
  SELECT pg_temp.record(32, 10, 32, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)));
  SELECT pg_temp.record(33, 10, 33, 1, '{"float_value":12}');
  SELECT pg_temp.element(31, number, number) FROM generate_series(1, 10) number;
  SELECT pg_temp.element(13, number, number - 11) FROM generate_series(12, 14) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T437 the batch holds ten distinct tubes and the weighing produces a collection of three replicates');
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
  'T149 T171 ten weighing calls name their batch members and store a mass in each called run');
SELECT lives_ok($$
  SELECT pg_temp.record(111, 101, 11, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 1)));
  SELECT pg_temp.insert_row('asset_value_inheritances', pg_temp.entity(pg_temp.u('ad', 1))
    || pg_temp.key('value', pg_temp.u('a1', 111)) || pg_temp.key('resource', pg_temp.u('cc', 101))
    || pg_temp.key('parent_value', pg_temp.u('a1', 32)) || pg_temp.key('parent_resource', pg_temp.u('cc', 10)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T131 T132 T133 T134 T136 T437 an inherited sample names its caller value with the same model, asset and input role');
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
  'T153 T154 T155 T156 T160 T437 T652 ten batch samples occupy disjoint loads of four, four and two with one speed and duration per load');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 1))
    || pg_temp.key('value', pg_temp.u('a1', 203)) || pg_temp.key('resource', pg_temp.u('cc', 203))
    || '{"reason":"Only two tubes remain in the batch."}');
  SELECT pg_temp.complete(203);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T164 T437 T439 the short final load stores its deviation and completion');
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
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.complete(204);

CREATE FUNCTION pg_temp.decision(number INTEGER, kind TEXT, step INTEGER, sample INTEGER, pass BIGINT, attempt INTEGER,
    reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', 36))
    || pg_temp.key('for_each_asset', pg_temp.u('da', sample))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', attempt, 'override_reason', reason,
      'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()))
$$;
-- Dries tube 1 alone at a pass, and decides that it needs another.
CREATE FUNCTION pg_temp.dry_once(run INTEGER, pass INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2), pass);
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 36),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', 1) WHERE id = pg_temp.u('cc', run);
  SELECT pg_temp.complete(run)
$$;
CREATE FUNCTION pg_temp.dry_again(run INTEGER, pass INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.dry_once(run, pass);
  SELECT pg_temp.decision(run, 'loop', 2, 1, pass, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', run)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || '{"outcome_id":"again","proposed_outcome_id":"again"}')
$$;
SELECT throws_like($$SELECT pg_temp.decision(1, 'branch', 1, 1, 1, 1, 'The calibrated balance is available.'); SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('chosen_template', pg_temp.u('cb', 1)) || pg_temp.key('proposed_template', pg_temp.u('cb', 2)))$$,
  '%violates foreign key constraint "procedure_branch_decisions_%', 'T684 refuses the alternative of a decision under another run');
SELECT lives_ok($$
  SELECT pg_temp.decision(1, 'branch', 1, 1, 1, 1, 'The calibrated balance is available.');
  SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('chosen_template', pg_temp.u('cb', 1)) || pg_temp.key('proposed_template', pg_temp.u('cb', 2)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a branch decision stores its chosen and proposed alternatives with an override reason');
SELECT throws_like($$SELECT pg_temp.decision(3, 'loop', 2, 2, 1, 1); SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || '{"outcome_id":"done","proposed_outcome_id":"done"}')$$,
  '%violates foreign key constraint "procedure_loop_decisions_%', 'T684 refuses the outcome of a loop decision under another run');
SELECT lives_ok($$
  SELECT pg_temp.decision(2, 'loop', 2, 1, 1, 1, 'Another drying pass is required.');
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 2)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"outcome_id":"again","proposed_outcome_id":"done"}');
  SELECT pg_temp.decision(3, 'loop', 2, 2, 1, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"outcome_id":"done","proposed_outcome_id":"done"}');
  SELECT pg_temp.decision(4, 'loop', 2, 3, 1, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 4)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"outcome_id":"failed","proposed_outcome_id":"failed","note":"The tube cracked."}');
  SELECT pg_temp.dry_again(603 + pass, pass) FROM generate_series(2, 5) pass;
  SELECT pg_temp.dry_once(609, 6);
  SELECT pg_temp.decision(5, 'loop', 2, 1, 6, 1);
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 5)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"outcome_id":"again","proposed_outcome_id":"again"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'loop decisions store repetition, completion and failure per sample and a repetition beyond five passes');
SELECT throws_like($$SELECT pg_temp.decision(8, 'failure', 2, 9, 1, 1); SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 8)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || '{"failed":true,"proposed_failed":true,"note":"The sample exceeded its storage time."}')$$,
  '%violates foreign key constraint "procedure_failure_decisions_%', 'T684 refuses the outcome of a failure decision under another run');
SELECT lives_ok($$
  SELECT pg_temp.decision(6, 'failure', 2, 4, 1, 1, 'The tube was kept cold during the delay.');
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 6)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"failed":false,"proposed_failed":true}');
  SELECT pg_temp.decision(7, 'failure', 2, 4, 1, 2);
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 7)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"failed":true,"note":"Contamination was observed."}');
  SELECT pg_temp.decision(8, 'failure', 2, 9, 1, 1);
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 8)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || '{"failed":true,"proposed_failed":true,"note":"The sample exceeded its storage time."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'failure decisions store a declined proposal, a later manual failure and a confirmed proposal for another sample');
SELECT throws_like($$SELECT pg_temp.decision(9, 'skip', 3, 6, 1, 1); SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 9)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || '{"note":"Insufficient material for storage."}')$$,
  '%violates foreign key constraint "procedure_skip_decisions_%', 'T684 refuses the note of a skip under another run');
SELECT lives_ok($$
  SELECT pg_temp.decision(9, 'skip', 3, 6, 1, 1);
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 9)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || '{"note":"Insufficient material for storage."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a skipped sample stores its note under a skip decision at attempt one');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_like($$SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || pg_temp.key('decision', pg_temp.u('de', 2)) || pg_temp.key('value', pg_temp.u('a1', 101)) || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}')$$,
  '%violates foreign key constraint "procedure_decision_inputs_%', 'T684 refuses an input of a decision under another run');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 2)) || pg_temp.key('value', pg_temp.u('a1', 101))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}');
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 2)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 8)) || jsonb_build_object('read_name', 'now', 'now_instant', now() - interval '2 days'));
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 6)) || jsonb_build_object('read_name', 'now', 'now_instant', now() + interval '5 minutes'));
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 4)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 1)) || pg_temp.key('unwritten_variable', pg_temp.u('b1', 34))
    || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 10)) || '{"read_name":"optional observation"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T437 decision inputs store an exact reading, device instants and an unwritten variable as separate forms');

SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SELECT pg_temp.record(301, 101, 1, 2, '{"float_value":13.5}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 6))
    || pg_temp.key('procedure', pg_temp.u('cc', 101)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":2,"reason":"The balance tare was corrected.","flips_decisions":true}');
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 2)) || pg_temp.key('step', pg_temp.u('b3', 2))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101))
    || jsonb_build_object('outcome_id', 'done', 'reason', 'The corrected mass meets the dry threshold.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000001', 'confirmed_at', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}');
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 2)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || jsonb_build_object('read_name', 'now', 'now_instant', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || pg_temp.key('unwritten_variable', pg_temp.u('b1', 34))
    || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 10)) || '{"read_name":"optional observation"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T172 T173 T174 T437 T439 a correction stores its flip flag, confirmed evaluation, reason and current inputs in all three forms');
SELECT is((SELECT outcome_id FROM procedure_loop_decisions WHERE id = pg_temp.u('de', 2)), 'again',
  'the recorded decision retains its outcome beside the correction evaluation');
SET CONSTRAINTS ALL DEFERRED;

-- A second run of the protocol, whose tubes 861 to 874 are all ready to dry.
SET ROLE authenticated;
SELECT pg_temp.new_asset(pg_temp.u('da', number), 'tube ' || number, pg_temp.u('d2', 2)) FROM generate_series(861, 874) number;
RESET ROLE;
SELECT pg_temp.start_run(pg_temp.u('cc', 860), pg_temp.u('cb', 10), 'in_progress', NULL, NULL);
SELECT pg_temp.record(860, 860, 31, 1, '{}');
SELECT pg_temp.element(860, number, number - 860) FROM generate_series(861, 874) number;
CREATE FUNCTION pg_temp.stop(number INTEGER, kind TEXT, reason TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', number))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 860)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', 2)) || jsonb_build_object('stop_kind_id', kind, 'reason', reason,
      'stopped_by_id', '10000000-0000-7000-8000-000000000001', 'stopped_at', now(), 'recorded_at', '2000-01-01T00:00:00Z'))
$$;
CREATE FUNCTION pg_temp.stop_sample(number INTEGER, stop INTEGER, kind TEXT, sample INTEGER, pass BIGINT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_step_stop_samples', pg_temp.entity(pg_temp.u('e4', number))
    || pg_temp.key('stop', pg_temp.u('e3', stop)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 860))
    || pg_temp.key('for_each_value', pg_temp.u('a1', 860)) || pg_temp.key('asset', pg_temp.u('da', sample))
    || jsonb_build_object('stop_kind_id', kind, 'iteration', pass))
$$;
SELECT lives_ok($$
  SELECT pg_temp.stop(1, 'ended', 'The tubes cracked in the oven.');
  SELECT pg_temp.stop_sample(number, 1, 'ended', 860 + number, 1) FROM generate_series(1, 6) number;
  SELECT pg_temp.stop(2, 'ended', 'The drying oven is unavailable.');
  SELECT pg_temp.stop_sample(number + 10, 2, 'ended', 866 + number, 1) FROM generate_series(1, 6) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T202 T439 an active parent records two ends with six distinct sample passes each');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.stop(9, 'paused', 'The oven is shared.'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_step_stops_stop_kind_id_fkey"%', 'T7 refuses an unlisted stop');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.decision(99, 'guess', 3, 7, 1, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_decision_kind_id_fkey"%', 'T7 refuses an unlisted decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT recorded_at FROM procedure_step_stops WHERE id = pg_temp.u('e3', 2)), now(),
  'the server stamps the receipt of the stop separately from the device instant');
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', 1)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || pg_temp.key('stop_sample', pg_temp.u('e4', 11))
    || jsonb_build_object('reason', 'The tube was already in the backup oven.', 'reversed_by_id', '10000000-0000-7000-8000-000000000001', 'reversed_at', now()))$$,
  '%violates foreign key constraint "procedure_stop_reversals_%', 'T684 refuses the reversal of a stop under another run');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 860))
    || pg_temp.key('stop_sample', pg_temp.u('e4', number + 10))
    || jsonb_build_object('reason', 'The tube was already in the backup oven.',
      'reversed_by_id', '10000000-0000-7000-8000-000000000001', 'reversed_at', now()))
    FROM generate_series(1, 2) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T439 two ended sample rows each retain one attributed reversal with its reason while the parent remains open');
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
  'T121 the completed weighing stores its fillable later reading');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(304, 1, 18, 1, '{"float_value":20}')$$, '23514', 'Closed frame does not accept this variable',
  'T121 refuses a first value of any other variable once the run completed');

SELECT pg_temp.start_run(pg_temp.u('cc', 11), pg_temp.u('cb', 11), 'in_progress', NULL, NULL);
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('variable', pg_temp.u('b1', 51)) || pg_temp.key('source_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('source_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('source_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now()));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T439 a root input binds a matching variable of a completed run in another root without selecting a version');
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
  'T501 an origin miss stores its reason and a hidden guideline stores a separate row for each of two recorders');
SELECT lives_ok($$
  SELECT pg_temp.complete(11);
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 1))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 1))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"presence_id":"required","flagged_at":"2000-01-01T00:00:00Z"}');
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 2))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 3))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"presence_id":"hidden","person_id":"10000000-0000-7000-8000-000000000001"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T439 T628 an ordinary origin flag names no person and a hidden origin flag names its recorder');
SELECT is((SELECT flagged_at FROM procedure_origin_flags WHERE id = pg_temp.u('e8', 1)), now(), 'the server stamps the origin flag');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', 4))
    || pg_temp.key('procedure', pg_temp.u('cc', 11)) || pg_temp.key('requirement', pg_temp.u('b9', 3))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"person_id":"10000000-0000-7000-8000-000000000001","reason":"The recorder reviewed the allocation before weighing."}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T629 a completed run stores the flagged recorder reason without changing its completion');
SET CONSTRAINTS ALL DEFERRED;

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
  'T114 T115 T118 T380 T382 T516 an asset stores an inherited tare, a correction at the same instant and a later measurement');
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

SET CONSTRAINTS ALL DEFERRED;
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

SELECT throws_like($$SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 2)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || pg_temp.key('decision', pg_temp.u('de', 1)) || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301)) || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || pg_temp.key('chosen_template', pg_temp.u('cb', 2))
    || jsonb_build_object('reason', 'The corrected mass requires the other balance.', 'confirmed_by_id', '10000000-0000-7000-8000-000000000002', 'confirmed_at', now()))$$,
  '%violates foreign key constraint "procedure_decision_evaluation_decision_%', 'T684 refuses an evaluation of a decision under another run');
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', 4)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 101))
    || pg_temp.key('evaluation', pg_temp.u('e1', 1)) || pg_temp.key('value', pg_temp.u('a1', 301)) || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"corrected mass"}')$$,
  '%violates foreign key constraint "procedure_decision_evaluation_evaluation_%', 'T684 refuses an input of an evaluation under another run');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 2)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 1)) || pg_temp.key('step', pg_temp.u('b3', 1))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || pg_temp.key('chosen_template', pg_temp.u('cb', 2))
    || jsonb_build_object('reason', 'The corrected mass requires the other balance.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000002', 'confirmed_at', now()));
  SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('decision', pg_temp.u('de', 8)) || pg_temp.key('step', pg_temp.u('b3', 2))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', 301))
    || pg_temp.key('value_resource', pg_temp.u('cc', 101))
    || jsonb_build_object('failed', false, 'reason', 'The corrected reading admits the sample.',
      'confirmed_by_id', '10000000-0000-7000-8000-000000000002', 'confirmed_at', now()));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'confirmed evaluations store branch and failure outcomes beside the original decisions');

SELECT lives_ok($$
  SELECT pg_temp.decision(10, 'branch', 1, 7, 1, 1, 'The optional observation has not been recorded.');
  SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', 10)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10))
    || pg_temp.key('step', pg_temp.u('b3', 1)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('chosen_template', pg_temp.u('cb', 1)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a manual branch choice stores a reason with no proposed alternative');

SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SELECT pg_temp.stop(3, 'ended', 'The tube was dropped.');
  SELECT pg_temp.stop_sample(31, 3, 'ended', 873, 1);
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
    WHERE id = pg_temp.u('cc', 604);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 205), pg_temp.u('cb', 3), 'in_progress', pg_temp.u('cc', 10), pg_temp.u('b3', 2));
  SELECT pg_temp.record(205, 205, 41, 1, '{}');
  SELECT pg_temp.element(205, 1, 1), pg_temp.load_sample(205, 1, 7);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'failed', ended_at = now(), note = 'The sample leaked.' WHERE id = pg_temp.u('cc', 205);
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T647 a sampled run and a load retain their performer, start and end when recorded as failed');

SET CONSTRAINTS ALL DEFERRED;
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
  'T483 an unused tube design acquires and removes a capacity value');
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
    || pg_temp.key('step', pg_temp.u('b3', 4)) || pg_temp.key('for_each_value', pg_temp.u('a1', 36))
    || pg_temp.key('for_each_asset', pg_temp.u('da', 10)) || pg_temp.key('decided_by_installation', pg_temp.u('f2', 1))
    || jsonb_build_object('decision_kind_id', 'skip', 'iteration', 1, 'attempt', 1, 'decided_at', now()));
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 20)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || '{"note":"The automatic store has no such tube."}');
  SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', 4))
    || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('parent_template', pg_temp.u('cb', 10))
    || pg_temp.key('step', pg_temp.u('b3', 2)) || pg_temp.key('stopped_by_installation', pg_temp.u('f2', 1))
    || jsonb_build_object('stop_kind_id', 'ended', 'reason', 'The instrument stopped responding.', 'stopped_at', now()));
  SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', 3)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 860))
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
  SELECT pg_temp.decision(21, 'skip', 3, 10, 1, 1);
  SELECT pg_temp.insert_row('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', 21)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an optional storage step stores a skip without a note for an unstarted sample');

SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 502), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(803, 502, 18, 1, '{"float_value":120}');
  SELECT pg_temp.complete(502);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a weighing stores an out-of-range guideline reading and completion without a value reason');

SET CONSTRAINTS ALL DEFERRED;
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
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 22)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || '{"outcome_id":"done","proposed_outcome_id":"done"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a load open when its step ended later stores completion and a done decision');

SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SELECT pg_temp.stop_sample(32, 2, 'ended', 874, 1);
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
  SELECT pg_temp.start_run(pg_temp.u('cc', 503), pg_temp.u('cb', 11), 'in_progress', NULL, NULL);
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 3))
    || pg_temp.key('procedure', pg_temp.u('cc', 503)) || pg_temp.key('procedure_template', pg_temp.u('cb', 11))
    || pg_temp.key('variable', pg_temp.u('b1', 51)) || pg_temp.key('source_procedure', pg_temp.u('cc', 1))
    || pg_temp.key('source_procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('source_variable', pg_temp.u('b1', 1))
    || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now()));
  SELECT pg_temp.insert_row('procedure_origin_flags', pg_temp.entity(pg_temp.u('e8', 3))
    || pg_temp.key('procedure', pg_temp.u('cc', 503)) || pg_temp.key('requirement', pg_temp.u('b9', 2))
    || pg_temp.key('requirement_template', pg_temp.u('cb', 11))
    || '{"presence_id":"hidden","person_id":"10000000-0000-7000-8000-000000000001"}');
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

-- A run reads the value an earlier run of another protocol recorded.
SAVEPOINT bound_values;
-- Binds `variable` of `run` to `source_variable` of the run `source`, as the caller.
CREATE FUNCTION pg_temp.bind_value(number INTEGER, run INTEGER, variable INTEGER, source INTEGER, source_variable INTEGER, binding_version INTEGER DEFAULT 1) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  source_template UUID := (SELECT procedure_template_id FROM procedures WHERE id = pg_temp.u('cc', source));
  run_template UUID := (SELECT procedure_template_id FROM procedures WHERE id = pg_temp.u('cc', run));
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', 9200 + number)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('procedure_template', run_template)
    || pg_temp.key('variable', pg_temp.u('b1', variable)) || pg_temp.key('source_procedure', pg_temp.u('cc', source)) || pg_temp.key('source_procedure_template', source_template)
    || pg_temp.key('source_variable', pg_temp.u('b1', source_variable))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', binding_version, 'bound_by_id', authz.user_id(), 'bound_at', now()));
  RESET ROLE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.entity(UUID), pg_temp.key(TEXT, UUID), pg_temp.insert_row(REGCLASS, JSONB) TO authenticated;
-- The current reading of a variable of a run, with the run it comes from.
CREATE FUNCTION pg_temp.read_bound(run INTEGER, variable INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s of %s in version %s', stored.float_value, ltrim(right(held.source_procedure_id::TEXT, 4), '0'), held.version), ', ' ORDER BY held.version)
    FROM frame_values held JOIN public.values stored ON (stored.resource_id, stored.id) = (held.value_resource_id, held.value_id)
    WHERE (held.procedure_id, held.variable_id) = (pg_temp.u('cc', run), pg_temp.u('b1', variable))
$$;
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 9201), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(9201, 9201, 1, 1, '{"float_value":20}'), pg_temp.record(9202, 9201, 2, 1, '{"integer_value":4}'),
    pg_temp.record(9203, 9201, 11, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 11)));
  SELECT pg_temp.complete(9201);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9202), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(9204, 9202, 1, 1, '{"float_value":30}');
  SELECT pg_temp.start_run(pg_temp.u('cc', 9203), pg_temp.u('cb', 11), 'in_progress', NULL, NULL);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a weighing completes, another is under way and a follow-up starts');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind_value(21, 9203, 51, 9202, 1)$$, '23514', 'Bound value needs a completed run of another root procedure', 'T363 refuses the value of a run in progress');
SELECT throws_ok($$SELECT pg_temp.bind_value(22, 10, 34, 101, 1)$$, '23514', 'Bound value needs a completed run of another root procedure', 'T363 refuses the value of a run under the same root');
SELECT throws_ok($$SELECT pg_temp.bind_value(23, 9203, 51, 9201, 18)$$, '23514', 'Bound value source holds no value', 'T363 refuses a variable its run left empty');
SELECT throws_ok($$SELECT pg_temp.bind_value(24, 9203, 51, 9201, 2)$$, '23514', 'Bound value kinds differ', 'T364 refuses a count for a mass');
SELECT throws_ok($$SELECT pg_temp.bind_value(25, 9203, 51, 9201, 11)$$, '23514', 'Bound value cannot be an asset', 'T679 refuses the sample of an earlier run');
SAVEPOINT bound_inputs;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 98710 + number), name) FROM (VALUES (1, 'compare a mass'), (2, 'compare twice'), (3, 'gather tubes')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(987111, 98711, 'mass before', 'input', '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"mass","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}'),
    pg_temp.variable(987131, 98713, 'tubes', 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":1,"maximum_count":4,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 98711), pg_temp.u('cb', 98713));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 98712), pg_temp.u('cb', 98712), pg_temp.u('cb', 98711), 'compare', 0);
  RESET ROLE;
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 98712);
  SELECT pg_temp.start_run(pg_temp.u('cc', 98711), pg_temp.u('cb', 98711), 'in_progress', NULL, NULL), pg_temp.start_run(pg_temp.u('cc', 98712), pg_temp.u('cb', 98712), 'in_progress', NULL, NULL), pg_temp.start_run(pg_temp.u('cc', 98713), pg_temp.u('cb', 98713), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 98714), pg_temp.u('cb', 98711), 'in_progress', pg_temp.u('cc', 98712), pg_temp.u('b3', 98712));
  SELECT pg_temp.record(98713, 98713, 987131, 1, '{}'); SELECT pg_temp.element(98713, 1, 1); SELECT pg_temp.complete(98713); SET CONSTRAINTS ALL IMMEDIATE$$, 'one comparison runs alone, another under a caller, and a gathering of tubes completed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind_value(41, 98714, 987111, 9201, 1)$$, '23514', 'Bound variable is not one its run records', 'T365 refuses the input of a child run');
SELECT lives_ok($$SELECT pg_temp.bind_value(42, 98711, 987111, 9201, 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T365 binds the same input in a root run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind_value(43, 9203, 51, 98713, 987131)$$, '23514', 'Bound value cannot be an asset', 'T679 refuses the collection of an earlier run');
ROLLBACK TO bound_inputs;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind_value(26, 9202, 18, 9201, 1)$$, '23514', 'Bound variable is not one its run records', 'T365 refuses an output');
SELECT throws_ok($$SELECT pg_temp.bind_value(27, 9202, 1, 9201, 1)$$, '23514', 'Bound variable is not one its run records', 'T365 refuses a variable holding its own value');
SELECT throws_ok($$SELECT pg_temp.bind_value(28, 9203, 51, 9201, 1, 2)$$, '23514', 'Version follows no previous version', 'T680 refuses a second binding without a first');
SELECT lives_ok($$SELECT pg_temp.bind_value(1, 9203, 51, 9201, 1), pg_temp.bind_value(2, 10, 34, 9201, 1); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T363 T364 T365 T443 T679 bind a root input and a local to the mass of a completed run of another root');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.read_bound(9203, 51), '20 of 9201 in version 1', 'T363 T679 the follow-up reads the mass and the run it comes from');
SELECT lives_ok($$
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 9201)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('decision', pg_temp.u('de', 5)) || pg_temp.key('value', pg_temp.u('a1', 9201))
    || pg_temp.key('value_resource', pg_temp.u('cc', 9201)) || '{"read_name":"optional observation"}');
  SELECT pg_temp.record(9205, 9201, 1, 2, '{"float_value":21}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9205)) || pg_temp.key('procedure', pg_temp.u('cc', 9201)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || '{"version":2,"reason":"The tare was corrected.","flips_decisions":false}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T366 a decision reads the bound mass, which is corrected in its run');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.read_bound(9203, 51), '20 of 9201 in version 1, 21 of 9201 in version 2', 'T366 the correction reaches the follow-up');
SELECT results_eq($$SELECT value_id FROM procedure_decision_flags WHERE decision_id = pg_temp.u('de', 5)$$, $$VALUES (pg_temp.u('a1', 9205))$$, 'T366 flags the decision that read the bound mass');
-- A colleague who reads the follow-up alone.
SAVEPOINT bound_reader;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9203), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT results_eq($$SELECT float_value FROM public.values WHERE resource_id = pg_temp.u('cc', 9201) ORDER BY float_value$$, 'VALUES (20::DOUBLE PRECISION), (21)',
  'T490 T682 a reader of the follow-up reads the bound mass in each version and no other value of its run');
SELECT is((SELECT count(*) FROM frame_values WHERE procedure_id = pg_temp.u('cc', 9203)), 2::BIGINT, 'T490 T682 the reader finds both versions in the frame of the follow-up');
SELECT is((SELECT count(*) FROM procedures WHERE id = pg_temp.u('cc', 9201)), 0::BIGINT, 'T490 T682 the reader does not read the earlier run');
RESET ROLE;
UPDATE user_grants SET role = 'writer' WHERE resource_id = pg_temp.u('cc', 9203);
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', executed.procedure_template_id, 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader' FROM procedures executed WHERE executed.id IN (pg_temp.u('cc', 9201), pg_temp.u('cc', 9203)) GROUP BY executed.procedure_template_id;
SELECT throws_ok($$SELECT pg_temp.bind_value(5, 9203, 51, 9201, 1, 2)$$, '23514', 'Bound value needs a completed run of another root procedure', 'T491 refuses binding a value of a run the binder does not read');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9201), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT lives_ok($$SELECT pg_temp.bind_value(5, 9203, 51, 9201, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T491 lets a reader of the earlier run bind its mass');
SET CONSTRAINTS ALL DEFERRED;
DELETE FROM user_grants WHERE resource_id = pg_temp.u('cc', 9201);
DELETE FROM procedure_bound_values WHERE procedure_id = pg_temp.u('cc', 9203) AND version = 1;
SET LOCAL ROLE authenticated;
SELECT is((SELECT count(*) FROM procedures WHERE id = pg_temp.u('cc', 9201)), 0::BIGINT, 'T492 the binder loses the earlier run');
SELECT results_eq($$SELECT float_value FROM public.values WHERE resource_id = pg_temp.u('cc', 9201) ORDER BY float_value$$, 'VALUES (20::DOUBLE PRECISION), (21)', 'T492 and still reads the mass bound from it');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO bound_reader;
-- A colleague who reads the batch run alone.
SAVEPOINT element_reader;
CREATE TEMP TABLE listed_elements AS SELECT id, collection_namespace_id, collection_id FROM asset_collection_elements;
GRANT SELECT ON listed_elements TO authenticated;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 10), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT is((SELECT count(*) FROM asset_collection_elements WHERE collection_id = pg_temp.u('a1', 31)), 10::BIGINT, 'T683 a reader of a run reads the samples of its batch');
SELECT set_eq('SELECT id FROM asset_collection_elements',
  'SELECT listed.id FROM listed_elements listed JOIN public.values collection ON (collection.namespace_id, collection.id) = (listed.collection_namespace_id, listed.collection_id)',
  'T683 a reader reads the elements of every collection it reads and of no other');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO element_reader;
SET CONSTRAINTS ALL DEFERRED;
-- A colleague granted the run above two protocol runs reads what was decided, stopped and explained in them.
SAVEPOINT nested_reader;
CREATE FUNCTION pg_temp.run_records() RETURNS TABLE (kind TEXT, id UUID, run_id UUID) LANGUAGE sql AS $$
  SELECT 'procedure_branch_decisions', recorded.id, recorded.parent_procedure_id FROM procedure_branch_decisions recorded
  UNION ALL SELECT 'procedure_loop_decisions', recorded.id, recorded.parent_procedure_id FROM procedure_loop_decisions recorded
  UNION ALL SELECT 'procedure_failure_decisions', recorded.id, recorded.parent_procedure_id FROM procedure_failure_decisions recorded
  UNION ALL SELECT 'procedure_skip_decisions', recorded.id, recorded.parent_procedure_id FROM procedure_skip_decisions recorded
  UNION ALL SELECT 'procedure_decision_inputs', recorded.id, recorded.parent_procedure_id FROM procedure_decision_inputs recorded
  UNION ALL SELECT 'procedure_decision_evaluations', recorded.id, recorded.parent_procedure_id FROM procedure_decision_evaluations recorded
  UNION ALL SELECT 'procedure_decision_evaluation_inputs', recorded.id, recorded.parent_procedure_id FROM procedure_decision_evaluation_inputs recorded
  UNION ALL SELECT 'procedure_step_stop_samples', recorded.id, recorded.parent_procedure_id FROM procedure_step_stop_samples recorded
  UNION ALL SELECT 'procedure_stop_reversals', recorded.id, recorded.parent_procedure_id FROM procedure_stop_reversals recorded
  UNION ALL SELECT 'value_deviations', recorded.id, recorded.resource_id FROM value_deviations recorded
$$;
GRANT EXECUTE ON FUNCTION pg_temp.run_records() TO authenticated;
SET LOCAL session_replication_role = replica;
UPDATE procedures SET parent_procedure_namespace_id = '30000000-0000-7000-8000-000000000001', parent_procedure_id = pg_temp.u('cc', 11), parent_template_namespace_id = '30000000-0000-7000-8000-000000000001',
  parent_template_id = pg_temp.u('cb', 11), step_namespace_id = '30000000-0000-7000-8000-000000000001', step_id = pg_temp.u('b3', 1), root_procedure_id = pg_temp.u('cc', 11) WHERE id IN (pg_temp.u('cc', 10), pg_temp.u('cc', 860));
SET LOCAL session_replication_role = origin;
CREATE TEMP TABLE nested_records AS SELECT recorded.kind, recorded.id FROM pg_temp.run_records() recorded JOIN procedures run ON run.id = recorded.run_id
  WHERE run.id IN (pg_temp.u('cc', 10), pg_temp.u('cc', 860)) OR run.parent_procedure_id = pg_temp.u('cc', 10);
GRANT SELECT ON nested_records TO authenticated;
SELECT is((SELECT count(DISTINCT kind) FROM nested_records), 10::BIGINT, 'T495 the runs below hold a row of each table under a run');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 11), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT set_eq('SELECT kind, id FROM pg_temp.run_records()', 'SELECT kind, id FROM nested_records', 'T495 T684 a reader of a run reads the decisions, stops and deviations of the runs below it and of no other');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO nested_reader;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9202); SELECT pg_temp.bind_value(3, 9203, 51, 9202, 1, 2), pg_temp.bind_value(4, 10, 34, 9202, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T680 bind again, to the run that was meant');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.read_bound(9203, 51), '30 of 9202 in version 1', 'T680 the follow-up reads the last binding alone');
SELECT results_eq($$SELECT value_id FROM procedure_decision_flags WHERE decision_id = pg_temp.u('de', 5)$$, $$VALUES (pg_temp.u('a1', 9204))$$,
  'T680 flags the decision that read the first binding, by the value of the last one');
SELECT lives_ok($$SELECT pg_temp.record(9206, 9203, 51, 1, '{"float_value":25}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T681 the follow-up records its own mass');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.read_bound(9203, 51), '25 of 9203 in version 1', 'T681 the own mass is the one read');
SELECT throws_ok($$SELECT pg_temp.bind_value(29, 9203, 51, 9201, 1, 3)$$, '23514', 'Bound variable is not one its run records', 'T681 refuses a binding after the own mass');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9204), pg_temp.u('cb', 11), 'in_progress', NULL, NULL), pg_temp.complete(9204)$$, 'a follow-up completes without its mass');
SELECT throws_ok($$SELECT pg_temp.bind_value(30, 9204, 51, 9201, 1)$$, '23514', 'Closed frame does not accept this variable', 'T365 refuses a binding once the run completed');
ROLLBACK TO bound_values;

SELECT lives_ok($$
  SELECT pg_temp.record(807, 10, 34, 1, '{"float_value":9}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the optional observation gains its first value after a decision recorded an unwritten read');

SELECT lives_ok($$
  DELETE FROM resources WHERE id = 'd1000000-0000-7000-8000-000000000002';
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T656 deleting the scan resource removes its attached digital asset');
SELECT is((SELECT count(*) FROM connetto_file_attachments WHERE resource_id = 'd1000000-0000-7000-8000-000000000002'), 0::BIGINT,
  'T656 the deleted scan leaves no attachment');
SELECT is((SELECT count(*) FROM assets WHERE id = 'd1000000-0000-7000-8000-000000000002') + (SELECT count(*) FROM digital_assets WHERE id = 'd1000000-0000-7000-8000-000000000002'), 0::BIGINT, 'T656 the deleted scan leaves no asset and no digital asset');
SET CONSTRAINTS ALL DEFERRED;
-- A mass recorded by a weighing is handed up through four calls, named t1 at the weighing and t5 at the protocol.
CREATE FUNCTION pg_temp.hand_up(level INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.new_template(pg_temp.u('cb', 40 + level), 'hand up ' || level);
  RESET ROLE;
  PERFORM pg_temp.variable(140 + level, 40 + level, 'mass', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}');
  IF level = 1 THEN
    PERFORM pg_temp.insert_row('procedure_template_parameters', pg_temp.entity(pg_temp.u('7b', 41)) || pg_temp.key('procedure_template', pg_temp.u('cb', 41))
      || '{"name":"note","value_kind_id":"number","quantity_kind_id":"ratio","required":false}');
  ELSE
    SET LOCAL ROLE authenticated;
    PERFORM pg_temp.new_step(pg_temp.u('b3', 40 + level), pg_temp.u('cb', 40 + level), pg_temp.u('cb', 39 + level), 'call', 0);
    RESET ROLE;
    PERFORM pg_temp.insert_row('procedure_template_call_bindings', pg_temp.entity(pg_temp.u('b4', 40 + level))
      || pg_temp.key('parent_template', pg_temp.u('cb', 40 + level)) || pg_temp.key('step', pg_temp.u('b3', 40 + level))
      || pg_temp.key('child_template', pg_temp.u('cb', 39 + level)) || pg_temp.key('child_variable', pg_temp.u('b1', 139 + level))
      || pg_temp.key('child_template_organization', '20000000-0000-7000-8000-000000000001') || pg_temp.key('parent_variable', pg_temp.u('b1', 140 + level))
      || '{"child_direction_id":"output","child_value_kind_id":"number","parent_value_kind_id":"number","child_has_asset_model":false,"child_has_role":false}');
  END IF;
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 40 + level);
END
$$;
SELECT pg_temp.hand_up(level) FROM generate_series(1, 5) level;
SELECT pg_temp.start_run(pg_temp.u('cc', 45), pg_temp.u('cb', 45), 'in_progress', NULL, NULL);
SELECT pg_temp.start_run(pg_temp.u('cc', 40 + level), pg_temp.u('cb', 40 + level), 'in_progress', pg_temp.u('cc', 41 + level), pg_temp.u('b3', 41 + level))
  FROM generate_series(4, 1, -1) level;
SET CONSTRAINTS ALL IMMEDIATE;
SELECT throws_ok($$SELECT pg_temp.complete(41)$$, '23514', 'Required output is missing', 'T122 refuses completing a weighing without its mass');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.record(141, 41, 141, 1, '{"float_value":12}');
SELECT results_eq($$SELECT procedure_id, value_id, source_procedure_id, status_id FROM frame_values WHERE variable_id IN (SELECT pg_temp.u('b1', 140 + level) FROM generate_series(1, 5) level) ORDER BY procedure_id$$,
  $$SELECT pg_temp.u('cc', 40 + level), pg_temp.u('a1', 141), pg_temp.u('cc', 41), 'in_progress' FROM generate_series(1, 5) level$$,
  'T658 reads the mass in every frame up to four calls above the run that recorded it');
SELECT lives_ok($$SELECT pg_temp.complete(40 + level) FROM generate_series(1, 5) level; SET CONSTRAINTS ALL IMMEDIATE$$,
  'T82 T122 completes each run whose output is recorded by itself or below');
SET CONSTRAINTS ALL DEFERRED;
-- Eight samples dry as one oven load and are weighed one by one inside it, under `dry mass` of the load and of the batch.
CREATE FUNCTION pg_temp.bind(binding INTEGER, step INTEGER, child_variable INTEGER, parent_variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_template_call_bindings', pg_temp.entity(pg_temp.u('b4', binding))
    || pg_temp.key('parent_template', parent.owner_id) || pg_temp.key('step', pg_temp.u('b3', step))
    || pg_temp.key('child_template', child.owner_id) || pg_temp.key('child_variable', child.id)
    || pg_temp.key('child_template_organization', child.organization_id) || pg_temp.key('parent_variable', parent.id)
    || jsonb_build_object('child_empty_output_name', CASE WHEN named.direction_id = 'output' AND child.nullable THEN named.name END, 'child_direction_id', named.direction_id, 'child_value_kind_id', child.value_kind_id, 'parent_value_kind_id', parent.value_kind_id,
      'child_has_asset_model', child.has_asset_model, 'child_has_role', child.has_role, 'child_role_id', child.role_id)
    || pg_temp.key('child_asset_model', child.asset_model_id)
    || pg_temp.key('batch_asset_model', batch.model) || CASE WHEN batch.model IS NOT NULL THEN jsonb_build_object(
      'batch_asset_model_organization_namespace_id', parent.asset_model_organization_namespace_id,
      'batch_asset_model_organization_id', parent.asset_model_organization_id) ELSE '{}' END)
    FROM value_declarations child JOIN procedure_template_variables named ON named.id = child.id
    CROSS JOIN value_declarations parent
    CROSS JOIN LATERAL (SELECT CASE WHEN child.value_kind_id = 'asset' AND parent.value_kind_id = 'asset_collection' THEN parent.asset_model_id END) batch (model)
    WHERE child.id = pg_temp.u('b1', child_variable) AND parent.id = pg_temp.u('b1', parent_variable)
$$;
CREATE FUNCTION pg_temp.collection(number INTEGER, template INTEGER, variable_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(number, template, variable_name, 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input",
    "minimum_count":1,"maximum_count":14,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)))
$$;
CREATE FUNCTION pg_temp.iterate(template INTEGER, step INTEGER, collection INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', collection)
    WHERE id = pg_temp.u('b3', step);
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', step)) || pg_temp.key('procedure_template', pg_temp.u('cb', template))
    || '{"case_id":"failure","action_id":"nothing"}')
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (51, 'weigh one piece'), (52, 'dry one load'), (53, 'dry a batch')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(151, 51, 'sample', 'input',
    '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":true}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.collection(153, 52, 'load'), pg_temp.collection(155, 53, 'batch');
  SELECT pg_temp.variable(number, template, name, 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}')
    FROM (VALUES (152, 51, 'mass'), (154, 52, 'dry mass'), (156, 53, 'dry mass')) outputs(number, template, name);
  SELECT pg_temp.variable(number, template, 'speed', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"{rpm}","minimum_float":0,"maximum_float":10000,"nullable":true}')
    FROM (VALUES (157, 52), (158, 53)) outputs(number, template);
  SELECT pg_temp.insert_row('procedure_template_parameters', pg_temp.entity(pg_temp.u('7b', 51)) || pg_temp.key('procedure_template', pg_temp.u('cb', 51))
    || '{"name":"note","value_kind_id":"number","quantity_kind_id":"ratio","required":false}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 51);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 52), pg_temp.u('cb', 52), pg_temp.u('cb', 51), 'weigh each', 0);
  RESET ROLE;
  SELECT pg_temp.iterate(52, 52, 153);
  SELECT pg_temp.bind(51, 52, 151, 153), pg_temp.bind(52, 52, 152, 154);
  UPDATE procedure_template_steps SET waits_for_batch = FALSE WHERE id = pg_temp.u('b3', 52);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 52);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 53), pg_temp.u('cb', 53), pg_temp.u('cb', 52), 'dry loads', 0);
  RESET ROLE;
  SELECT pg_temp.iterate(53, 53, 155);
  UPDATE procedure_template_steps SET repeated = TRUE WHERE id = pg_temp.u('b3', 53);
  SELECT pg_temp.bind(53, 53, 153, 155), pg_temp.bind(54, 53, 154, 156), pg_temp.bind(55, 53, 157, 158);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 53);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a batch dries in loads whose samples are weighed one by one');
SET CONSTRAINTS ALL DEFERRED;
-- Holds the samples 1 to `last_sample` in the load `value` of `run`, the eighth at its second pass.
CREATE FUNCTION pg_temp.hold_load(value INTEGER, run INTEGER, last_sample INTEGER, load_version INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(value, run, 153, load_version, '{}');
  SELECT pg_temp.element(value, number, number) FROM generate_series(1, last_sample) number;
  SELECT pg_temp.insert_row('procedure_load_samples', pg_temp.entity(gen_random_uuid())
    || pg_temp.key('load', pg_temp.u('a1', value)) || pg_temp.key('load_resource', pg_temp.u('cc', run))
    || pg_temp.key('batch', pg_temp.u('a1', 153)) || pg_temp.key('batch_resource', pg_temp.u('cc', 153))
    || pg_temp.key('asset', pg_temp.u('da', number)) || jsonb_build_object('iteration', CASE number WHEN 8 THEN 2 ELSE 1 END)) FROM generate_series(1, last_sample) number;
$$;
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 153), pg_temp.u('cb', 53), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(153, 153, 155, 1, '{}');
  SELECT pg_temp.element(153, number, number) FROM generate_series(1, 9) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', 150), pg_temp.u('cb', 52), 'in_progress', pg_temp.u('cc', 153), pg_temp.u('b3', 53));
  SELECT pg_temp.record(150, 150, 153, 1, '{}');
  SELECT pg_temp.element(150, 8, 1);
  SELECT pg_temp.insert_row('procedure_load_samples', pg_temp.entity(gen_random_uuid()) || pg_temp.key('load', pg_temp.u('a1', 150)) || pg_temp.key('load_resource', pg_temp.u('cc', 150))
    || pg_temp.key('batch', pg_temp.u('a1', 153)) || pg_temp.key('batch_resource', pg_temp.u('cc', 153)) || pg_temp.key('asset', pg_temp.u('da', 8)) || '{"iteration":1}');
  SELECT pg_temp.start_run(pg_temp.u('cc', 159), pg_temp.u('cb', 51), 'in_progress', pg_temp.u('cc', 150), pg_temp.u('b3', 52));
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 150),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', 8) WHERE id = pg_temp.u('cc', 159);
  SELECT pg_temp.complete(159), pg_temp.complete(150);
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', 150)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 153)) || pg_temp.key('parent_template', pg_temp.u('cb', 53))
    || pg_temp.key('step', pg_temp.u('b3', 53)) || pg_temp.key('for_each_value', pg_temp.u('a1', 153)) || pg_temp.key('for_each_asset', pg_temp.u('da', 8))
    || jsonb_build_object('decision_kind_id', 'loop', 'iteration', 1, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()));
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', 150)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 153)) || '{"outcome_id":"again"}');
  SELECT pg_temp.start_run(pg_temp.u('cc', 151), pg_temp.u('cb', 52), 'in_progress', pg_temp.u('cc', 153), pg_temp.u('b3', 53));
  SELECT pg_temp.hold_load(151, 151, 8, 1);
  SELECT pg_temp.record(156, 151, 157, 1, '{"float_value":900}');
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'aborted', ended_at = now(), note = 'The oven lost power.' WHERE id = pg_temp.u('cc', 151);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 152), pg_temp.u('cb', 52), 'in_progress', pg_temp.u('cc', 153), pg_temp.u('b3', 53));
  SELECT pg_temp.hold_load(152, 152, 8, 1);
  SELECT pg_temp.record(157, 152, 157, 1, '{"float_value":1200}');
  SELECT pg_temp.start_run(pg_temp.u('cc', 160 + number), pg_temp.u('cb', 51), 'in_progress', pg_temp.u('cc', 152), pg_temp.u('b3', 52)) FROM generate_series(1, 8) number;
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 152),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', sample.number)
    FROM generate_series(1, 8) sample(number) WHERE id = pg_temp.u('cc', 160 + sample.number);
  SELECT pg_temp.record(160 + number, 160 + number, 152, 1, jsonb_build_object('float_value', number + 10)) FROM generate_series(1, 8) number;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a load is aborted, and its eight samples dry in a second load that weighs each');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(9153, 153, 155, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9153)) || pg_temp.key('procedure', pg_temp.u('cc', 153)) || pg_temp.key('variable', pg_temp.u('b1', 155))
    || '{"version":2,"reason":"The first tube went elsewhere.","flips_decisions":false}'); SELECT pg_temp.element(9153, number, number) FROM generate_series(2, 9) number; SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T447 refuses a batch that drops a tube with a load alone');
SET CONSTRAINTS ALL DEFERRED;
CREATE FUNCTION pg_temp.read_in_batch(variable INTEGER) RETURNS TABLE (sample UUID, pass BIGINT, reading DOUBLE PRECISION, reading_version INTEGER, run_status TEXT, run_aborted BOOLEAN)
LANGUAGE sql AS $$
  SELECT frame.sample_asset_id, frame.iteration, stored.float_value, frame.version, frame.status_id::TEXT, frame.aborted
    FROM frame_values frame JOIN public.values stored ON stored.id = frame.value_id
    WHERE frame.procedure_id = pg_temp.u('cc', 153) AND frame.variable_id = pg_temp.u('b1', variable)
$$;
SELECT results_eq('SELECT sample, pass, reading FROM pg_temp.read_in_batch(156) ORDER BY reading',
  $$SELECT pg_temp.u('da', number), CASE number WHEN 8 THEN 2 ELSE 1 END::BIGINT, (number + 10)::DOUBLE PRECISION FROM generate_series(1, 8) number$$,
  'T149 T160 T441 reads one dry mass per sample of the load, each naming its asset and its pass');
SELECT results_eq('SELECT sample, pass, reading FROM pg_temp.read_in_batch(158) WHERE NOT run_aborted ORDER BY sample',
  $$SELECT pg_temp.u('da', number), CASE number WHEN 8 THEN 2 ELSE 1 END::BIGINT, 1200::DOUBLE PRECISION FROM generate_series(1, 8) number$$,
  'T160 T161 T441 reads the one speed of the load for each of its samples');
SELECT lives_ok($$
  SELECT pg_temp.hold_load(154, 152, 9, 2);
  SELECT pg_temp.record(158, 152, 157, 2, '{"float_value":1250}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 150 + number)) || pg_temp.key('procedure', pg_temp.u('cc', 152))
    || pg_temp.key('variable', pg_temp.u('b1', variable)) || '{"version":2,"reason":"The load was read again.","flips_decisions":false}')
    FROM (VALUES (1, 153), (2, 157)) corrections(number, variable);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a correction adds a ninth sample to the load and changes its speed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT count(*) FROM pg_temp.read_in_batch(156)), 8::BIGINT, 'T441 still reads each dry mass once after the load was corrected');
SELECT results_eq($$SELECT count(*), count(DISTINCT sample) FROM pg_temp.read_in_batch(158) WHERE reading_version = 2$$, 'VALUES (9::BIGINT, 9::BIGINT)',
  'T441 reads the speed for the samples of the corrected load, each once');
SELECT results_eq($$SELECT run_status, run_aborted, reading_version, reading FROM pg_temp.read_in_batch(158) WHERE sample = pg_temp.u('da', 1) ORDER BY reading$$,
  $$VALUES ('aborted', TRUE, 1, 900::DOUBLE PRECISION), ('in_progress', FALSE, 1, 1200), ('in_progress', FALSE, 2, 1250)$$,
  'T161 T442 keeps the value of the aborted attempt with the status of its run beside both versions of the attempt that stands');
SELECT lives_ok($$SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', 1500 + sample)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 153)) || pg_temp.key('parent_template', pg_temp.u('cb', 53))
      || pg_temp.key('step', pg_temp.u('b3', 53)) || pg_temp.key('for_each_value', pg_temp.u('a1', 153)) || pg_temp.key('for_each_asset', pg_temp.u('da', sample))
      || jsonb_build_object('decision_kind_id', 'failure', 'iteration', pass, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now())),
    pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', 1500 + sample)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 153)) || '{"failed":false}')
  FROM (VALUES (1, 1), (8, 2)) decided(sample, pass); SET CONSTRAINTS ALL IMMEDIATE$$, 'two samples of the load are judged');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT held.id, string_agg(format('%s %s', variable.name, stored.float_value), ', ' ORDER BY variable.name, stored.float_value) FROM procedure_decision_frames held
    JOIN procedure_template_variables variable ON variable.id = held.variable_id JOIN public.values stored ON (stored.resource_id, stored.id) = (held.value_resource_id, held.value_id)
    WHERE held.id IN (pg_temp.u('de', 1501), pg_temp.u('de', 1508)) AND stored.float_value IS NOT NULL GROUP BY held.id ORDER BY held.id$$,
  $$VALUES (pg_temp.u('de', 1501), 'dry mass 11, speed 1200, speed 1250'), (pg_temp.u('de', 1508), 'dry mass 18, speed 1200, speed 1250')$$,
  'T441 T442 a rule reads the row of its sample in the load that stands, and nothing of the aborted load');

-- Each row naming a value names the owner of that value.
SELECT throws_like(format($$UPDATE %1$I SET %2$I = pg_temp.u('cc', 904) WHERE id = (SELECT id FROM %1$I WHERE %2$I IS NOT NULL AND %3$s ORDER BY id LIMIT 1); SET CONSTRAINTS ALL IMMEDIATE$$,
    referring_table, owner_column, chosen), '%constraint "' || refusing_constraint || '"%', 'T154 T437 refuses a row of ' || referring_table || ' naming another owner than its value')
  FROM (VALUES ('asset_collection_elements', 'collection_resource_id', 'asset_collection_elements_collection_resource_namespace_id_fkey', 'collection_id = pg_temp.u(''a1'', 31)'),
    ('asset_value_inheritances', 'resource_id', 'asset_value_inheritances_value_fkey', 'TRUE'),
    ('procedure_load_samples', 'load_resource_id', 'procedure_load_samples_load_fkey', 'TRUE'),
    ('procedure_value_corrections', 'procedure_id', 'procedure_value_corrections_value_fkey', 'TRUE'),
    ('value_deviations', 'resource_id', 'value_deviations_value_fkey', 'TRUE'),
    ('procedure_decision_inputs', 'value_resource_id', 'procedure_decision_inputs_value_fkey', 'TRUE'),
    ('procedure_decision_evaluations', 'value_resource_id', 'procedure_decision_evaluations_value_fkey', 'TRUE'),
    ('procedure_decision_evaluation_inputs', 'value_resource_id', 'procedure_decision_evaluation_inputs_value_fkey', 'TRUE')) referring(referring_table, owner_column, refusing_constraint, chosen);
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok(format('SET LOCAL ROLE authenticated; ' || statement, kept_table), '42501', 'permission denied for table ' || kept_table,
    'T439 refuses a client ' || split_part(statement, ' ', 1) || ' on ' || kept_table)
  FROM unnest(ARRAY['procedure_value_corrections', 'value_deviations', 'procedure_step_stops', 'procedure_step_stop_samples', 'procedure_stop_reversals',
    'procedure_bound_values', 'procedure_decision_evaluations', 'procedure_origin_flags']) kept_table, unnest(ARRAY['UPDATE %I SET id = id', 'DELETE FROM %I']) statement;
SELECT throws_ok(format($$SELECT pg_temp.value(gen_random_uuid(), %L, %L, %L, '{"float_value":101}')$$, declaration, owner, owner_table), '23514',
    'Property or argument is outside its declared range', test || ' refuses a value above its declared range in ' || owner_table)
  FROM (VALUES ('T46', pg_temp.u('b1', 16), pg_temp.u('cb', 10), 'procedure_template_argument_values'),
    ('T613', pg_temp.u('b7', 1), pg_temp.u('cb', 10), 'procedure_template_constraint_argument_values'),
    ('T613', pg_temp.u('b7', 1), pg_temp.u('cb', 11), 'procedure_template_origin_condition_values'),
    ('T382', pg_temp.u('b6', 1), pg_temp.u('d2', 4), 'model_property_values'),
    ('T382', pg_temp.u('b6', 2), pg_temp.u('da', 2), 'asset_property_values')) outside(test, declaration, owner, owner_table);

-- A model or an asset holds the properties its line of models declares, until the model is in use.
SAVEPOINT model_properties;
SET ROLE authenticated;
SELECT pg_temp.new_asset(pg_temp.u('da', 96), 'oven 1', pg_temp.u('d2', 3));
RESET ROLE;
SELECT lives_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.new_model(pg_temp.u('d2', 25), 'balance of the laboratory', pg_temp.u('d2', 20)); RESET ROLE; SELECT pg_temp.start_run(pg_temp.u('cc', 906), pg_temp.u('cb', 21), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(906, 906, 91, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 25))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T376 a model of another organization accepts a descendant of this one');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.value(gen_random_uuid(), pg_temp.u('b1', 11), pg_temp.u('cc', 1), 'procedure_values', pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)))$$,
  '23514', 'Asset model does not satisfy its declaration', 'T376 and T124 refuse an oven where a tube is declared');
SELECT throws_ok($$SELECT pg_temp.value(gen_random_uuid(), pg_temp.u('b1', 12), pg_temp.u('cc', 1), 'procedure_values', pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)))$$,
  '23514', 'Model does not descend from declared ancestor', 'T126 refuses an oven as the chosen model of a tube');
SELECT throws_ok($$SELECT pg_temp.value(pg_temp.u('a1', 901), pg_temp.u('b6', 1), pg_temp.u('d2', 3), 'model_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 901)) || pg_temp.key('asset_model', pg_temp.u('d2', 3))
    || pg_temp.key('declaration', pg_temp.u('b6', 1)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1)))$$,
  '23514', 'Model property is not declared for this model', 'T379 refuses the capacity of a tube on an oven');
SELECT throws_ok(format($$SELECT pg_temp.value(pg_temp.u('a1', 902), %1$L, %2$L, 'asset_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('asset_property_values', pg_temp.entity(pg_temp.u('a1', 902)) || pg_temp.key('asset', %2$L) || pg_temp.key('declaration', %1$L)
    || pg_temp.key('declaration_model', pg_temp.u('d2', 1)) || jsonb_build_object('holds_from', now(), 'version', 1))$$, declaration, asset),
  '23514', 'Asset property is not declared for this model', 'T380 refuses ' || refused)
  FROM (VALUES (pg_temp.u('b6', 1), pg_temp.u('da', 1), 'a property of models alone on a tube'),
    (pg_temp.u('b6', 2), pg_temp.u('da', 96), 'the tare of a tube on an oven')) undeclared(declaration, asset, refused);
SELECT results_eq($$SELECT id, properties_frozen FROM asset_models WHERE id IN (pg_temp.u('d2', 1), pg_temp.u('d2', 2), pg_temp.u('d2', 3), pg_temp.u('d2', 4)) ORDER BY id$$,
  $$VALUES (pg_temp.u('d2', 1), TRUE), (pg_temp.u('d2', 2), TRUE), (pg_temp.u('d2', 3), TRUE), (pg_temp.u('d2', 4), FALSE)$$,
  'T381 marks the models published templates name and runs bind, and no model below them');
SELECT throws_ok($$SET LOCAL ROLE authenticated; INSERT INTO asset_models (namespace_id, id, properties_frozen) VALUES (gen_random_uuid(), gen_random_uuid(), TRUE)$$,
  '42501', 'permission denied for table asset_models', 'T381 refuses a model a client marks as frozen itself');
SELECT throws_ok(format($$SET LOCAL ROLE authenticated; DELETE FROM public.values WHERE id = %L$$, value), '23514', 'Model property is in use',
  'T381 refuses deleting a property of ' || model) FROM (VALUES (pg_temp.u('a1', 401), 'a model a template names'), (pg_temp.u('a1', 402), 'a model a run binds')) frozen(value, model);
SELECT throws_ok($$SELECT pg_temp.value(pg_temp.u('a1', 903), pg_temp.u('b6', 2), pg_temp.u('d2', 1), 'model_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 903)) || pg_temp.key('asset_model', pg_temp.u('d2', 1))
    || pg_temp.key('declaration', pg_temp.u('b6', 2)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1)))$$,
  '23514', 'Model property is in use', 'T381 refuses a further property on a model in use');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_model(pg_temp.u('d2', number), 'tube line ' || number, pg_temp.u('d2', parent)) FROM (VALUES (11, 1), (12, 11), (13, 1), (14, 13)) line(number, parent) ORDER BY number;
  SELECT pg_temp.new_asset(pg_temp.u('da', 94), 'tube of a used line', pg_temp.u('d2', 14));
  SELECT pg_temp.new_template(pg_temp.u('cb', 91), 'draft naming a tube');
  RESET ROLE;
  SELECT pg_temp.variable(191, 91, 'tube', 'input', jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', 'input', 'requires_asset', false)
    || pg_temp.key('asset_model', pg_temp.u('d2', 12)));
  SELECT pg_temp.value(pg_temp.u('a1', 910 + number), pg_temp.u('b6', 1), pg_temp.u('d2', number), 'model_property_values', '{"float_value":20}') FROM generate_series(11, 14) number;
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 910 + number)) || pg_temp.key('asset_model', pg_temp.u('d2', number))
    || pg_temp.key('declaration', pg_temp.u('b6', 1)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1))) FROM generate_series(11, 14) number;
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED$$, 'T379 and T381 store an inherited property on a model that only a draft names');
SELECT throws_ok($$SELECT pg_temp.value(pg_temp.u('a1', 904), pg_temp.u('b6', 1), pg_temp.u('d2', 11), 'model_property_values', '{"float_value":30}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 904)) || pg_temp.key('asset_model', pg_temp.u('d2', 11))
    || pg_temp.key('declaration', pg_temp.u('b6', 1)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1)))$$,
  '23505', 'duplicate key value violates unique constraint "model_property_values_model_declaration_key"', 'T482 refuses a second capacity on one model');
SELECT is((SELECT count(*) FROM asset_models WHERE properties_frozen AND id IN (pg_temp.u('d2', 11), pg_temp.u('d2', 12))), 0::BIGINT, 'T381 leaves the models of a draft unmarked');
UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 91);
SELECT is((SELECT count(*) FROM asset_models WHERE properties_frozen AND id IN (pg_temp.u('d2', 11), pg_temp.u('d2', 12))), 2::BIGINT,
  'T381 marks a model and the one above it at the publication naming it');
SELECT pg_temp.record(905, 1, 13, 2, '{}');
SELECT pg_temp.element(905, 94, 1);
SELECT is((SELECT count(*) FROM asset_models WHERE properties_frozen AND id IN (pg_temp.u('d2', 13), pg_temp.u('d2', 14))), 2::BIGINT,
  'T381 marks a model and the one above it when a run holds an asset of it in a collection');
SELECT throws_ok(format('SET LOCAL ROLE authenticated; DELETE FROM public.values WHERE id = %L', pg_temp.u('a1', number)), '23514', 'Model property is in use',
  'T381 freezes the property of tube line ' || number - 910) FROM generate_series(921, 924) number;
ROLLBACK TO model_properties;

-- A run reads the properties of the model or the asset it holds, and writes one of the asset.
SAVEPOINT property_variables;
CREATE FUNCTION pg_temp.property_variable(variable INTEGER, asset_variable INTEGER, property INTEGER, writing BOOLEAN) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_template_property_variables', pg_temp.key('variable', declared.id) || pg_temp.key('resource', declared.owner_id)
    || pg_temp.key('organization', declared.organization_id) || pg_temp.key('asset_variable', held.id) || pg_temp.key('property_model', property.owner_id)
    || pg_temp.key('property', property.id) || jsonb_build_object('value_kind_id', declared.value_kind_id, 'unit_text', declared.unit_text,
      'asset_variable_kind_id', held.value_kind_id, 'writes', writing))
    FROM value_declarations declared, value_declarations held, value_declarations property
    WHERE declared.id = pg_temp.u('b1', variable) AND held.id = pg_temp.u('b1', asset_variable) AND property.id = pg_temp.u('b6', property_variable.property)
$$;
CREATE FUNCTION pg_temp.measure(number INTEGER, asset INTEGER, reading DOUBLE PRECISION, held_from TIMESTAMPTZ, value_version INTEGER, run INTEGER DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b6', 2), pg_temp.u('da', asset), 'asset_property_values', jsonb_build_object('float_value', reading));
  SELECT pg_temp.insert_row('asset_property_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('asset', pg_temp.u('da', asset))
    || pg_temp.key('declaration', pg_temp.u('b6', 2)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1)) || jsonb_build_object('holds_from', held_from, 'version', value_version)
    || CASE WHEN run IS NOT NULL THEN pg_temp.key('writing_procedure', pg_temp.u('cc', run)) || pg_temp.key('writing_procedure_template', pg_temp.u('cb', 92))
      || pg_temp.key('writing_variable', pg_temp.u('b1', 206)) ELSE '{}' END)
$$;
CREATE FUNCTION pg_temp.readings(run INTEGER) RETURNS TABLE (variable TEXT, reading DOUBLE PRECISION, source UUID) LANGUAGE sql AS $$
  SELECT named.name, stored.float_value, frame.source_procedure_id FROM frame_values frame
    JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
      = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id)
    JOIN procedure_template_variables named ON (named.namespace_id, named.id) = (frame.variable_namespace_id, frame.variable_id)
    WHERE frame.procedure_id = pg_temp.u('cc', run) AND stored.storage_id = 'float' ORDER BY named.name, stored.float_value
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_model(pg_temp.u('d2', 22), 'coated graduated tube', pg_temp.u('d2', 2));
  SELECT pg_temp.new_asset(pg_temp.u('da', 97), 'coated tube', pg_temp.u('d2', 22));
  SELECT pg_temp.new_template(pg_temp.u('cb', 92), 'weigh the empty tube'), pg_temp.new_template(pg_temp.u('cb', 93), 'prepare the tube');
  RESET ROLE;
  SELECT pg_temp.variable(201, 92, 'tube', 'local', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(202, 92, 'design', 'local', '{"value_kind_id":"asset_model","storage_id":"asset_model"}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(203, 92, 'capacity', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mL","quantity_kind_id":"volume","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.variable(204, 92, 'capacity of the design', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mL","quantity_kind_id":"volume","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.variable(205, 92, 'tare', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.variable(206, 92, 'new tare', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.variable(211, 93, 'tare', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100}');
  SELECT pg_temp.property_variable(203, 201, 1, FALSE), pg_temp.property_variable(204, 202, 1, FALSE), pg_temp.property_variable(205, 201, 2, FALSE),
    pg_temp.property_variable(206, 201, 2, TRUE);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 92);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 93), pg_temp.u('cb', 93), pg_temp.u('cb', 92), 'weigh', 0);
  RESET ROLE;
  SELECT pg_temp.bind(93, 93, 206, 211);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 93);
  SELECT pg_temp.start_run(pg_temp.u('cc', 93), pg_temp.u('cb', 93), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 92), pg_temp.u('cb', 92), 'in_progress', pg_temp.u('cc', 93), pg_temp.u('b3', 93));
  SELECT pg_temp.record(931, 92, 201, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 22)));
  SELECT pg_temp.record(932, 92, 202, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 4)));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a run holds the model of a tube and a chosen design');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.readings(92)', $$VALUES ('capacity', 15::DOUBLE PRECISION, NULL::UUID), ('capacity of the design', 10, NULL)$$,
  'T482 T512 T514 read the value of the nearest model above, and no tare while only the model is known');
SELECT pg_temp.start_run(pg_temp.u('cc', 94), pg_temp.u('cb', 92), 'in_progress', NULL, NULL);
SELECT pg_temp.record(933, 94, 201, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 22)) || pg_temp.key('bound_asset', pg_temp.u('da', 97)));
SELECT is((SELECT count(*) FROM pg_temp.readings(94) WHERE variable = 'tare'), 0::BIGINT, 'T514 reads no tare of a tube that has none');
SELECT pg_temp.measure(941, 97, 1, now() - interval '3 days', 1), pg_temp.measure(942, 97, 2, now() - interval '1 day', 1),
  pg_temp.measure(943, 97, 3, now() - interval '1 day', 2), pg_temp.measure(944, 97, 4, now() + interval '1 hour', 1);
SELECT results_eq($$SELECT reading FROM pg_temp.readings(94) WHERE variable = 'tare'$$, $$VALUES (3::DOUBLE PRECISION)$$,
  'T513 reads the last tare holding at the start of the run, in its latest version');
SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 943)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('decision', pg_temp.u('de', 5)) || pg_temp.key('value', pg_temp.u('a1', 943))
  || pg_temp.key('value_resource', pg_temp.u('da', 97)) || '{"read_name":"tare"}');
SELECT pg_temp.measure(945, 97, 5, now() + interval '2 hours', 1);
SELECT results_eq($$SELECT reading FROM pg_temp.readings(94) WHERE variable = 'tare'$$, $$VALUES (3::DOUBLE PRECISION)$$,
  'T517 leaves the reading of a run alone when the tube is weighed again later');
SELECT is_empty($$SELECT value_id FROM procedure_decision_flags WHERE input_id = pg_temp.u('df', 943)$$, 'T517 flags no decision that read the tare when the tube is weighed again later');
SELECT pg_temp.measure(946, 97, 6, now() - interval '1 day', 3);
SELECT results_eq($$SELECT reading FROM pg_temp.readings(94) WHERE variable = 'tare'$$, $$VALUES (6::DOUBLE PRECISION)$$, 'T516 T517 reads the correction of the tare the run read');
SELECT results_eq($$SELECT value_id FROM procedure_decision_flags WHERE input_id = pg_temp.u('df', 943)$$, $$VALUES (pg_temp.u('a1', 946))$$, 'T517 flags the decision by the correction of the tare it read');
SELECT throws_ok($$SELECT pg_temp.measure(947, 97, 7, now() - interval '1 day', 3)$$, '23505',
  'duplicate key value violates unique constraint "asset_property_values_asset_declaration_holds_from_version_key"', 'T516 refuses a second value under one version of a measurement');
SELECT throws_ok($$SELECT pg_temp.complete(94); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Required output is missing', 'T515 refuses completing a run that wrote no new tare');
SELECT lives_ok($$
  SELECT pg_temp.record(934, 92, 201, 2, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 9)));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 934)) || pg_temp.key('procedure', pg_temp.u('cc', 92))
    || pg_temp.key('variable', pg_temp.u('b1', 201)) || '{"version":2,"reason":"Another tube was weighed.","flips_decisions":false}');
  SELECT pg_temp.measure(948, 9, 8, now(), 1, 92);
  SELECT pg_temp.complete(92), pg_temp.complete(93);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T515 completes a run that wrote its output as a property of the tube, and the run above it');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.readings(93)', $$VALUES ('tare', 8::DOUBLE PRECISION, pg_temp.u('cc', 92))$$, 'T515 hands the written tare up to the calling run');
SELECT results_eq($$SELECT * FROM pg_temp.readings(92) WHERE variable = 'new tare'$$, $$VALUES ('new tare', 8::DOUBLE PRECISION, pg_temp.u('cc', 92))$$,
  'T515 shows the written tare in the frame of its run');
SELECT pg_temp.start_run(pg_temp.u('cc', 95), pg_temp.u('cb', 92), 'in_progress', NULL, NULL);
SELECT pg_temp.record(935, 95, 201, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 9)));
SELECT results_eq($$SELECT * FROM pg_temp.readings(95)$$, $$VALUES ('capacity', 15::DOUBLE PRECISION, NULL::UUID), ('tare', 8, pg_temp.u('cc', 92))$$,
  'T482 T515 lets a later run read the tare and name the run that wrote it');
SELECT is((SELECT written.holds_from FROM asset_property_values written WHERE written.id = pg_temp.u('a1', 948)), (SELECT ended_at FROM procedures WHERE id = pg_temp.u('cc', 92)), 'T515 the written tare holds from the end of its run');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 94), 'weigh the full tube');
  RESET ROLE;
  SELECT pg_temp.variable(221, 94, 'tube', 'local', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(222, 94, 'tare', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.property_variable(222, 221, 2, FALSE);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 94);
  SELECT pg_temp.start_run(pg_temp.u('cc', 96), pg_temp.u('cb', 94), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(936, 96, 221, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)) || pg_temp.key('bound_asset', pg_temp.u('da', 9)));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a run of another procedure holds the weighed tube');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT * FROM pg_temp.readings(96)$$, $$VALUES ('tare', 8::DOUBLE PRECISION, pg_temp.u('cc', 92))$$, 'T515 a run of another procedure reads the written tare');
ROLLBACK TO property_variables;

-- Runs share an asset with the runs they call, and a batch keeps its samples by versions.
SAVEPOINT shared_assets;
CREATE FUNCTION pg_temp.asset_variable(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, role TEXT, demanded BOOLEAN DEFAULT FALSE, chosen_by INTEGER DEFAULT NULL)
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(number, template, variable_name, direction, jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', role, 'requires_asset', demanded, 'nullable', direction = 'output')
    || CASE WHEN chosen_by IS NULL THEN pg_temp.key('asset_model', pg_temp.u('d2', 1)) ELSE pg_temp.key('typing_declaration', pg_temp.u('b1', chosen_by)) END)
$$;
-- Records an asset of the graduated tubes, or the model alone, as `value` of `variable` in `run`.
CREATE FUNCTION pg_temp.hold(value INTEGER, run INTEGER, variable INTEGER, asset INTEGER DEFAULT NULL, value_version INTEGER DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(value, run, variable, value_version, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2))
    || CASE WHEN asset IS NOT NULL THEN pg_temp.key('bound_asset', pg_temp.u('da', asset)) ELSE '{}' END);
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(gen_random_uuid()) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', value_version, 'reason', 'Another one was held.', 'flips_decisions', false)) WHERE value_version > 1;
$$;
CREATE FUNCTION pg_temp.inherit(value INTEGER, run INTEGER, parent_value INTEGER, parent_run INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('asset_value_inheritances', pg_temp.entity(gen_random_uuid()) || pg_temp.key('value', pg_temp.u('a1', value)) || pg_temp.key('resource', pg_temp.u('cc', run))
    || pg_temp.key('parent_value', pg_temp.u('a1', parent_value)) || pg_temp.key('parent_resource', pg_temp.u('cc', parent_run)))
$$;
CREATE FUNCTION pg_temp.fill(value INTEGER, asset INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE public.values SET bound_asset_namespace_id = '30000000-0000-7000-8000-000000000001', bound_asset_id = pg_temp.u('da', asset) WHERE id = pg_temp.u('a1', value);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.held(VARIADIC numbers INTEGER[]) RETURNS TABLE (asset UUID) LANGUAGE sql AS $$
  SELECT stored.bound_asset_id FROM unnest(numbers) WITH ORDINALITY listed(number, place) JOIN public.values stored ON stored.id = pg_temp.u('a1', listed.number) ORDER BY listed.place
$$;
-- Lists the samples `members` as `value_version` of the batch 305 of `run`.
CREATE FUNCTION pg_temp.batch(value INTEGER, run INTEGER, value_version INTEGER, VARIADIC members INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(value, run, 305, value_version, '{}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(gen_random_uuid()) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', 305))
    || jsonb_build_object('version', value_version, 'reason', 'The batch changed.', 'flips_decisions', false)) WHERE value_version > 1;
  SELECT pg_temp.element(value, member, place::INTEGER) FROM unnest(members) WITH ORDINALITY listed(member, place);
$$;
CREATE FUNCTION pg_temp.run_for(run INTEGER, step INTEGER, template INTEGER, caller INTEGER, value INTEGER, sample INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', template), 'in_progress', pg_temp.u('cc', caller), pg_temp.u('b3', step));
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', value),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', sample) WHERE id = pg_temp.u('cc', run)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'product ' || number, pg_temp.u('d2', 2)) FROM generate_series(301, 312) number;
  SELECT pg_temp.new_asset(pg_temp.u('da', 313), 'oven 2', pg_temp.u('d2', 3)), pg_temp.new_asset(pg_temp.u('da', 314), 'plain tube', pg_temp.u('d2', 1));
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (301, 'prepare the samples'), (302, 'weigh the tube'), (303, 'spin one sample'), (304, 'pool samples'), (305, 'split a sample'), (306, 'check the balance'), (308, 'split and spin')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.asset_variable(301, 301, 'tube', 'local', 'input'), pg_temp.asset_variable(302, 301, 'balance', 'local', 'instrument');
  SELECT pg_temp.variable(303, 301, 'design', 'local', '{"value_kind_id":"asset_model","storage_id":"asset_model"}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.asset_variable(304, 301, 'aliquot', 'local', 'produced', FALSE, 303);
  SELECT pg_temp.asset_variable(351, 306, 'balance', 'local', 'instrument'), pg_temp.asset_variable(352, 306, 'sealed tube', 'local', 'input', TRUE);
  SELECT pg_temp.collection(305, 301, 'samples');
  SELECT pg_temp.asset_variable(311, 302, 'tube', 'local', 'input'), pg_temp.asset_variable(312, 302, 'second tube', 'local', 'input'), pg_temp.variable(313, 302, 'reading', 'local', '{"value_kind_id":"boolean","storage_id":"boolean"}');
  SELECT pg_temp.asset_variable(321, 303, 'sample', 'input', 'input'), pg_temp.asset_variable(322, 303, 'supernatant', 'output', 'produced');
  SELECT pg_temp.asset_variable(331, 304, 'sack', 'local', 'input'), pg_temp.asset_variable(332, 304, 'salt', 'local', 'consumed'), pg_temp.asset_variable(333, 304, 'mixer', 'local', 'instrument'),
    pg_temp.asset_variable(334, 304, 'lot', 'local', 'produced');
  SELECT pg_temp.variable(335, 304, 'pooled', 'local', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"consumed","minimum_count":1,"maximum_count":14,"shortfall_fails":false}'
    || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.asset_variable(341, 305, 'sample', 'local', 'consumed');
  SELECT pg_temp.variable(342, 305, 'replicates', 'local', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"produced","minimum_count":3,"maximum_count":3,"shortfall_fails":false}'
    || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 302), pg_temp.u('cb', 303), pg_temp.u('cb', 304), pg_temp.u('cb', 305), pg_temp.u('cb', 306));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 301), pg_temp.u('cb', 301), pg_temp.u('cb', 302), 'weigh', 0), pg_temp.new_step(pg_temp.u('b3', 302), pg_temp.u('cb', 301), pg_temp.u('cb', 303), 'spin', 1),
    pg_temp.new_step(pg_temp.u('b3', 303), pg_temp.u('cb', 301), pg_temp.u('cb', 302), 'weigh again', 2);
  RESET ROLE;
  SELECT pg_temp.iterate(301, 302, 305);
  SELECT pg_temp.bind(302, 302, 321, 305);
  SELECT pg_temp.asset_variable(361, 308, 'sample', 'local', 'consumed');
  SELECT pg_temp.variable(363, 308, 'replicates', 'local', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"produced","minimum_count":3,"maximum_count":3,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 309), pg_temp.u('cb', 308), pg_temp.u('cb', 303), 'spin', 0);
  RESET ROLE;
  SELECT pg_temp.iterate(308, 309, 363);
  SELECT pg_temp.bind(309, 309, 321, 363);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 308);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 301);
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 301), 'in_progress', NULL, NULL) FROM generate_series(301, 303) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 306), 'in_progress', NULL, NULL) FROM generate_series(341, 342) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', 311), pg_temp.u('cb', 302), 'in_progress', pg_temp.u('cc', 301), pg_temp.u('b3', 301));
  SELECT pg_temp.start_run(pg_temp.u('cc', 312), pg_temp.u('cb', 302), 'in_progress', pg_temp.u('cc', 301), pg_temp.u('b3', 303));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a run prepares samples and calls a weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.hold(1301, 301, 301), pg_temp.hold(1311, 311, 311), pg_temp.hold(1312, 312, 311);
  SELECT pg_temp.inherit(1311, 311, 1301, 301), pg_temp.inherit(1312, 312, 1301, 301); SET CONSTRAINTS ALL IMMEDIATE$$, 'T131, T132 and T133 let two weighings inherit a tube known by its model');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT colleague_inherits;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 311), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'writer');
SELECT pg_temp.hold(1313, 311, 312);
CREATE FUNCTION pg_temp.colleague_inherits() RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('asset_value_inheritances', pg_temp.entity(gen_random_uuid()) || pg_temp.key('value', pg_temp.u('a1', 1313)) || pg_temp.key('resource', pg_temp.u('cc', 311))
    || pg_temp.key('parent_value', pg_temp.u('a1', 1301)) || pg_temp.key('parent_resource', pg_temp.u('cc', 301)) || jsonb_build_object('namespace_id', authz.caller_namespace()));
  RESET ROLE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.entity(UUID), pg_temp.key(TEXT, UUID), pg_temp.insert_row(REGCLASS, JSONB) TO authenticated;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT throws_ok('SELECT pg_temp.colleague_inherits()', '42501', 'new row violates row-level security policy for table "asset_value_inheritances"', 'T489 refuses a writer of the weighing who does not read its caller');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 301), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT lives_ok('SELECT pg_temp.colleague_inherits(); SET CONSTRAINTS ALL IMMEDIATE', 'T489 lets a reader of the caller inherit its tube');
ROLLBACK TO colleague_inherits;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.hold(1313, 311, 312); SELECT pg_temp.hold(1314, 302, 301); SELECT pg_temp.inherit(1313, 311, 1314, 302)$$,
  '23514', 'Inherited value is outside the frame of the caller', 'T131 refuses a value of a run that is no caller');
SELECT throws_ok($$SELECT pg_temp.record(1313, 311, 312, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1))); SELECT pg_temp.inherit(1313, 311, 1301, 301)$$,
  '23514', 'Inherited value holds another model', 'T130 T132 refuses another model than the one of the caller');
SELECT throws_ok($$SELECT pg_temp.hold(1313, 311, 312, 1); SELECT pg_temp.inherit(1313, 311, 1301, 301)$$,
  '23514', 'Inherited value holds another asset', 'T130 and T133 refuse another asset than the one of the caller');
SELECT throws_ok($$SELECT pg_temp.hold(1302, 301, 302), pg_temp.hold(1313, 311, 312); SELECT pg_temp.inherit(1313, 311, 1302, 301)$$,
  '23514', 'Inherited value has an incompatible role', 'T134 refuses an input that inherits an instrument');
SELECT throws_ok($$SELECT pg_temp.batch(1305, 301, 1, 1); SELECT pg_temp.inherit(1305, 301, 1301, 301)$$,
  '23514', 'Inherited value is outside the frame of the caller', 'T131 refuses an inheritance of a run without a caller');
SELECT throws_ok($$SELECT pg_temp.batch(1305, 301, 1, 1); SELECT pg_temp.hold(1313, 311, 312); SELECT pg_temp.inherit(1313, 311, 1305, 301); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23503', 'insert or update on table "asset_value_inheritances" violates foreign key constraint "asset_value_inheritances_parent_value_fkey"', 'T136 refuses a collection inherited as an asset');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(1313, 311, 313, 1, '{"boolean_value":true}'); SELECT pg_temp.inherit(1313, 311, 1301, 301); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23503', 'insert or update on table "asset_value_inheritances" violates foreign key constraint "asset_value_inheritances_value_fkey"', 'T136 refuses a reading that inherits an asset');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.record(1305, 301, 305, 1, '{}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T137 starts a batch empty');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT named_by_a_step;
SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 1311)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('decision', pg_temp.u('de', 5)) || pg_temp.key('value', pg_temp.u('a1', 1311))
  || pg_temp.key('value_resource', pg_temp.u('cc', 311)) || '{"read_name":"tube"}');
SELECT lives_ok($$SELECT pg_temp.fill(1311, 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T129 lets a weighing name its tube once');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.held(1301, 1311, 1312)', $$SELECT pg_temp.u('da', 1) FROM generate_series(1, 3)$$, 'T130 carries the name to the caller and to the other weighing');
SELECT is((SELECT max(version) FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 311)), 1, 'T129 names a tube without a new version');
SELECT is_empty($$SELECT value_id FROM procedure_decision_flags WHERE input_id = pg_temp.u('df', 1311)$$, 'T129 flags no decision that read the unnamed tube');
SELECT throws_ok($$SELECT pg_temp.fill(1311, 2)$$, '23514', 'Asset value already names its asset', 'T129 refuses a second name');
SELECT throws_ok($$SELECT pg_temp.fill(1301, 2)$$, '23514', 'Asset value already names its asset', 'T129 refuses a second name given by the caller');
ROLLBACK TO named_by_a_step;
SELECT pg_temp.complete(311);
SELECT throws_ok($$SELECT pg_temp.fill(1311, 1)$$, '23514', 'Asset is filled only while its run is open', 'T129 refuses a name given to a closed run');
SELECT lives_ok($$SELECT pg_temp.fill(1301, 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T130 lets the open caller name the tube of a completed weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.held(1311, 1312)', $$SELECT pg_temp.u('da', 1) FROM generate_series(1, 2)$$, 'T130 carries the name of the caller to its weighings, the completed one included');
SELECT throws_ok($$SELECT pg_temp.hold(1313, 312, 312, 2); SELECT pg_temp.inherit(1313, 312, 1301, 301)$$, '23514', 'Inherited value holds another asset', 'T130 T133 refuses a named tube under a caller that names another');
SELECT throws_ok($$SELECT pg_temp.fill(1314, 314) FROM pg_temp.hold(1314, 302, 301); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "values" violates foreign key constraint "values_asset_fkey"', 'T127 refuses an asset of another model than its value');
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$SELECT pg_temp.hold(1321, 341, 351); SELECT pg_temp.complete(341); SET CONSTRAINTS ALL IMMEDIATE$$, 'T128 completes a run whose balance is known by its model');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT role_id FROM public.values WHERE id = pg_temp.u('a1', 1321)), 'instrument', 'T128 keeps the role of the balance');
SELECT throws_ok($$SELECT pg_temp.hold(1322, 342, 352); SELECT pg_temp.complete(342); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Asset variable requires its asset',
  'T128 refuses a completion that leaves a demanded tube unnamed');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($$SELECT pg_temp.hold(1323, 303, 304, 301)$$, '23514', 'Asset model does not satisfy its declaration', 'T125 refuses an aliquot before its design is chosen');
SELECT pg_temp.record(1324, 303, 303, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)));
SELECT throws_ok($$SELECT pg_temp.record(1323, 303, 304, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1)) || pg_temp.key('bound_asset', pg_temp.u('da', 314)))$$,
  '23514', 'Asset model does not satisfy its declaration', 'T125 refuses an aliquot of another design than the chosen one');
SAVEPOINT descendant_aliquot;
SELECT lives_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.new_model(pg_temp.u('d2', 315), 'coated graduated tube', pg_temp.u('d2', 2)); SELECT pg_temp.new_asset(pg_temp.u('da', 315), 'coated tube', pg_temp.u('d2', 315)); RESET ROLE;
  SELECT pg_temp.record(1323, 303, 304, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 315)) || pg_temp.key('bound_asset', pg_temp.u('da', 315))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T125 takes an aliquot of a design below the chosen one');
ROLLBACK TO descendant_aliquot;
SELECT lives_ok($$SELECT pg_temp.hold(1323, 303, 304, 301); SET CONSTRAINTS ALL IMMEDIATE$$, 'T125 and T135 take an aliquot of the chosen design');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 304), 'in_progress', NULL, NULL) FROM generate_series(304, 308) number;
SELECT throws_ok($$SELECT pg_temp.hold(1331, 304, 334, 301); SET CONSTRAINTS ALL IMMEDIATE$$, '23505', 'Asset is produced by another value', 'T135 refuses an asset produced by two runs');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.hold(1331, 304, 334, 302); SELECT pg_temp.hold(1332, 304, 334, 303, 2); SELECT pg_temp.hold(1333, 304, 334, 302, 3); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T446 takes a correction from tube A to tube B and back to tube A');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.hold(1334, 305, 334, 303); SET CONSTRAINTS ALL IMMEDIATE$$, 'T446 lets another run produce the tube a correction gave up');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.hold(1335, 306, 334, 302); SET CONSTRAINTS ALL IMMEDIATE$$, '23505', 'Asset is produced by another value', 'T446 refuses a second current product');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok(format($$SELECT pg_temp.hold(%1$s, %2$s, 334, %3$s);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = %4$L, ended_at = now(), note = 'The tube broke.' WHERE id = pg_temp.u('cc', %2$s);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', %5$s), pg_temp.u('cb', 304), 'in_progress', NULL, NULL);
  SELECT pg_temp.hold(%1$s + 5, %5$s, 334, %3$s); SET CONSTRAINTS ALL IMMEDIATE; SET CONSTRAINTS ALL DEFERRED$$, value, run, asset, status, attempt), 'T446 lets a new attempt produce the tube of a run that ' || status)
  FROM (VALUES (1341, 307, 304, 'aborted', 321), (1342, 308, 305, 'failed', 322)) ended(value, run, asset, status, attempt);

SELECT lives_ok($$SELECT pg_temp.batch(1351, 303, 1, 1, 2, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T137 T138 T139 T140 T141 record a batch and its samples');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.element(1351, 313, 4)$$, '23514', 'Collection element has incompatible model', 'T140 refuses an oven among the tubes');
SELECT throws_ok($$SELECT pg_temp.element(1351, 3, 4)$$, '23505', 'duplicate key value violates unique constraint "asset_collection_elements_collection_asset_key"', 'T141 refuses a sample listed twice');
SELECT throws_ok($$SELECT pg_temp.insert_row('asset_collection_elements', pg_temp.entity(gen_random_uuid()) || pg_temp.key('collection', pg_temp.u('a1', 1351)) || pg_temp.key('collection_resource', pg_temp.u('cc', 303)) || '{"position":4}')$$,
  '23502', 'null value in column "asset_namespace_id" of relation "asset_collection_elements" violates not-null constraint', 'T139 refuses an element that names no asset');
SELECT throws_ok($$SELECT pg_temp.element(1323, 1, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "asset_collection_elements" violates foreign key constraint "asset_collection_elements_collection_resource_namespace_id_fkey"', 'T138 refuses an element of a value that is no collection');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT recorded_earlier;
SET LOCAL session_replication_role = replica;
UPDATE procedure_values SET recorded_at = now() - interval '1 minute' WHERE id = pg_temp.u('a1', 1351);
SET LOCAL session_replication_role = origin;
SELECT throws_ok($$SELECT pg_temp.element(1351, 4, 4)$$, '23514', 'Recorded collections require a new version', 'T142 refuses a sample added to a recorded batch');
SELECT throws_ok(format($$SET LOCAL ROLE authenticated; %s$$, change), '42501', 'permission denied for table asset_collection_elements', 'T142 lets no client ' || refused || ' a recorded sample')
  FROM (VALUES ('UPDATE asset_collection_elements SET position = 9', 'move'), ('DELETE FROM asset_collection_elements', 'remove')) edits(change, refused);
ROLLBACK TO recorded_earlier;
SELECT lives_ok($$SELECT pg_temp.batch(1352, 303, 2, 1, 2, 3, 4); SET CONSTRAINTS ALL IMMEDIATE$$, 'T142 and T143 add a sample by a new version of the batch');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.batch(1353, 303, 3, 1, 2, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T447 lets a version leave out a sample without a history');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.run_for(331, 302, 303, 303, 1353, 1);
SELECT throws_ok($$SELECT pg_temp.batch(1354, 303, 4, 1, 2, 3, 5)$$, '23514', 'Batch step already started', 'T143 refuses a sample added once a step that waits for the batch started');
SELECT throws_ok($$SELECT pg_temp.batch(1354, 303, 4, 2, 3); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T447 refuses a version without a sample that was spun');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.batch(1354, 303, 4, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T447 lets a version leave out a sample nobody worked on after a step started');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.batch(1355, 303, 5, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run',
  'T144 knows the history of a sample recorded under an earlier version of its batch');
SET CONSTRAINTS ALL DEFERRED;

CREATE FUNCTION pg_temp.sources(product INTEGER) RETURNS SETOF UUID LANGUAGE sql AS $$
  SELECT source_asset_id FROM asset_sources WHERE asset_id = pg_temp.u('da', product) ORDER BY source_asset_id
$$;
SELECT lives_ok($$SELECT pg_temp.hold(1361, 331, 322, 306);
  SELECT pg_temp.start_run(pg_temp.u('cc', 332), pg_temp.u('cb', 304), 'in_progress', NULL, NULL);
  SELECT pg_temp.hold(1362, 332, 331, 7), pg_temp.hold(1363, 332, 332, 8), pg_temp.hold(1364, 332, 333, 9), pg_temp.hold(1365, 332, 334, 307);
  SELECT pg_temp.record(1366, 332, 335, 1, '{}');
  SELECT pg_temp.element(1366, number, number) FROM generate_series(10, 11) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', 333), pg_temp.u('cb', 305), 'in_progress', NULL, NULL);
  SELECT pg_temp.hold(1367, 333, 341, 12); SELECT pg_temp.record(1368, 333, 342, 1, '{}');
  SELECT pg_temp.element(1368, number, number) FROM generate_series(308, 310) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', 334), pg_temp.u('cb', 304), 'in_progress', NULL, NULL);
  SELECT pg_temp.hold(1369, 334, 331, 307), pg_temp.hold(1370, 334, 334, 311);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T144 and T444 spin a sample, pool two into a lot, split one and take the lot into the next step');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.sources(306)', $$VALUES (pg_temp.u('da', 1))$$, 'T145 traces a supernatant to the sample its run was for');
SELECT results_eq('SELECT * FROM pg_temp.sources(307)', $$SELECT pg_temp.u('da', number) FROM (VALUES (7), (8), (10), (11)) held(number)$$,
  'T145 and T445 trace a lot to what its run consumed or took as input, and leave the mixer out');
SELECT results_eq($$SELECT pg_temp.sources(number) FROM generate_series(308, 310) number$$, $$SELECT pg_temp.u('da', 12) FROM generate_series(1, 3)$$, 'T146 traces each replicate to the sample it was split from');
SELECT lives_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.new_asset(pg_temp.u('da', number), 'replicate ' || number, pg_temp.u('d2', 2)) FROM generate_series(316, 320) number; RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 351), pg_temp.u('cb', 308), 'in_progress', NULL, NULL);
  SELECT pg_temp.hold(1381, 351, 361, 13), pg_temp.record(1382, 351, 363, 1, '{}');
  SELECT pg_temp.element(1382, 315 + number, number) FROM generate_series(1, 3) number;
  SELECT pg_temp.run_for(352 + number, 309, 303, 351, 1382, 315 + number) FROM generate_series(1, 3) number;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T146 a run produces three replicates and spins each');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 357), pg_temp.u('cb', 305), 'in_progress', NULL, NULL), pg_temp.record(1383, 357, 342, 1, '{}'); SELECT pg_temp.element(1383, 318 + number, number) FROM generate_series(1, 2) number;
  SELECT pg_temp.complete(357); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Load below its minimum count needs a deviation', 'T146 refuses completing a split that left two replicates of three without a deviation');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq('SELECT * FROM pg_temp.sources(311)', $$VALUES (pg_temp.u('da', 307))$$, 'T444 lets the next step take the lot as one asset');
UPDATE procedures SET status_id = 'aborted', ended_at = now(), note = 'The lot was dropped.' WHERE id = pg_temp.u('cc', 334);
SELECT is_empty('SELECT * FROM pg_temp.sources(311)', 'T145 takes no source from an aborted run');
ROLLBACK TO shared_assets;

-- The origin of what a run takes, judged when it completes by the runs its performer reads. The server flags a strict requirement missed without a reason.
SAVEPOINT origins;
CREATE FUNCTION pg_temp.holds_asset(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, role TEXT, model INTEGER DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(number, template, variable_name, direction, jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', role, 'requires_asset', false, 'nullable', direction = 'output')
    || pg_temp.key('asset_model', pg_temp.u('d2', model)))
$$;
CREATE FUNCTION pg_temp.holds_number(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, unit TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(number, template, variable_name, direction, jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float', 'unit', unit, 'minimum_float', 0, 'maximum_float', 100, 'nullable', direction <> 'input'))
$$;
CREATE FUNCTION pg_temp.takes(value INTEGER, run INTEGER, variable INTEGER, asset INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(value, run, variable, 1, pg_temp.key('bound_asset_model', held.model_id) || pg_temp.key('bound_asset', held.id)) FROM assets held WHERE held.id = pg_temp.u('da', asset)
$$;
-- Requires, of the requirement of `template`, that `function_id` holds over a variable of the origin run and `compared`, a variable or a fixed value.
CREATE FUNCTION pg_temp.condition(number INTEGER, template INTEGER, required INTEGER, function_id TEXT, origin_variable INTEGER, compared INTEGER, fixed JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  shared JSONB := pg_temp.key('procedure_template', pg_temp.u('cb', template));
  origin JSONB;
BEGIN
  SELECT pg_temp.key('required_template', owner_id) || pg_temp.key('required_template_organization', organization_id) INTO origin FROM value_declarations WHERE id = pg_temp.u('b1', required);
  PERFORM pg_temp.insert_row('procedure_template_origin_conditions', pg_temp.entity(pg_temp.u('b8', number)) || shared || origin || pg_temp.key('requirement', pg_temp.u('b9', template)) || jsonb_build_object('catalog_function_id', function_id));
  PERFORM pg_temp.insert_row('procedure_template_origin_condition_arguments', pg_temp.entity(pg_temp.u('b8', 10 * number + 1)) || shared || origin || pg_temp.key('condition', pg_temp.u('b8', number))
    || pg_temp.key('origin_variable', pg_temp.u('b1', origin_variable)) || '{"position":1,"fixed":false}');
  PERFORM pg_temp.insert_row('procedure_template_origin_condition_arguments', pg_temp.entity(pg_temp.u('b8', 10 * number + 2)) || shared || origin || pg_temp.key('condition', pg_temp.u('b8', number))
    || CASE WHEN compared IS NOT NULL THEN pg_temp.key('requiring_variable', pg_temp.u('b1', compared)) ELSE '{}' END || jsonb_build_object('position', 2, 'fixed', compared IS NULL));
  IF compared IS NULL THEN
    PERFORM pg_temp.value(pg_temp.u('a1', 10 * number), bound.id, pg_temp.u('cb', template), 'procedure_template_origin_condition_values', fixed),
        pg_temp.insert_row('procedure_template_origin_condition_values', pg_temp.entity(pg_temp.u('a1', 10 * number)) || shared || pg_temp.key('condition', pg_temp.u('b8', number))
          || jsonb_build_object('declaration_owner_namespace_id', bound.owner_namespace_id, 'declaration_owner_id', bound.owner_id, 'declaration_namespace_id', bound.namespace_id, 'declaration_id', bound.id,
            'catalog_function_id', function_id, 'position', 2))
      FROM catalog_function_parameters bound WHERE bound.catalog_function_id = condition.function_id AND bound.position = 2;
  END IF;
END
$$;
-- Requires of the input of `template` that it comes from `required`, and optionally that `function_id` holds over a variable of the origin run and `compared`, a variable or a fixed value.
CREATE FUNCTION pg_temp.requires(template INTEGER, input INTEGER, required INTEGER, details JSONB DEFAULT '{}', function_id TEXT DEFAULT NULL, origin_variable INTEGER DEFAULT NULL, compared INTEGER DEFAULT NULL, fixed JSONB DEFAULT NULL)
RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  shared JSONB := pg_temp.key('procedure_template', pg_temp.u('cb', template));
  origin JSONB;
BEGIN
  SELECT pg_temp.key('required_template', owner_id) || pg_temp.key('required_template_organization', organization_id) INTO origin FROM value_declarations WHERE id = pg_temp.u('b1', required);
  PERFORM pg_temp.insert_row('procedure_template_origin_requirements', pg_temp.entity(pg_temp.u('b9', template)) || shared || origin || pg_temp.key('input_variable', pg_temp.u('b1', input))
    || pg_temp.key('required_variable', pg_temp.u('b1', required)) || jsonb_build_object('input_value_kind_id', (SELECT value_kind_id FROM value_declarations WHERE id = pg_temp.u('b1', input)),
      'presence_id', 'required', 'through_sources', false, 'range_enforcement_id', 'strict') || details);
  IF function_id IS NULL THEN RETURN; END IF;
  PERFORM pg_temp.condition(template, template, required, function_id, origin_variable, compared, fixed);
END
$$;
-- Completes `run` as the caller, whose rights judge its origins, and tells whether the server flagged it.
CREATE FUNCTION pg_temp.judged(run INTEGER) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = pg_temp.u('cc', run);
  SET CONSTRAINTS ALL IMMEDIATE;
  RESET ROLE;
  SET CONSTRAINTS ALL DEFERRED;
  RETURN CASE WHEN EXISTS (SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', run)) THEN 'flagged' ELSE 'clean' END;
END
$$;
-- A weighing of `asset` on `balance`, or an irradiation of `asset`, completed `hours` before now.
CREATE FUNCTION pg_temp.ended_before(run INTEGER, hours INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'completed', started_at = now() - make_interval(hours => hours + 1), ended_at = now() - make_interval(hours => hours) WHERE id = pg_temp.u('cc', run);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.weighed(run INTEGER, asset INTEGER, balance INTEGER, mass DOUBLE PRECISION, hours INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 9301), 'in_progress', NULL, NULL);
  SELECT pg_temp.takes(10 * run + 1, run, 9301, asset), pg_temp.takes(10 * run + 2, run, 9302, balance), pg_temp.record(10 * run + 3, run, 9303, 1, jsonb_build_object('float_value', mass));
  SELECT pg_temp.ended_before(run, hours)
$$;
CREATE FUNCTION pg_temp.irradiated(run INTEGER, asset INTEGER, temperature DOUBLE PRECISION, hours INTEGER, template INTEGER DEFAULT 9303) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', template), 'in_progress', NULL, NULL);
  SELECT pg_temp.takes(10 * run + 1, run, 9321 + 10 * (template - 9303), asset);
  SELECT pg_temp.record(10 * run + 2, run, 9322 + 10 * (template - 9303), 1, jsonb_build_object('float_value', temperature)) WHERE temperature IS NOT NULL;
  SELECT pg_temp.ended_before(run, hours)
$$;
-- A run of a requiring template over `asset`, or over the value `variable` of an earlier run.
CREATE FUNCTION pg_temp.over_asset(run INTEGER, template INTEGER, asset INTEGER) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', template), 'in_progress', NULL, NULL);
  PERFORM pg_temp.takes(10 * run + 1, run, 10 * template + 1, asset);
  RETURN pg_temp.judged(run);
END
$$;
CREATE FUNCTION pg_temp.over_value(run INTEGER, template INTEGER, source INTEGER, variable INTEGER, source_template INTEGER) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', template), 'in_progress', NULL, NULL);
  PERFORM pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', run)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('procedure_template', pg_temp.u('cb', template))
    || pg_temp.key('variable', pg_temp.u('b1', 10 * template + 1)) || pg_temp.key('source_procedure', pg_temp.u('cc', source)) || pg_temp.key('source_procedure_template', pg_temp.u('cb', source_template))
    || pg_temp.key('source_variable', pg_temp.u('b1', variable)) || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now()));
  RETURN pg_temp.judged(run);
END
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', 9300 + number), 'traced sample ' || number, pg_temp.u('d2', 2)) FROM generate_series(1, 20) number;
  SELECT pg_temp.new_asset(pg_temp.u('da', 9331), 'balance', pg_temp.u('d2', 3)), pg_temp.new_asset(pg_temp.u('da', 9332), 'other balance', pg_temp.u('d2', 3)), pg_temp.new_asset(pg_temp.u('da', 9333), 'tube used as a balance', pg_temp.u('d2', 1));
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9301, 'weigh a traced sample'), (9302, 'weigh through a call'), (9303, 'irradiate'), (9305, 'extract'), (9306, 'prepare a traced sample'), (9307, 'weigh through another call'),
    (9311, 'moisture'), (9312, 'recent moisture'), (9313, 'moisture on a balance'), (9314, 'moisture on the given balance'), (9315, 'moisture of the same sample'), (9316, 'guided moisture'),
    (9321, 'dissect an irradiated sample'), (9322, 'dissect a hot sample'), (9323, 'dissect a cool sample'), (9324, 'dissect at a set temperature'), (9325, 'culture'), (9326, 'culture through sources'), (9327, 'culture unless hot'), (9328, 'dissect a warm sample')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.holds_asset(9301, 9301, 'sample', 'input', 'input'), pg_temp.holds_asset(9302, 9301, 'balance', 'input', 'instrument', 3), pg_temp.holds_number(9303, 9301, 'mass', 'output', 'mg');
  SELECT pg_temp.holds_number(9311, 9302, 'total', 'output', 'mg'), pg_temp.holds_number(93071, 9307, 'net mass', 'output', 'mg');
  SELECT pg_temp.holds_asset(9321, 9303, 'irradiated', 'input', 'input'), pg_temp.holds_number(9322, 9303, 'temperature', 'output', 'Cel');
  SELECT pg_temp.holds_asset(9341, 9305, 'source', 'input', 'consumed'), pg_temp.holds_asset(9342, 9305, 'product', 'output', 'produced'), pg_temp.holds_asset(9343, 9305, 'holder', 'input', 'instrument');
  SELECT pg_temp.holds_number(10 * template + 1, template, 'dry mass', 'input', 'mg') FROM generate_series(9311, 9316) template;
  SELECT pg_temp.holds_asset(93152, 9315, 'sample', 'input', 'input'), pg_temp.holds_number(93112, 9311, 'scratch', 'local', 'mg');
  SELECT pg_temp.holds_asset(10 * template + 1, template, 'sample', 'input', 'input') FROM generate_series(9321, 9328) template;
  SELECT pg_temp.requires(9311, 93111, 9303), pg_temp.requires(9312, 93121, 9303, '{"maximum_age":86400}'),
    pg_temp.requires(9313, 93131, 9303, '{}', 'descends_from', 9302, NULL, pg_temp.key('bound_asset_model', pg_temp.u('d2', 3))),
    pg_temp.requires(9314, 93141, 9303, '{}', 'is_asset', 9302, NULL, pg_temp.key('bound_asset_model', pg_temp.u('d2', 3)) || pg_temp.key('bound_asset', pg_temp.u('da', 9331))),
    pg_temp.requires(9315, 93151, 9303, '{}', 'same_asset', 9301, 93152), pg_temp.requires(9316, 93161, 9303, '{"range_enforcement_id":"guideline"}');
  SELECT pg_temp.requires(9321, 93211, 9321), pg_temp.requires(9322, 93221, 9321, '{}', 'at_least', 9322, NULL, '{"float_value":60}'), pg_temp.requires(9323, 93231, 9321, '{}', 'at_most', 9322, NULL, '{"float_value":60}'),
    pg_temp.requires(9324, 93241, 9321, '{}', 'equals', 9322, NULL, '{"float_value":60}'), pg_temp.requires(9325, 93251, 9321, '{"presence_id":"forbidden"}'),
    pg_temp.requires(9326, 93261, 9321, '{"presence_id":"forbidden","through_sources":true}'), pg_temp.requires(9327, 93271, 9321, '{"presence_id":"forbidden"}', 'at_least', 9322, NULL, '{"float_value":60}'),
    pg_temp.requires(9328, 93281, 9321, '{}', 'at_least', 9322, NULL, '{"float_value":60}');
  SELECT pg_temp.condition(9341, 9328, 9321, 'at_most', 9322, NULL, '{"float_value":70}');
  SELECT pg_temp.insert_row('procedure_template_constraints', pg_temp.entity(pg_temp.u('b8', 9351)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9321)) || '{"catalog_function_id":"descends_from"}');
  SELECT pg_temp.insert_row('procedure_template_constraint_arguments', pg_temp.entity(pg_temp.u('b8', 93510 + place)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9321)) || pg_temp.key('constraint', pg_temp.u('b8', 9351))
    || jsonb_build_object('position', place, 'fixed', place = 2) || CASE place WHEN 1 THEN pg_temp.key('variable', pg_temp.u('b1', 93211)) ELSE '{}' END) FROM generate_series(1, 2) place;
  SELECT pg_temp.value(pg_temp.u('a1', 93510), bound.id, pg_temp.u('cb', 9321), 'procedure_template_constraint_argument_values', pg_temp.key('bound_asset_model', pg_temp.u('d2', 1))),
      pg_temp.insert_row('procedure_template_constraint_argument_values', pg_temp.entity(pg_temp.u('a1', 93510)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9321)) || pg_temp.key('constraint', pg_temp.u('b8', 9351))
        || jsonb_build_object('declaration_owner_namespace_id', bound.owner_namespace_id, 'declaration_owner_id', bound.owner_id, 'declaration_namespace_id', bound.namespace_id, 'declaration_id', bound.id, 'catalog_function_id', 'descends_from', 'position', 2))
    FROM catalog_function_parameters bound WHERE bound.catalog_function_id = 'descends_from' AND bound.position = 2;
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9301), pg_temp.u('cb', 9303), pg_temp.u('cb', 9305));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9311), pg_temp.u('cb', 9302), pg_temp.u('cb', 9301), 'weigh', 0), pg_temp.new_step(pg_temp.u('b3', 9371), pg_temp.u('cb', 9307), pg_temp.u('cb', 9301), 'weigh', 0);
  RESET ROLE;
  SELECT pg_temp.bind(9311, 9311, 9303, 9311), pg_temp.bind(9371, 9371, 9303, 93071);
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9302), pg_temp.u('cb', 9307)) OR id IN (SELECT pg_temp.u('cb', number) FROM generate_series(9311, 9328) number);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T349 templates requiring and forbidding origins are published');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT stored.bound_asset_model_id, stored.resource_id FROM procedure_template_constraint_argument_values owned JOIN public.values stored USING (namespace_id, id) WHERE owned.constraint_id = pg_temp.u('b8', 9351)$$,
  $$VALUES (pg_temp.u('d2', 1), pg_temp.u('cb', 9321))$$, 'T611 a fixed asset model of a constraint is a value of its template with its owner row');
SELECT lives_ok($$
  SELECT pg_temp.weighed(9301, 9301, 9331, 20, 1), pg_temp.weighed(9302, 9301, 9332, 20, 48), pg_temp.weighed(9303, 9301, 9331, 20, 23);
  SELECT pg_temp.irradiated(9311, 9302, 65, 5), pg_temp.irradiated(9312, 9302, 50, 3), pg_temp.irradiated(9313, 9303, 50, 5), pg_temp.irradiated(9314, 9303, 60, 3), pg_temp.irradiated(9315, 9304, NULL, 3), pg_temp.irradiated(9316, 9308, 80, 3);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9320), pg_temp.u('cb', 9303), 'in_progress', NULL, NULL), pg_temp.takes(93201, 9320, 9321, 9305);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'samples are weighed and irradiated earlier');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.over_value(9401, 9311, 9301, 9303, 9301), 'clean', 'T357 a mass bound from a weighing meets the requirement');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9402), pg_temp.u('cb', 9311), 'in_progress', NULL, NULL), pg_temp.record(94021, 9402, 93111, 1, '{"float_value":20}')$$, 'a mass is typed by hand');
SELECT is(pg_temp.judged(9402), 'flagged', 'T357 T370 T476 a mass typed by hand has no origin, and the server flags the run');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('cc', 9402)), 'completed', 'T476 the flagged run stays completed');
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 9403), pg_temp.u('cb', 9302), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9404), pg_temp.u('cb', 9301), 'in_progress', pg_temp.u('cc', 9403), pg_temp.u('b3', 9311));
  SELECT pg_temp.record(94041, 9404, 9303, 1, '{"float_value":30}'), pg_temp.complete(9404), pg_temp.complete(9403)$$, 'a run weighs through a call');
SELECT is(pg_temp.over_value(9405, 9311, 9404, 9303, 9301), 'clean', 'T357 T375 a mass bound from the called weighing meets the requirement');
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', 9414), pg_temp.u('cb', 9307), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9415), pg_temp.u('cb', 9301), 'in_progress', pg_temp.u('cc', 9414), pg_temp.u('b3', 9371));
  SELECT pg_temp.record(94151, 9415, 9303, 1, '{"float_value":30}'), pg_temp.complete(9415), pg_temp.complete(9414)$$, 'a run of another template weighs through the same call');
SELECT is(pg_temp.over_value(9416, 9311, 9415, 9303, 9301), 'clean', 'T375 a mass weighed under a second calling template meets the same requirement');
SELECT is(pg_temp.over_value(9406, 9312, 9303, 9303, 9301), 'clean', 'T343 T362 a weighing of the last day is recent enough');
SELECT is(pg_temp.over_value(9407, 9312, 9302, 9303, 9301), 'flagged', 'T362 a weighing two days before the start is too old');
SELECT is(pg_temp.over_value(9408, 9313, 9301, 9303, 9301), 'clean', 'T357 the balance of the weighing is of the required model');
SELECT is(pg_temp.over_value(9409, 9314, 9301, 9303, 9301), 'clean', 'T357 the weighing used the given balance');
SELECT is(pg_temp.over_value(9410, 9314, 9302, 9303, 9301), 'flagged', 'T357 the weighing used another balance');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 9315), 'in_progress', NULL, NULL), pg_temp.takes(10 * number + 2, number, 93152, sample) FROM (VALUES (9411, 9301), (9412, 9302)) held(number, sample);
  SELECT pg_temp.insert_row('procedure_bound_values', pg_temp.entity(pg_temp.u('e6', number)) || pg_temp.key('procedure', pg_temp.u('cc', number)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9315))
    || pg_temp.key('variable', pg_temp.u('b1', 93151)) || pg_temp.key('source_procedure', pg_temp.u('cc', 9301)) || pg_temp.key('source_procedure_template', pg_temp.u('cb', 9301))
    || pg_temp.key('source_variable', pg_temp.u('b1', 9303)) || jsonb_build_object('bound_by_id', '10000000-0000-7000-8000-000000000001', 'bound_at', now())) FROM generate_series(9411, 9412) number$$, 'two runs name the sample of their mass');
SELECT is(pg_temp.judged(9411), 'clean', 'T479 the mass was weighed on the sample of the run');
SELECT is(pg_temp.judged(9412), 'flagged', 'T479 the mass was weighed on another sample');
SELECT is(pg_temp.over_asset(9421, 9321, 9302), 'clean', 'T339 T367 an irradiated sample meets the requirement');
SELECT is(pg_temp.over_asset(9422, 9321, 9306), 'flagged', 'T339 T367 a sample never irradiated misses it');
SELECT is(pg_temp.over_asset(9423, 9321, 9305), 'flagged', 'T367 an irradiation under way is no history');
SELECT is(pg_temp.over_asset(9424, 9322, 9303), 'clean', 'T361 T367 the last irradiation was hot enough');
SELECT is(pg_temp.over_asset(9425, 9322, 9302), 'flagged', 'T367 a hot irradiation before a cool one does not count');
SELECT is(pg_temp.over_asset(9426, 9322, 9304), 'flagged', 'T361 a temperature nobody recorded is not shown to be hot enough');
SELECT is(pg_temp.over_asset(9427, 9323, 9302), 'clean', 'T361 the last irradiation was cool enough');
SELECT is(pg_temp.over_asset(9428, 9324, 9303), 'clean', 'T361 the last irradiation had the set temperature');
SELECT is(pg_temp.over_asset(9429, 9324, 9302), 'flagged', 'T361 the last irradiation had another temperature');
SELECT is(pg_temp.over_asset(9434, 9328, 9303), 'clean', 'T344 the last irradiation meets both conditions');
SELECT is(pg_temp.over_asset(9435, 9328, 9302), 'flagged', 'T344 an irradiation under the lower limit meets the upper one alone');
SELECT is(pg_temp.over_asset(9436, 9328, 9308), 'flagged', 'T344 an irradiation over the upper limit meets the lower one alone');
SELECT is(pg_temp.over_asset(9430, 9325, 9306), 'clean', 'T368 a sample never irradiated is admitted');
SELECT is(pg_temp.over_asset(9431, 9325, 9302), 'flagged', 'T368 an irradiated sample is not');
SELECT is(pg_temp.over_asset(9432, 9327, 9302), 'flagged', 'T368 a hot irradiation counts though a cool one followed');
SELECT is(pg_temp.over_asset(9433, 9327, 9304), 'clean', 'T368 an irradiation not shown to be hot does not match');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 9305), 'in_progress', NULL, NULL), pg_temp.takes(10 * number + 1, number, 9341, source), pg_temp.takes(10 * number + 2, number, 9342, product), pg_temp.ended_before(number, 2)
    FROM (VALUES (9441, 9302, 9311), (9442, 9311, 9312)) extracted(number, source, product);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'an extract is made from an irradiated sample, and another from the extract');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9445), pg_temp.u('cb', 9305), 'in_progress', NULL, NULL), pg_temp.takes(94451, 9445, 9341, 9306), pg_temp.takes(94452, 9445, 9342, 9310), pg_temp.takes(94453, 9445, 9343, 9302), pg_temp.ended_before(9445, 2);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'an extract is made from a sample never irradiated, held in an irradiated tube');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.over_asset(9446, 9326, 9310), 'clean', 'T445 the irradiation of an instrument counts for no product');
SELECT is(pg_temp.over_asset(9443, 9326, 9312), 'flagged', 'T374 T445 the extract of an extract counts its irradiated source');
SELECT is(pg_temp.over_asset(9444, 9325, 9312), 'clean', 'T374 a requirement on the extract alone leaves its source out');
-- The reason, before or after the run completes, and the flag no client writes.
GRANT EXECUTE ON FUNCTION pg_temp.entity(UUID), pg_temp.key(TEXT, UUID), pg_temp.insert_row(REGCLASS, JSONB) TO authenticated;
CREATE FUNCTION pg_temp.explain_origin(run INTEGER, template INTEGER, explanation TEXT DEFAULT 'The label was checked by hand.') RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', run)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('requirement', pg_temp.u('b9', template))
    || pg_temp.key('requirement_template', pg_temp.u('cb', template)) || jsonb_build_object('reason', explanation));
  RESET ROLE;
END
$$;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9451), pg_temp.u('cb', 9311), 'in_progress', NULL, NULL), pg_temp.record(94511, 9451, 93111, 1, '{"float_value":20}'), pg_temp.explain_origin(9451, 9311)$$, 'T370 a typed mass is explained');
SELECT is(pg_temp.judged(9451), 'clean', 'T370 a reason admits the run without a flag');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9452), pg_temp.u('cb', 9316), 'in_progress', NULL, NULL), pg_temp.record(94521, 9452, 93161, 1, '{"float_value":20}')$$, 'a guided run types its mass');
SELECT is(pg_temp.judged(9452), 'clean', 'T371 a missed guideline is not flagged');
SELECT results_eq($$SELECT requirement_id, range_enforcement_id FROM origin_misses('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9452))$$, $$VALUES (pg_temp.u('b9', 9316), 'guideline')$$, 'T371 the missed guideline is read from the rows');
SELECT lives_ok($$SELECT pg_temp.explain_origin(9402, 9311); SET CONSTRAINTS ALL IMMEDIATE$$, 'T478 the completed run takes the reason of its flag');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(94022, 9402, 93112, 1, '{"float_value":21}')$$, '23514', 'Closed frame does not accept this variable', 'T478 a completed run takes no value');
SELECT throws_like($$SELECT pg_temp.explain_origin(9412, 9311)$$, '%row-level security policy for table "procedure_origin_deviations"', 'T370 refuses a reason for a requirement of another template');
SELECT throws_like($$SELECT pg_temp.explain_origin(9412, 9315, NULL)$$, '%row-level security policy for table "procedure_origin_deviations"', 'T370 refuses a deviation without a reason');
SET ROLE authenticated;
SELECT throws_ok($$INSERT INTO procedure_origin_flags SELECT * FROM procedure_origin_flags$$, '42501', 'permission denied for table procedure_origin_flags', 'T476 refuses a flag written by a client');
SELECT throws_ok($$SELECT authz.flag_origin_miss('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9401), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 9311), '30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 9311), NULL)$$,
  '42501', 'Origin flags are written by the server', 'T476 refuses a flag asked for by a client');
RESET ROLE;
SELECT lives_ok($$SELECT pg_temp.irradiated(9461, 9306, 50, 4); SET CONSTRAINTS ALL IMMEDIATE$$, 'an earlier irradiation is uploaded late');
SET CONSTRAINTS ALL DEFERRED;
SELECT is_empty($$SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9430)$$, 'T477 the run judged clean stays without a flag');
SELECT is((SELECT count(*) FROM origin_misses('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9430))), 1::BIGINT, 'T477 though it would be judged otherwise now');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9462), pg_temp.u('cb', 9303), 'in_progress', NULL, NULL), pg_temp.takes(94621, 9462, 9321, 9307); SET LOCAL ROLE authenticated; UPDATE procedures SET status_id = 'completed', ended_at = now() + interval '1 minute' WHERE id = pg_temp.u('cc', 9462); RESET ROLE$$, 'a sample is irradiated after the run');
SELECT is(pg_temp.over_asset(9463, 9325, 9307), 'clean', 'T368 an irradiation that ended after the run is no history of it');
-- The call passes the weighed mass, which the performer may type over.
SELECT lives_ok($$
  SELECT pg_temp.holds_number(93061, 9306, 'mass', 'local', 'mg'), pg_temp.holds_asset(93062, 9306, 'first tube', 'local', 'input'), pg_temp.holds_asset(93063, 9306, 'second tube', 'local', 'input');
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9361), pg_temp.u('cb', 9306), pg_temp.u('cb', 9301), 'weigh', 0), pg_temp.new_step(pg_temp.u('b3', 9362), pg_temp.u('cb', 9306), pg_temp.u('cb', 9315), 'moisture', 1);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9361), pg_temp.u('b3', 9362));
  RESET ROLE;
  SELECT pg_temp.bind(9361, 9361, 9303, 93061), pg_temp.bind(9362, 9361, 9301, 93062), pg_temp.bind(9363, 9362, 93151, 93061), pg_temp.bind(9364, 9362, 93152, 93063);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9306);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T479 a protocol passing two tubes is published');
SET CONSTRAINTS ALL DEFERRED;
CREATE FUNCTION pg_temp.prepared(run INTEGER, second INTEGER, typed DOUBLE PRECISION) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 9306), 'in_progress', NULL, NULL);
  PERFORM pg_temp.takes(10 * run + 1, run, 93062, 9313), pg_temp.takes(10 * run + 2, run, 93063, second);
  PERFORM pg_temp.start_run(pg_temp.u('cc', run + 1), pg_temp.u('cb', 9301), 'in_progress', pg_temp.u('cc', run), pg_temp.u('b3', 9361));
  PERFORM pg_temp.takes(10 * run + 3, run + 1, 9301, 9313), pg_temp.record(10 * run + 4, run + 1, 9303, 1, '{"float_value":41}');
  PERFORM pg_temp.complete(run + 1);
  PERFORM pg_temp.start_run(pg_temp.u('cc', run + 2), pg_temp.u('cb', 9315), 'in_progress', pg_temp.u('cc', run), pg_temp.u('b3', 9362));
  PERFORM pg_temp.takes(10 * run + 5, run + 2, 93152, second), pg_temp.record(10 * run + 6, run + 2, 93151, 1, jsonb_build_object('float_value', typed));
  RETURN pg_temp.judged(run + 2);
END
$$;
SELECT is(pg_temp.prepared(9471, 9313, 41), 'clean', 'T475 T479 the passed mass was weighed on the one tube');
SELECT is(pg_temp.prepared(9474, 9313, 43), 'flagged', 'T475 a mass typed over the passed one loses its origin');
SELECT is(pg_temp.prepared(9477, 9314, 41), 'flagged', 'T479 the two tubes differ');
-- A later version of the treatment, naming its variables alike.
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.create_ownable(pg_temp.u('cb', 9304));
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, version, previous_version_namespace_id, previous_version_id,
      previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    SELECT namespace_id, pg_temp.u('cb', 9304), organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, 2, namespace_id, id, 1, namespace_id, id, namespace_id, pg_temp.u('cb', 9304)
      FROM procedure_templates WHERE id = pg_temp.u('cb', 9303);
  RESET ROLE;
  SELECT pg_temp.holds_asset(9331, 9304, 'irradiated', 'input', 'input'), pg_temp.holds_number(9332, 9304, 'temperature', 'output', 'Cel');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9304);
  SELECT pg_temp.irradiated(9481, 9315, 70, 2, 9304);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a sample is irradiated by a later version');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.over_asset(9482, 9322, 9315), 'clean', 'T361 a run of a later version is an origin, its variables read by name');
-- A colleague who writes the culture and does not read the irradiation of its sample.
SAVEPOINT hidden_run;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000003', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
SELECT lives_ok($$SELECT pg_temp.irradiated(9492, 9316, 65, 5);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9491), pg_temp.u('cb', 9325), 'in_progress', NULL, NULL), pg_temp.takes(94911, 9491, 93251, 9316);
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  UPDATE resources SET parent_id = '50000000-0000-7000-8000-000000000003' WHERE id = pg_temp.u('cc', 9492);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a sample irradiated in another project is cultured');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', granted.id, granted.kind, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', granted.role
    FROM (VALUES (pg_temp.u('cc', 9491), 'ownable'::authz.resource_kind, 'writer'::authz.role), ('50000000-0000-7000-8000-000000000001', 'project', 'writer'), (pg_temp.u('cb', 9325), 'ownable', 'reader'), (pg_temp.u('cb', 9303), 'ownable', 'reader'),
      (pg_temp.u('da', 9316), 'ownable', 'reader')) granted(id, kind, role);
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-000000000002' WHERE id = pg_temp.u('cc', 9491);
RESET ROLE;
SAVEPOINT unread;
SELECT is(pg_temp.judged(9491), 'clean', 'T373 T396 a hidden irradiation changes no answer');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT pg_temp.start_run(pg_temp.u('cc', 9493), pg_temp.u('cb', 9325), 'in_progress', NULL, NULL), pg_temp.takes(94931, 9493, 93251, 9318);
SELECT is(pg_temp.judged(9493), 'clean', 'T396 a sample nobody irradiated gets the answer of the hidden irradiation');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
ROLLBACK TO unread;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9492), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT is(pg_temp.judged(9491), 'flagged', 'T373 T396 the irradiation counts for a colleague who reads it');
ROLLBACK TO hidden_run;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
-- Who records an infarct size without reading the group its animal was allocated to.
SAVEPOINT blinding;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9381, 'allocate to group'), (9382, 'measure infarct size'), (9383, 'measure infarct size, guided'), (9384, 'measure a section')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.holds_asset(93811, 9381, 'animal', 'input', 'input'), pg_temp.holds_number(93812, 9381, 'group', 'output', 'mg');
  SELECT pg_temp.holds_asset(10 * number + 1, number, 'measured', 'input', 'input'), pg_temp.holds_number(10 * number + 2, number, 'size', 'output', 'mg'), pg_temp.holds_number(10 * number + 3, number, 'area', 'output', 'mg') FROM generate_series(9382, 9384) number;
  SELECT pg_temp.variable(93824, 9382, 'tare', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","quantity_kind_id":"mass","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.insert_row('procedure_template_property_variables', pg_temp.key('variable', declared.id) || pg_temp.key('resource', declared.owner_id) || pg_temp.key('organization', declared.organization_id)
    || pg_temp.key('asset_variable', pg_temp.u('b1', 93821)) || pg_temp.key('property_model', property.owner_id) || pg_temp.key('property', property.id)
    || jsonb_build_object('value_kind_id', 'number', 'unit_text', declared.unit_text, 'asset_variable_kind_id', 'asset', 'writes', true))
    FROM value_declarations declared, value_declarations property WHERE declared.id = pg_temp.u('b1', 93824) AND property.id = pg_temp.u('b6', 2);
  SELECT pg_temp.requires(9382, 93821, 93811, '{"presence_id":"hidden"}' || pg_temp.key('hidden_variable', pg_temp.u('b1', 93812))),
    pg_temp.requires(9383, 93831, 93811, '{"presence_id":"hidden","range_enforcement_id":"guideline"}' || pg_temp.key('hidden_variable', pg_temp.u('b1', 93812))),
    pg_temp.requires(9384, 93841, 93811, '{"presence_id":"hidden","through_sources":true}' || pg_temp.key('hidden_variable', pg_temp.u('b1', 93812)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (SELECT pg_temp.u('cb', number) FROM generate_series(9381, 9384) number);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'templates hiding a group are published');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000003', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
-- Allocations of the animal 9318 and of 9319, whose group nobody recorded, out of the reach of the colleague, and measurements of the animal and of its section 9317.
SELECT lives_ok($$
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 9381), 'in_progress', NULL, NULL), pg_temp.takes(10 * number + 1, number, 93811, animal) FROM (VALUES (9501, 9318), (9502, 9319)) allocated(number, animal);
  SELECT pg_temp.record(95012, 9501, 93812, 1, '{"float_value":1}'), pg_temp.ended_before(9501, 5), pg_temp.ended_before(9502, 5);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9503), pg_temp.u('cb', 9305), 'in_progress', NULL, NULL), pg_temp.takes(95031, 9503, 9341, 9318), pg_temp.takes(95032, 9503, 9342, 9317), pg_temp.ended_before(9503, 2);
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', template), 'in_progress', NULL, NULL)
    FROM (VALUES (9511, 9382), (9512, 9383), (9513, 9384), (9514, 9382), (9515, 9382), (9516, 9382), (9517, 9382), (9518, 9382)) measured(number, template);
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  UPDATE resources SET parent_id = '50000000-0000-7000-8000-000000000003' WHERE id = pg_temp.u('cc', 9501);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'two animals are allocated and measurements begin');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', granted.id, granted.kind, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', granted.role
    FROM (SELECT '50000000-0000-7000-8000-000000000001'::UUID, 'project'::authz.resource_kind, 'writer'::authz.role
      UNION ALL SELECT pg_temp.u('cc', number), 'ownable', 'writer' FROM generate_series(9511, 9518) number
      UNION ALL SELECT pg_temp.u('cc', 9503), 'ownable', 'reader'
      UNION ALL SELECT pg_temp.u('cb', number), 'ownable', 'reader' FROM (VALUES (9305), (9381), (9382), (9383), (9384)) template(number)
      UNION ALL SELECT pg_temp.u('da', number), 'ownable', 'reader' FROM generate_series(9317, 9319) number) granted(id, kind, role);
-- Records as `person`, whose rights judge the blinding, the asset a run measures or a size.
GRANT EXECUTE ON FUNCTION pg_temp.value(UUID, UUID, UUID, TEXT, JSONB) TO authenticated;
CREATE FUNCTION pg_temp.measures(person INTEGER, value INTEGER, run INTEGER, variable INTEGER, payload JSONB) RETURNS BIGINT LANGUAGE plpgsql AS $$
DECLARE
  recorder UUID := ('10000000-0000-7000-8000-00000000000' || person)::UUID;
BEGIN
  PERFORM pg_temp.act(recorder::TEXT);
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.value(pg_temp.u('a1', value), pg_temp.u('b1', variable), pg_temp.u('cc', run), 'procedure_values', payload || jsonb_build_object('namespace_id', authz.caller_namespace()));
  PERFORM pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', value)) || pg_temp.key('procedure', executed.id) || pg_temp.key('procedure_template', executed.procedure_template_id) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', 1, 'recorded_by_id', recorder, 'recorded_at', now())) FROM procedures executed WHERE executed.id = pg_temp.u('cc', run);
  SET CONSTRAINTS ALL IMMEDIATE;
  RESET ROLE;
  SET CONSTRAINTS ALL DEFERRED;
  PERFORM pg_temp.act('10000000-0000-7000-8000-000000000001');
  RETURN (SELECT count(*) FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', run) AND person_id = recorder);
END
$$;
CREATE FUNCTION pg_temp.held(asset INTEGER) RETURNS JSONB LANGUAGE sql AS $$
  SELECT pg_temp.key('bound_asset_model', held.model_id) || pg_temp.key('bound_asset', held.id) FROM assets held WHERE held.id = pg_temp.u('da', asset)
$$;
CREATE FUNCTION pg_temp.answers(person INTEGER, run INTEGER, template INTEGER, explanation TEXT) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.act('10000000-0000-7000-8000-00000000000' || person);
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_origin_deviations', pg_temp.entity(pg_temp.u('e7', 10 * run + person)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('requirement', pg_temp.u('b9', template))
    || pg_temp.key('requirement_template', pg_temp.u('cb', template)) || jsonb_build_object('namespace_id', authz.caller_namespace(), 'person_id', '10000000-0000-7000-8000-00000000000' || person, 'reason', explanation));
  RESET ROLE;
  PERFORM pg_temp.act('10000000-0000-7000-8000-000000000001');
END
$$;
CREATE FUNCTION pg_temp.closes(person INTEGER, run INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.act('10000000-0000-7000-8000-00000000000' || person);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET performed_by_id = ('10000000-0000-7000-8000-00000000000' || person)::UUID, status_id = 'completed', ended_at = now() WHERE id = pg_temp.u('cc', run);
  SET CONSTRAINTS ALL IMMEDIATE;
  RESET ROLE;
  SET CONSTRAINTS ALL DEFERRED;
  PERFORM pg_temp.act('10000000-0000-7000-8000-000000000001');
END
$$;
SELECT is(pg_temp.measures(2, 95111, 9511, 93821, pg_temp.held(9318)), 0::BIGINT, 'T500 a colleague who reads no allocation names the animal blind');
SELECT is(pg_temp.measures(2, 95112, 9511, 93822, '{"float_value":12}'), 0::BIGINT, 'T500 and records its infarct blind');
SELECT is_empty($$SELECT 1 FROM procedure_origin_deviations WHERE procedure_id = pg_temp.u('cc', 9511)$$, 'T500 T630 writes no row');
SAVEPOINT completed_blind;
SELECT lives_ok('SELECT pg_temp.closes(1, 9511)', 'T502 whoever reads the group completes the run without recording');
SELECT is_empty($$SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9511)$$, 'T502 and is not named');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9501), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT is_empty($$SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9511)$$, 'T504 the run stays blind once the study is unblinded');
ROLLBACK TO completed_blind;
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.measures(1, 95113, 9511, 93823, '{"float_value":3}'), 1::BIGINT, 'T626 the server names a recorder who reads the group, and keeps the value');
SELECT throws_ok('SELECT pg_temp.closes(2, 9511)', '23514', 'Strict blinding requirement needs a reason', 'T629 the open run waits for the reason of the flag');
RESET ROLE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT throws_like($$SELECT pg_temp.answers(1, 9511, 9382, NULL); SELECT pg_temp.closes(2, 9511)$$, 'Strict blinding requirement needs a reason', 'T629 a row without a reason does not suffice');
RESET ROLE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT lives_ok($$SELECT pg_temp.answers(1, 9511, 9382, 'I allocated the animals.'); SELECT pg_temp.closes(2, 9511)$$, 'T629 the reason of the recorder admits the run');
SELECT is(pg_temp.measures(1, 95121, 9512, 93831, pg_temp.held(9318)), 1::BIGINT, 'T501 T626 a guideline names the recorder as well');
SELECT is(pg_temp.measures(1, 95122, 9512, 93832, '{"float_value":12}'), 1::BIGINT, 'T627 a second value adds no second flag');
SELECT lives_ok('SELECT pg_temp.closes(1, 9512)', 'T630 a guideline completes with its flag alone');
SELECT is((SELECT string_agg(stored.float_value::TEXT, ' ' ORDER BY stored.id) FROM public.values stored WHERE stored.id IN (pg_temp.u('a1', 95113), pg_temp.u('a1', 95122))), '3 12', 'T626 keeps the values of the recorder it names, strict and guided');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9519), pg_temp.u('cb', 9383), 'in_progress', NULL, NULL), pg_temp.start_run(pg_temp.u('cc', 9520), pg_temp.u('cb', 9382), 'in_progress', NULL, NULL); SET CONSTRAINTS ALL IMMEDIATE$$, 'two more measurements begin');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok('SELECT pg_temp.answers(1, 9519, 9383, NULL)', 'T501 the device writes the row of a recorder who reads the group, without a reason');
SELECT is(pg_temp.measures(1, 95191, 9519, 93831, pg_temp.held(9318)) + pg_temp.measures(1, 95192, 9519, 93832, '{"float_value":12}'), 0::BIGINT, 'T501 records the animal and its infarct under the guideline without a flag');
SELECT results_eq($$SELECT person_id, reason FROM procedure_origin_deviations WHERE procedure_id = pg_temp.u('cc', 9519)$$, $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID, NULL::TEXT)$$, 'T501 holds one row of the recorder for both values');
SELECT lives_ok('SELECT pg_temp.closes(1, 9519)', 'T501 completes under the guideline without a reason');
SELECT is(pg_temp.measures(2, 95201, 9520, 93821, pg_temp.held(9318)), 0::BIGINT, 'a colleague names the animal blind');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.value(pg_temp.u('a1', 95202), pg_temp.u('b1', 93822), pg_temp.u('cc', 9520), 'procedure_values', '{"float_value":12}');
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 95202)) || pg_temp.key('procedure', pg_temp.u('cc', 9520)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9382)) || pg_temp.key('variable', pg_temp.u('b1', 93822)) || '{"version":1,"recorded_by_id":"10000000-0000-7000-8000-000000000001"}');
  UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = pg_temp.u('cc', 9520);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T629 takes an infarct and the completion of its run in one upload from a recorder who reads the group');
RESET ROLE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT flag.person_id, run.status_id::TEXT FROM procedure_origin_flags flag JOIN procedures run ON run.id = flag.procedure_id WHERE flag.procedure_id = pg_temp.u('cc', 9520)$$, $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID, 'completed')$$, 'T629 flags the recorder and keeps the run completed');
SELECT lives_ok($$SELECT pg_temp.answers(1, 9520, 9382, 'I allocated the animals.'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T629 takes the reason at the next sync');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT status_id::TEXT FROM procedures WHERE id = pg_temp.u('cc', 9520)), 'completed', 'T629 keeps the run completed beside the reason');
-- A session measures at a dose its caller fixes, and computes whether the dose is high.
SELECT lives_ok($$
  INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id) VALUES ('is_high', 'boolean', 'derived', 'Is high', 'Tells a high dose.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', pg_temp.u('c5', 9386));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9386), 'measure at a dose'), pg_temp.new_template(pg_temp.u('cb', 9387), 'measure at six');
  RESET ROLE;
  SELECT pg_temp.holds_asset(93861, 9386, 'measured', 'input', 'input'), pg_temp.holds_number(93862, 9386, 'size', 'output', 'mg'), pg_temp.holds_number(93863, 9386, 'dose', 'input', 'mg'), pg_temp.holds_asset(93871, 9387, 'measured', 'input', 'input');
  SELECT pg_temp.variable(93864, 9386, 'high', 'local', '{"value_kind_id":"boolean","storage_id":"boolean","nullable":true}');
  SELECT pg_temp.insert_row('procedure_template_derived_variables', pg_temp.key('variable', pg_temp.u('b1', 93864)) || pg_temp.key('resource', pg_temp.u('cb', 9386)) || pg_temp.key('organization', '20000000-0000-7000-8000-000000000001') || '{"catalog_function_id":"is_high","result_kind_id":"boolean"}');
  SELECT pg_temp.requires(9386, 93861, 93811, '{"presence_id":"hidden"}' || pg_temp.key('hidden_variable', pg_temp.u('b1', 93812)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9386);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9387), pg_temp.u('cb', 9387), pg_temp.u('cb', 9386), 'measure', 0);
  RESET ROLE;
  SELECT pg_temp.bind(9387, 9387, 93861, 93871), pg_temp.value(pg_temp.u('a1', 93870), pg_temp.u('b1', 93863), pg_temp.u('cb', 9387), 'procedure_template_argument_values', '{"float_value":6}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 93870)) || pg_temp.key('parent_template', pg_temp.u('cb', 9387)) || pg_temp.key('step', pg_temp.u('b3', 9387)) || pg_temp.key('child_template', pg_temp.u('cb', 9386)) || pg_temp.key('child_variable', pg_temp.u('b1', 93863)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9387);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9521), pg_temp.u('cb', 9387), 'in_progress', NULL, NULL), pg_temp.start_run(pg_temp.u('cc', 9522), pg_temp.u('cb', 9386), 'in_progress', pg_temp.u('cc', 9521), pg_temp.u('b3', 9387)); SET CONSTRAINTS ALL IMMEDIATE$$, 'a session calls the measurement at a fixed dose');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', number), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader' FROM generate_series(9386, 9387) number;
SELECT is(pg_temp.measures(2, 95211, 9521, 93871, pg_temp.held(9318)) + pg_temp.measures(2, 95221, 9522, 93862, '{"float_value":12}'), 0::BIGINT, 'a colleague names the animal and records its infarct blind');
SELECT lives_ok('SELECT pg_temp.closes(1, 9522)', 'T503 whoever reads the group completes the run with its fixed argument and its derived variable');
SELECT is((SELECT count(*) FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 9522) AND variable_id IN (pg_temp.u('b1', 93863), pg_temp.u('b1', 93864))), 0::BIGINT, 'T503 writes no value for either');
SELECT is((SELECT count(*) FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9522)) + (SELECT count(*) FROM procedure_origin_deviations WHERE procedure_id = pg_temp.u('cc', 9522)), 0::BIGINT, 'T503 writes no row and names nobody for either');
SELECT is(pg_temp.measures(2, 95131, 9513, 93841, pg_temp.held(9317)), 0::BIGINT, 'T506 the colleague measures the section blind');
SELECT is(pg_temp.measures(1, 95132, 9513, 93842, '{"float_value":12}'), 1::BIGINT, 'T506 a section leads to the allocation of its animal');
SELECT is(pg_temp.measures(1, 95141, 9514, 93821, pg_temp.held(9317)), 0::BIGINT, 'T506 without its sources a section has no allocation');
SELECT is(pg_temp.measures(1, 95151, 9515, 93821, pg_temp.held(9319)), 0::BIGINT, 'T500 an allocation without a group hides nothing');
SELECT is(pg_temp.measures(2, 95181, 9518, 93821, pg_temp.held(9318)), 0::BIGINT, 'the colleague names the animal of another run blind');
SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 95182), pg_temp.u('b1', 93823), pg_temp.u('cc', 9518), 'procedure_values', '{"float_value":3}');
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 95182)) || pg_temp.key('procedure', pg_temp.u('cc', 9518)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9382))
    || pg_temp.key('variable', pg_temp.u('b1', 93823)) || pg_temp.key('recorded_by_installation', pg_temp.u('f2', 1)) || '{"version":1}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T503 an installation records an area');
SET CONSTRAINTS ALL DEFERRED;
SELECT is_empty($$SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9518)$$, 'T503 a value no person records names nobody');
CREATE FUNCTION pg_temp.tares(number INTEGER, value_version INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b6', 2), pg_temp.u('da', 9318), 'asset_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('asset_property_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('asset', pg_temp.u('da', 9318)) || pg_temp.key('declaration', pg_temp.u('b6', 2)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1))
    || pg_temp.key('writing_procedure', pg_temp.u('cc', 9518)) || pg_temp.key('writing_procedure_template', pg_temp.u('cb', 9382)) || pg_temp.key('writing_variable', pg_temp.u('b1', 93824)) || jsonb_build_object('holds_from', now(), 'version', value_version))
$$;
GRANT EXECUTE ON FUNCTION pg_temp.tares(INTEGER, INTEGER) TO authenticated;
SELECT lives_ok('SELECT pg_temp.tares(95183, 1); SET CONSTRAINTS ALL IMMEDIATE', 'T503 a session without a person writes the tare of the animal');
SET CONSTRAINTS ALL DEFERRED;
SELECT is_empty($$SELECT 1 FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9518)$$, 'T503 and names nobody');
SELECT lives_ok('SET LOCAL ROLE authenticated; SELECT pg_temp.tares(95184, 2); SET CONSTRAINTS ALL IMMEDIATE', 'the person who reads the group writes the tare again');
RESET ROLE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT person_id FROM procedure_origin_flags WHERE procedure_id = pg_temp.u('cc', 9518)$$, $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID)$$, 'T626 T628 a property written by a run names its recorder as well');
-- The rows of a device come with the values, so the server has nothing to add.
SELECT lives_ok($$SELECT pg_temp.answers(1, 9516, 9382, NULL), pg_temp.answers(2, 9516, 9382, 'The label showed the group.')$$, 'T501 T505 two recorders each answer for themselves');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9501), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT is(pg_temp.measures(1, 95161, 9516, 93821, pg_temp.held(9318)), 0::BIGINT, 'T627 a recorder who answered gets no flag');
SELECT is(pg_temp.measures(2, 95162, 9516, 93822, '{"float_value":12}'), 0::BIGINT, 'T627 neither does the other');
SELECT is(pg_temp.measures(2, 95171, 9517, 93821, pg_temp.held(9318)), 1::BIGINT, 'T631 access given before the upload is read at the upload');
SELECT throws_ok('SELECT pg_temp.closes(2, 9516)', '23514', 'Strict blinding requirement needs a reason', 'T501 the run waits for the reason of its first recorder');
RESET ROLE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
UPDATE procedure_origin_deviations SET reason = 'Not mine.' WHERE procedure_id = pg_temp.u('cc', 9516);
RESET ROLE;
SELECT results_eq($$SELECT person_id, reason FROM procedure_origin_deviations WHERE procedure_id = pg_temp.u('cc', 9516) ORDER BY person_id$$,
  $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID, NULL::TEXT), ('10000000-0000-7000-8000-000000000002', 'The label showed the group.')$$, 'T501 T505 nobody writes the reason of another, and a reason is written once');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET LOCAL ROLE authenticated;
UPDATE procedure_origin_deviations SET reason = 'I allocated the animals.' WHERE procedure_id = pg_temp.u('cc', 9516);
RESET ROLE;
SELECT lives_ok('SELECT pg_temp.closes(2, 9516)', 'T501 the run completes once every recorder gave a reason');
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_origin_deviations', to_jsonb(stored) || '{"id":"e7000000-0000-7000-8000-0000000fffff"}') FROM procedure_origin_deviations stored WHERE procedure_id = pg_temp.u('cc', 9516) AND person_id = '10000000-0000-7000-8000-000000000001'$$,
  '%constraint "procedure_origin_deviations_procedure_requirement_person_key"%', 'T505 refuses a second row of one person');
SELECT throws_like($$SELECT pg_temp.answers(1, 9401, 9311, 'Not hidden.')$$, '%row-level security policy for table "procedure_origin_deviations"', 'T628 a person answers for a hidden requirement alone');
RESET ROLE;
SELECT throws_like($$SELECT pg_temp.explain_origin(9517, 9382)$$, '%row-level security policy for table "procedure_origin_deviations"', 'T628 a hidden requirement is answered by a person');
RESET ROLE;
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_origin_flags', to_jsonb(stored) || '{"id":"e7000000-0000-7000-8000-0000000ffffe"}') FROM procedure_origin_flags stored WHERE procedure_id = pg_temp.u('cc', 9517)$$,
  '%constraint "procedure_origin_flags_procedure_requirement_person_key"%', 'T627 refuses a second flag of one person');
SELECT throws_like($$UPDATE procedure_origin_flags SET person_id = NULL WHERE procedure_id = pg_temp.u('cc', 9517)$$, '%constraint "procedure_origin_flags_person_hidden"%', 'T628 refuses a hidden flag without a person');
SELECT throws_like($$UPDATE procedure_origin_flags SET person_id = '10000000-0000-7000-8000-000000000001' WHERE procedure_id = pg_temp.u('cc', 9402)$$, '%constraint "procedure_origin_flags_person_hidden"%', 'T628 refuses a person on another flag');
ROLLBACK TO blinding;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
-- The constraints of a template, judged when its run completes.
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SAVEPOINT constraints;
-- Requires of `template` that `function_id` holds over its variable `subject` and `compared`, another variable or a fixed value.
CREATE FUNCTION pg_temp.constrains(template INTEGER, function_id TEXT, subject INTEGER, compared INTEGER DEFAULT NULL, fixed JSONB DEFAULT NULL) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  shared JSONB := pg_temp.key('procedure_template', pg_temp.u('cb', template)) || pg_temp.key('constraint', pg_temp.u('b5', template));
BEGIN
  PERFORM pg_temp.insert_row('procedure_template_constraints', pg_temp.entity(pg_temp.u('b5', template)) || pg_temp.key('procedure_template', pg_temp.u('cb', template)) || jsonb_build_object('catalog_function_id', function_id));
  PERFORM pg_temp.insert_row('procedure_template_constraint_arguments', pg_temp.entity(pg_temp.u('b5', 10 * template + 1)) || shared || pg_temp.key('variable', pg_temp.u('b1', subject)) || '{"position":1,"fixed":false}');
  PERFORM pg_temp.insert_row('procedure_template_constraint_arguments', pg_temp.entity(pg_temp.u('b5', 10 * template + 2)) || shared
    || CASE WHEN compared IS NOT NULL THEN pg_temp.key('variable', pg_temp.u('b1', compared)) ELSE '{}' END || jsonb_build_object('position', 2, 'fixed', compared IS NULL));
  IF compared IS NULL THEN
    PERFORM pg_temp.value(pg_temp.u('a1', 10 * template), bound.id, pg_temp.u('cb', template), 'procedure_template_constraint_argument_values', fixed),
        pg_temp.insert_row('procedure_template_constraint_argument_values', pg_temp.entity(pg_temp.u('a1', 10 * template)) || shared
          || jsonb_build_object('declaration_owner_namespace_id', bound.owner_namespace_id, 'declaration_owner_id', bound.owner_id, 'declaration_namespace_id', bound.namespace_id, 'declaration_id', bound.id,
            'catalog_function_id', function_id, 'position', 2))
      FROM catalog_function_parameters bound WHERE bound.catalog_function_id = function_id AND bound.position = 2;
  END IF;
END
$$;
-- A transfer of `volume` into `destination`, completed.
CREATE FUNCTION pg_temp.transfers(run INTEGER, destination INTEGER, volume DOUBLE PRECISION) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 9902), 'in_progress', NULL, NULL);
  PERFORM pg_temp.takes(10 * run + 1, run, 99021, destination);
  PERFORM pg_temp.record(10 * run + 2, run, 99022, 1, jsonb_build_object('float_value', volume));
  RETURN pg_temp.judged(run);
END
$$;
-- The outcome of pass `pass` of `asset` in the run `caller`.
CREATE FUNCTION pg_temp.repeats(number INTEGER, caller INTEGER, asset INTEGER, pass BIGINT, outcome TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || pg_temp.key('parent_template', pg_temp.u('cb', 9904)) || pg_temp.key('step', pg_temp.u('b3', 9904))
      || pg_temp.key('for_each_value', pg_temp.u('a1', 10 * caller)) || pg_temp.key('for_each_asset', pg_temp.u('da', asset))
      || jsonb_build_object('decision_kind_id', 'loop', 'iteration', pass, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now())),
    pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || jsonb_build_object('outcome_id', outcome))
$$;
-- The sample `asset` of the collection of `caller`, filled with `filled` where its own limit is `allowed`.
CREATE FUNCTION pg_temp.fills(run INTEGER, caller INTEGER, asset INTEGER, filled DOUBLE PRECISION, allowed DOUBLE PRECISION, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 9903), 'in_progress', pg_temp.u('cc', caller), pg_temp.u('b3', 9904), pass);
  UPDATE procedures SET for_each_value_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_value_id = pg_temp.u('a1', 10 * caller),
    for_each_asset_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_asset_id = pg_temp.u('da', asset) WHERE id = pg_temp.u('cc', run);
  SELECT pg_temp.record(10 * run + 1, run, 99032, 1, jsonb_build_object('float_value', filled)), pg_temp.record(10 * run + 2, run, 99033, 1, jsonb_build_object('float_value', allowed));
  SELECT pg_temp.complete(run)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_model(pg_temp.u('d2', 9901), 'stock tube', NULL);
  SELECT pg_temp.new_model(pg_temp.u('d2', 9902), 'small stock tube', pg_temp.u('d2', 9901)), pg_temp.new_model(pg_temp.u('d2', 9904), 'amber stock tube', pg_temp.u('d2', 9901));
  RESET ROLE;
  SELECT pg_temp.declare(pg_temp.u('b6', 9901), pg_temp.u('d2', 9901), 'model_property_declarations', '{"value_kind_id":"number","storage_id":"float","unit":"mL","quantity_kind_id":"volume","minimum_float":0,"maximum_float":1}');
  SELECT pg_temp.insert_row('model_property_declarations', pg_temp.entity(pg_temp.u('b6', 9901)) || pg_temp.key('model', pg_temp.u('d2', 9901)) || '{"name":"volume"}');
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b6', 9901), pg_temp.u('d2', number), 'model_property_values', jsonb_build_object('float_value', volume)),
    pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('asset_model', pg_temp.u('d2', number)) || pg_temp.key('declaration', pg_temp.u('b6', 9901)) || pg_temp.key('declaration_model', pg_temp.u('d2', 9901)))
    FROM (VALUES (9901, 0.00005), (9902, 0.00002)) stated(number, volume);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', 9901), 'stock tube', pg_temp.u('d2', 9901)), pg_temp.new_asset(pg_temp.u('da', 9902), 'small tube', pg_temp.u('d2', 9902)), pg_temp.new_asset(pg_temp.u('da', 9904), 'amber tube', pg_temp.u('d2', 9904));
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9901, 'keep to small tubes'), (9902, 'transfer'), (9903, 'fill one tube'), (9904, 'fill the tubes')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.holds_asset(99011, 9901, 'tube', 'input', 'input', 9901), pg_temp.constrains(9901, 'descends_from', 99011, NULL, pg_temp.key('bound_asset_model', pg_temp.u('d2', 9902)));
  SELECT pg_temp.holds_asset(99021, 9902, 'destination', 'input', 'input', 9901), pg_temp.holds_number(99022, 9902, 'volume', 'input', 'mL'), pg_temp.constrains(9902, 'within_capacity', 99022, 99021);
  SELECT pg_temp.holds_asset(99031, 9903, 'tube', 'input', 'input', 9901), pg_temp.holds_number(99032, 9903, 'filled', 'output', 'mg'), pg_temp.holds_number(99033, 9903, 'allowed', 'output', 'mg');
  SELECT pg_temp.variable(99041, 9904, 'tubes', 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":1,"maximum_count":14,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 9901)));
  SELECT pg_temp.holds_number(99042, 9904, 'filled', 'output', 'mg'), pg_temp.holds_number(99043, 9904, 'allowed', 'output', 'mg'), pg_temp.constrains(9904, 'at_most', 99042, 99043);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9903);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9904), pg_temp.u('cb', 9904), pg_temp.u('cb', 9903), 'fill', 0);
  RESET ROLE;
  SELECT pg_temp.iterate(9904, 9904, 99041), pg_temp.bind(9941, 9904, 99031, 99041), pg_temp.bind(9942, 9904, 99032, 99042), pg_temp.bind(9943, 9904, 99033, 99043);
  UPDATE procedure_template_steps SET repeated = TRUE WHERE id = pg_temp.u('b3', 9904);
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9901), pg_temp.u('cb', 9902), pg_temp.u('cb', 9904));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'templates with constraints are published');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok('SELECT pg_temp.over_asset(9901, 9901, 9902)', 'T334 a run over a tube of the required model completes');
SELECT throws_ok('SELECT pg_temp.over_asset(9902, 9901, 9904)', '23514', 'Constraint descends_from of procedure template keep to small tubes does not hold', 'T334 refuses a run over a tube of an unrelated model');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok('SELECT pg_temp.transfers(9911, 9901, 0.00004)', 'T471 a transfer of 40 mL into a tube of 50 mL completes');
SELECT throws_ok('SELECT pg_temp.transfers(9912, 9901, 0.00006)', '23514', 'Constraint within_capacity of procedure template transfer does not hold', 'T471 refuses a transfer above the capacity of the destination');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok('SELECT pg_temp.transfers(9913, 9902, 0.00004)', '23514', 'Constraint within_capacity of procedure template transfer does not hold', 'T471 the capacity of the model itself stands before the one of a model above');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok('SELECT pg_temp.transfers(9914, 9904, 0.00004)', 'T471 a model without a capacity of its own takes the one of the model above');
SELECT throws_ok('SELECT pg_temp.transfers(9915, 9904, 0.00006)', '23514', 'Constraint within_capacity of procedure template transfer does not hold', 'T471 refuses a transfer above the capacity of the model above');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9916), pg_temp.u('cb', 9902), 'in_progress', NULL, NULL), pg_temp.takes(99161, 9916, 99021, 9901), pg_temp.record(99162, 9916, 99022, 1, '{"float_value":0.00006}'), pg_temp.record(99163, 9916, 99022, 2, '{"float_value":0.00004}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9916)) || pg_temp.key('procedure', pg_temp.u('cc', 9916)) || pg_temp.key('variable', pg_temp.u('b1', 99022)) || '{"version":2,"reason":"The pipette was misread.","flips_decisions":false}')$$, 'a transferred volume is typed again');
SELECT lives_ok('SELECT pg_temp.judged(9916)', 'T334 a constraint is judged on the current version of a value');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', caller), pg_temp.u('cb', 9904), 'in_progress', NULL, NULL), pg_temp.record(10 * caller, caller, 99041, 1, '{}'), pg_temp.element(10 * caller, 9901, 1), pg_temp.element(10 * caller, 9902, 2) FROM (VALUES (9921), (9922), (9931)) callers(caller);
  SELECT pg_temp.fills(9923, 9921, 9901, 10, 20), pg_temp.fills(9924, 9921, 9902, 30, 40), pg_temp.fills(9925, 9922, 9901, 10, 40), pg_temp.fills(9926, 9922, 9902, 30, 20),
    pg_temp.fills(9932, 9931, 9901, 30, 20), pg_temp.fills(9933, 9931, 9902, 30, 40), pg_temp.repeats(9931, 9931, 9901, 1, 'again'), pg_temp.fills(9934, 9931, 9901, 10, 20, 2);
  SELECT pg_temp.repeats(10 * caller + tube, caller, 9900 + tube, CASE WHEN caller = 9931 AND tube = 1 THEN 2 ELSE 1 END, 'done') FROM (VALUES (9921), (9922), (9931)) callers(caller), (VALUES (1), (2)) tubes(tube)$$, 'two tubes are filled in each of three runs, one of them twice');
SELECT lives_ok('SELECT pg_temp.judged(9921)', 'T334 two values made per sample are compared within the sample');
SELECT throws_ok('SELECT pg_temp.judged(9922)', '23514', 'Constraint at_most of procedure template fill the tubes does not hold', 'T334 refuses a run where one sample breaks the constraint');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok('SELECT pg_temp.judged(9931)', 'T334 a loop is judged on its last pass');
SELECT is((SELECT count(*) FROM procedures WHERE id IN (pg_temp.u('cc', 9901), pg_temp.u('cc', 9911), pg_temp.u('cc', 9914), pg_temp.u('cc', 9916), pg_temp.u('cc', 9921), pg_temp.u('cc', 9931)) AND status_id = 'completed'), 6::BIGINT, 'T334 the runs that keep their constraints are completed');
ROLLBACK TO constraints;
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO origins;
SET CONSTRAINTS ALL DEFERRED;

-- A value goes with its owner, and a client deletes the ones of a model or of a draft.
SAVEPOINT deletions;
SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 407), pg_temp.u('b6', 1), pg_temp.u('d2', 4), 'model_property_values', '{"float_value":20}');
  SELECT pg_temp.insert_row('model_property_values', pg_temp.entity(pg_temp.u('a1', 407)) || pg_temp.key('asset_model', pg_temp.u('d2', 4))
    || pg_temp.key('declaration', pg_temp.u('b6', 1)) || pg_temp.key('declaration_model', pg_temp.u('d2', 1)));
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  SET LOCAL ROLE authenticated;
  DELETE FROM public.values WHERE id IN (pg_temp.u('a1', 407), pg_temp.u('a1', 406));
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a writer deletes a value of a model and names one of an asset');
SELECT results_eq($$SELECT id FROM public.values WHERE id IN (pg_temp.u('a1', 407), pg_temp.u('a1', 406))$$, $$SELECT pg_temp.u('a1', 406)$$,
  'T438 deletes the value of the model and keeps the one of the asset');
SELECT is((SELECT count(*) FROM model_property_values WHERE id = pg_temp.u('a1', 407)), 0::BIGINT, 'T438 T483 deletes the owner row of a deleted value');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 54), 'abandoned draft');
  RESET ROLE;
  SELECT pg_temp.collection(159, 54, 'load');
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  SELECT pg_temp.start_run(pg_temp.u('cc', 907), pg_temp.u('cb', 1), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(9071, 907, 1, 1, '{"float_value":20}'), pg_temp.record(9072, 907, 1, 2, '{"float_value":120}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9072)) || pg_temp.key('procedure', pg_temp.u('cc', 907)) || pg_temp.key('variable', pg_temp.u('b1', 1)) || '{"version":2,"reason":"The tare was off.","flips_decisions":false}');
  SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 9072)) || pg_temp.key('value', pg_temp.u('a1', 9072)) || pg_temp.key('resource', pg_temp.u('cc', 907)) || '{"reason":"The tube was overfilled."}');
  SET CONSTRAINTS ALL IMMEDIATE;
  DELETE FROM resources WHERE id IN (pg_temp.u('cc', 904), pg_temp.u('cc', 907), pg_temp.u('cb', 54))$$, 'T438 a run and a draft template are deleted through their resources');
SELECT is((SELECT count(*) FROM public.values WHERE resource_id = pg_temp.u('cc', 904)) + (SELECT count(*) FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 904))
    + (SELECT count(*) FROM value_declarations WHERE owner_id = pg_temp.u('cb', 54)), 0::BIGINT, 'T438 deletes the values of the run and the declarations of the template');
SELECT is((SELECT count(*) FROM public.values WHERE resource_id = pg_temp.u('cc', 907)) + (SELECT count(*) FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 907))
    + (SELECT count(*) FROM procedure_value_corrections WHERE procedure_id = pg_temp.u('cc', 907)) + (SELECT count(*) FROM value_deviations WHERE resource_id = pg_temp.u('cc', 907)), 0::BIGINT,
  'T438 deletes the correction and the deviation of a value with its run');
ROLLBACK TO deletions;

-- The writer of a reading is its caller.
GRANT EXECUTE ON FUNCTION pg_temp.key(TEXT, UUID), pg_temp.entity(UUID), pg_temp.insert_row(REGCLASS, JSONB), pg_temp.value(UUID, UUID, UUID, TEXT, JSONB),
  pg_temp.record(INTEGER, INTEGER, INTEGER, INTEGER, JSONB, UUID) TO authenticated;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.record(144, 152, 154, 1, '{"float_value":9}');
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T443 lets a person record under their own identity');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.record(145, 152, 154, 2, '{"float_value":9}', '10000000-0000-7000-8000-000000000002')$$, '42501',
  'new row violates row-level security policy "procedure_values_user_recorder_insert" for table "procedure_values"',
  'T443 refuses a person recording under the identity of another');
SAVEPOINT installation_records;
INSERT INTO installation_permissions
  SELECT '30000000-0000-7000-8000-000000000001', pg_temp.u('f2', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', kinds.kind, 'admin'
    FROM (VALUES ('organization'::authz.resource_kind), ('folder'), ('project'), ('ownable')) AS kinds(kind);
INSERT INTO grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, grantee_namespace_id, grantee_id, grantee_kind, role)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization', '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('f2', 1), 'installation', 'admin');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.app_namespace_id', '30000000-0000-7000-8000-000000000001', true), set_config('app.app_id', pg_temp.u('f1', 1)::TEXT, true),
  set_config('app.installation_namespace_id', '30000000-0000-7000-8000-000000000001', true), set_config('app.installation_id', pg_temp.u('f2', 1)::TEXT, true),
  set_config('app.bot_list', string_agg(tablename || ':read', ',') || ',values:insert,procedure_values:insert', true) FROM pg_tables WHERE schemaname = 'public';
-- Records a dry mass of the load as the acting installation, naming `recorder` as its writer.
CREATE FUNCTION pg_temp.record_as_installation(number INTEGER, recorder JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE bot_installation;
  PERFORM pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b1', 154), pg_temp.u('cc', 152), 'procedure_values',
    '{"float_value":9,"namespace_id":"30000000-0000-7000-8000-000000000003"}');
  PERFORM pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('procedure', pg_temp.u('cc', 152))
    || pg_temp.key('procedure_template', pg_temp.u('cb', 52)) || pg_temp.key('variable', pg_temp.u('b1', 154))
    || jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000003', 'version', number - 144) || recorder);
  RESET ROLE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.key(TEXT, UUID), pg_temp.entity(UUID), pg_temp.insert_row(REGCLASS, JSONB),
  pg_temp.value(UUID, UUID, UUID, TEXT, JSONB) TO bot_installation;
SELECT lives_ok($$SELECT pg_temp.record_as_installation(146, pg_temp.key('recorded_by_installation', pg_temp.u('f2', 1)));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 146)) || pg_temp.key('procedure', pg_temp.u('cc', 152))
    || pg_temp.key('variable', pg_temp.u('b1', 154)) || '{"version":2,"reason":"The balance read the load again.","flips_decisions":false}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T443 lets an installation record under its own identity');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record_as_installation(147, '{"recorded_by_id":"10000000-0000-7000-8000-000000000001"}')$$, '42501',
  'new row violates row-level security policy "procedure_values_installation_recorder_insert" for table "procedure_values"',
  'T443 refuses an installation recording under the identity of a person');
ROLLBACK TO installation_records;
-- A correction explains itself and evaluates again the decisions that read the value it replaces.
SAVEPOINT corrections;
CREATE FUNCTION pg_temp.correct(number INTEGER, run INTEGER, variable INTEGER, version INTEGER, reading DOUBLE PRECISION, flips BOOLEAN DEFAULT FALSE) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.record(number, run, variable, version, jsonb_build_object('float_value', reading), authz.user_id());
  PERFORM pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', version, 'reason', 'The reading was checked against the notebook.', 'flips_decisions', flips));
  RESET ROLE;
END
$$;
-- Evaluates a decision again on the value `value` of run 101, as the caller.
CREATE FUNCTION pg_temp.evaluate(number INTEGER, decision INTEGER, step INTEGER, value INTEGER, outcome JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('decision', pg_temp.u('de', decision)) || pg_temp.key('step', pg_temp.u('b3', step))
    || pg_temp.key('parent_template', pg_temp.u('cb', 10)) || pg_temp.key('value', pg_temp.u('a1', value)) || pg_temp.key('value_resource', pg_temp.u('cc', 101))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'confirmed_by_id', authz.user_id(), 'confirmed_at', now()) || outcome);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.evaluation_reads(number INTEGER, evaluation INTEGER, value INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_decision_evaluation_inputs', pg_temp.entity(pg_temp.u('e2', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 10)) || pg_temp.key('evaluation', pg_temp.u('e1', evaluation))
    || pg_temp.key('value', pg_temp.u('a1', value)) || pg_temp.key('value_resource', pg_temp.u('cc', 101)) || '{"read_name":"mass"}');
  RESET ROLE;
END
$$;
SELECT throws_like($$SELECT pg_temp.correct(9701, 101, 1, 3, 15)$$, '%constraint "procedure_values_procedure_variable_version_key"%', 'T171 refuses a second value of one version');
SELECT throws_ok($$SELECT pg_temp.correct(9701, 101, 1, 5, 15); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Version follows no previous version', 'T172 refuses a version that skips one');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(9701, 101, 1, 4, '{"float_value":15}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Correction requires a reason', 'T173 refuses a correction without its reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9702)) || pg_temp.key('procedure', pg_temp.u('cc', 102)) || pg_temp.key('variable', pg_temp.u('b1', 1))
  || '{"version":1,"reason":"The first reading.","flips_decisions":false}')$$, '%constraint "procedure_value_corrections_version_above_one"%', 'T174 refuses a correction of the first version');
SELECT throws_ok($$SELECT pg_temp.correct(9701, 101, 1, 4, 15, TRUE); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Correction flips a decision without its confirmed evaluation', 'T177 refuses a flipped decision nobody confirmed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.correct(9701, 101, 1, 4, 15, TRUE), pg_temp.evaluate(9701, 2, 2, 9701, '{"outcome_id":"again"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Correction flips a decision without its confirmed evaluation', 'T177 refuses a flag no evaluation bears out');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.correct(9701, 101, 1, 4, 15), pg_temp.evaluate(9701, 2, 2, 9701, '{"outcome_id":"done","reason":"The tube was dry."}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Correction flips a decision without its flag', 'T453 refuses a flipped decision the correction denies');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.correct(9701, 101, 1, 4, 15, TRUE), pg_temp.evaluate(9701, 2, 2, 9701, '{"outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'Evaluation flips a decision without a reason', 'T451 refuses a flipped outcome without its reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.correct(9701, 101, 1, 4, 15, TRUE), pg_temp.evaluate(9701, 2, 2, 9701, '{"outcome_id":"done","reason":"The tube was dry."}'), pg_temp.evaluation_reads(9701, 9701, 507); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23514', 'Evaluation input is not the current version', 'T452 refuses an evaluation of a version that was replaced');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.correct(9701, 101, 1, 4, 15, TRUE), pg_temp.evaluate(9701, 2, 2, 9701, '{"outcome_id":"done","reason":"The tube was dry."}'), pg_temp.evaluation_reads(9701, 9701, 9701),
  pg_temp.evaluate(9702, 1, 1, 9701, pg_temp.key('chosen_template', pg_temp.u('cb', 1))); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T173 T177 T450 T451 T452 T453 let a writer correct a reading, confirm the decision it flips and record the one that stands');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT id, flipped, by_corrector FROM procedure_decision_flips WHERE id IN (pg_temp.u('e1', 9701), pg_temp.u('e1', 9702)) ORDER BY id$$,
  $$VALUES (pg_temp.u('e1', 9701), TRUE, TRUE), (pg_temp.u('e1', 9702), FALSE, TRUE)$$, 'T177 T450 T451 T453 tells the flipped decision from the one that stands');
SELECT results_eq($$SELECT confirmed_by_id, confirmed_at, reason FROM procedure_decision_evaluations WHERE id = pg_temp.u('e1', 9701)$$,
  $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID, now(), 'The tube was dry.')$$, 'T450 keeps who confirmed the flipped decision, when and why');
SELECT results_eq($$SELECT later.id, later.iteration FROM procedure_decision_flips flip JOIN procedure_decision_evaluations evaluation ON evaluation.id = flip.id JOIN procedure_decisions decision ON decision.id = evaluation.decision_id
    JOIN procedures later ON (later.parent_procedure_id, later.step_id, later.for_each_asset_id) = (decision.parent_procedure_id, decision.step_id, decision.for_each_asset_id) AND later.iteration > decision.iteration
    WHERE flip.flipped AND flip.id = pg_temp.u('e1', 9701) ORDER BY later.iteration$$,
  $$VALUES (pg_temp.u('cc', 605), 2::BIGINT), (pg_temp.u('cc', 606), 3), (pg_temp.u('cc', 607), 4), (pg_temp.u('cc', 608), 5), (pg_temp.u('cc', 609), 6), (pg_temp.u('cc', 604), 7)$$, 'T177 lists the passes that followed the flipped decision');
SELECT is((SELECT outcome_id FROM procedure_loop_decisions WHERE id = pg_temp.u('de', 2)), 'again', 'T178 keeps the decision as it was taken');
SELECT ok(EXISTS (SELECT 1 FROM procedure_decision_inputs input
    JOIN procedure_values read ON (read.procedure_id, read.id) = (input.value_resource_id, input.value_id)
    JOIN procedure_values newer ON (newer.procedure_id, newer.variable_id) = (read.procedure_id, read.variable_id) AND newer.version > read.version
    WHERE input.decision_id = pg_temp.u('de', 2)), 'T178 flags the decision by the newer version of what it read');
SELECT throws_like($$SELECT pg_temp.evaluate(9703, 2, 2, 9701, '{"outcome_id":"again"}')$$, '%constraint "procedure_decision_evaluations_decision_correction_key"%',
  'T450 refuses a second evaluation of one decision for one correction');
SELECT throws_ok($$SELECT pg_temp.evaluate(9703, 8, 2, 9701, '{"failed":true,"confirmed_by_id":"10000000-0000-7000-8000-000000000002"}')$$, '42501',
  'new row violates row-level security policy "procedure_decision_evaluations_user_insert" for table "procedure_decision_evaluations"', 'T450 refuses an evaluation confirmed in the name of another');
SELECT lives_ok($$SELECT pg_temp.correct(9704, 101, 1, 5, 16); SET CONSTRAINTS ALL IMMEDIATE$$, 'T454 stores a correction whose corrector evaluated no decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.evaluate(9705, 2, 2, 9704, '{"outcome_id":"done","reason":"The tube was dry."}'), pg_temp.evaluation_reads(9705, 9705, 9704); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T452 T454 lets the corrector confirm a flipped decision after the correction');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT corrected_from_outside;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', granted.id, 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', granted.role
    FROM (VALUES (pg_temp.u('cc', 101), 'writer'::authz.role), (pg_temp.u('cb', 1), 'reader')) granted(id, role);
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT is((SELECT count(*) FROM procedure_decisions WHERE id = pg_temp.u('de', 2)), 0::BIGINT, 'a colleague who writes one run reads no decision of its parent');
RESET ROLE;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.insert_row('public.values', pg_temp.entity(pg_temp.u('a1', 9706)) || pg_temp.key('resource', pg_temp.u('cc', 101)) || pg_temp.key('declaration', pg_temp.u('b1', 1)) || pg_temp.key('declaration_owner', pg_temp.u('cb', 1))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'table_name_id', 'procedure_values', 'value_kind_id', 'number', 'storage_id', 'float', 'float_value', 17));
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 9706)) || pg_temp.key('procedure', pg_temp.u('cc', 101)) || pg_temp.key('procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', 6, 'recorded_by_id', authz.user_id()));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9706)) || pg_temp.key('procedure', pg_temp.u('cc', 101)) || pg_temp.key('variable', pg_temp.u('b1', 1))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', 6, 'reason', 'The balance was read again.', 'flips_decisions', FALSE));
  RESET ROLE;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T454 accepts the correction of a corrector who cannot read the decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT count(*) FROM procedure_decision_flags WHERE decision_id = pg_temp.u('de', 2) AND value_id = pg_temp.u('a1', 9706)), 1::BIGINT, 'T454 flags the decision its corrector cannot read');
SELECT throws_ok($$SELECT pg_temp.evaluate(9706, 2, 2, 9706, '{"outcome_id":"done","reason":"The tube was dry.","value_namespace_id":"30000000-0000-7000-8000-000000000002"}')$$, '42501',
  'new row violates row-level security policy for table "procedure_decision_evaluations"', 'T454 refuses the evaluation of a decision its confirmer cannot read');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT lives_ok($$SELECT pg_temp.evaluate(9706, 2, 2, 9706, '{"outcome_id":"done","reason":"The tube was dry.","value_namespace_id":"30000000-0000-7000-8000-000000000002"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T454 lets a writer of the deciding run evaluate it later, beside a correction flagged false');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT count(*) FROM procedure_decision_flags WHERE decision_id = pg_temp.u('de', 2) AND value_id = pg_temp.u('a1', 9706)), 0::BIGINT, 'T454 clears the flag once the writer evaluated the decision');
ROLLBACK TO corrected_from_outside;
ROLLBACK TO corrections;

-- A call instructs the inputs of its run by a fixed argument, by a value of its caller or by the default.
CREATE FUNCTION pg_temp.instructions(run INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s of %s%s', stored.float_value, told.instructed_float, CASE WHEN told.deviates THEN ' deviates' ELSE '' END), ', ' ORDER BY recorded.version)
    FROM instructed_values told JOIN public.values stored ON (stored.resource_id, stored.id) = (told.procedure_id, told.value_id)
    JOIN procedure_values recorded ON (recorded.procedure_id, recorded.id) = (told.procedure_id, told.value_id)
    WHERE told.procedure_id = pg_temp.u('cc', run) AND told.variable_id = pg_temp.u('b1', 97011)
$$;
CREATE FUNCTION pg_temp.correct(number INTEGER, run INTEGER, variable INTEGER, version INTEGER, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.record(number, run, variable, version, jsonb_build_object('float_value', reading), authz.user_id());
  PERFORM pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', version, 'reason', 'The clock was read again.', 'flips_decisions', FALSE));
  RESET ROLE;
END
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9701), 'dry for a while'), pg_temp.new_template(pg_temp.u('cb', 9702), 'dry three times');
  RESET ROLE;
  SELECT pg_temp.variable(97011, 9701, 'duration', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"h","minimum_float":0,"maximum_float":24,"range_enforcement_id":"strict","tolerance_percentage":10,"default_float":5}');
  SELECT pg_temp.variable(97012, 9701, 'temperature', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"K","minimum_float":0,"maximum_float":400,"range_enforcement_id":"guideline"}');
  SELECT pg_temp.variable(97013, 9701, 'mass', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}');
  SELECT pg_temp.variable(97021, 9702, 'planned duration', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"h","minimum_float":0,"maximum_float":24}');
  SELECT pg_temp.variable(97022, 9702, 'dry mass', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9701);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9700 + number), pg_temp.u('cb', 9702), pg_temp.u('cb', 9701), 'dry ' || number, number - 1) FROM generate_series(1, 3) number;
  RESET ROLE;
  SELECT pg_temp.value(pg_temp.u('a1', 97001), pg_temp.u('b1', 97011), pg_temp.u('cb', 9702), 'procedure_template_argument_values', '{"float_value":6}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 97001)) || pg_temp.key('parent_template', pg_temp.u('cb', 9702)) || pg_temp.key('step', pg_temp.u('b3', 9701))
    || pg_temp.key('child_template', pg_temp.u('cb', 9701)) || pg_temp.key('child_variable', pg_temp.u('b1', 97011)));
  SELECT pg_temp.insert_row('procedure_template_call_bindings', pg_temp.entity(pg_temp.u('b4', 9700 + number)) || pg_temp.key('parent_template', pg_temp.u('cb', 9702)) || pg_temp.key('step', pg_temp.u('b3', 9702))
    || pg_temp.key('child_template', pg_temp.u('cb', 9701)) || pg_temp.key('child_template_organization', '20000000-0000-7000-8000-000000000001')
    || pg_temp.key('child_variable', pg_temp.u('b1', child)) || pg_temp.key('parent_variable', pg_temp.u('b1', caller))
    || jsonb_build_object('child_direction_id', direction, 'child_has_asset_model', FALSE, 'child_has_role', FALSE, 'child_value_kind_id', 'number', 'parent_value_kind_id', 'number', 'child_empty_output_name', CASE WHEN child = 97013 THEN 'mass' END))
    FROM (VALUES (1, 97011, 97021, 'input'), (2, 97013, 97022, 'output')) bound(number, child, caller, direction);
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 9701)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9702)) || '{"case_id":"failure","action_id":"nothing"}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9702);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9700), pg_temp.u('cb', 9702), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(9700, 9700, 97021, 1, '{"float_value":8}');
  SELECT pg_temp.start_run(pg_temp.u('cc', 9700 + number), pg_temp.u('cb', 9701), 'in_progress', pg_temp.u('cc', 9700), pg_temp.u('b3', 9700 + number)) FROM generate_series(1, 3) number;
  SELECT pg_temp.record(9701, 9701, 97011, 1, '{"float_value":6.5}'), pg_temp.record(9702, 9702, 97011, 1, '{"float_value":8}'), pg_temp.record(9703, 9703, 97011, 1, '{"float_value":5}'),
    pg_temp.record(9704, 9702, 97013, 1, '{"float_value":3}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T55 T70 three dryings run under one plan');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.instructions(9701), '6.5 of 6', 'T55 T179 T183 T186 compare a reading with the fixed argument, within its tolerance');
SELECT is(pg_temp.instructions(9702), '8 of 8', 'T180 and T183 store a confirmed reading beside the value of the caller');
SELECT is(pg_temp.instructions(9703), '5 of 5', 'T181 falls back to the default of the template');
SELECT lives_ok($$SELECT pg_temp.correct(9705, 9701, 97011, 2, 7), pg_temp.correct(9706, 9700, 97021, 2, 10), pg_temp.correct(9707, 9702, 97013, 2, 4); SET CONSTRAINTS ALL IMMEDIATE$$, 'a reading, a plan and an output are corrected');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.instructions(9701), '6.5 of 6, 7 of 6 deviates', 'T186 finds a reading beyond its tolerance');
SELECT is(pg_temp.instructions(9702), '8 of 10 deviates', 'T182 follows the corrected value of the caller');
SELECT is((SELECT string_agg(format('%s:%s', passed.version, stored.float_value), ' ' ORDER BY passed.version) FROM frame_values passed
    JOIN public.values stored ON (stored.resource_id, stored.id) = (passed.value_resource_id, passed.value_id)
    WHERE passed.procedure_id = pg_temp.u('cc', 9700) AND passed.variable_id = pg_temp.u('b1', 97022)), '1:3 2:4', 'T175 reads both versions of a bound output through the caller');
SELECT is((SELECT count(*) FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 9700) AND variable_id = pg_temp.u('b1', 97022)), 0::BIGINT, 'T175 copies no version to the caller');
SELECT lives_ok($$SELECT pg_temp.record(9708, 9703, 97012, 1, '{"float_value":500}'); SELECT pg_temp.correct(9709, 9703, 97011, 2, 30); SET CONSTRAINTS ALL IMMEDIATE$$, 'T184 stores a reading out of its strict range while the run is open');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.complete(9703); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Strict range deviation requires a reason', 'T184 refuses completing over an unexplained reading');
SET CONSTRAINTS ALL DEFERRED;
CREATE FUNCTION pg_temp.explain(number INTEGER, run INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', number)) || pg_temp.key('value', pg_temp.u('a1', number)) || pg_temp.key('resource', pg_temp.u('cc', run)) || '{"reason":"The oven was slow to heat."}');
  RESET ROLE;
END
$$;
SELECT lives_ok($$SELECT pg_temp.explain(9709, 9703), pg_temp.complete(9703); SET CONSTRAINTS ALL IMMEDIATE$$, 'T184 and T185 complete over an explained strict reading and a guideline one without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.correct(9710, 9703, 97011, 3, 31); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Strict range deviation requires a reason', 'T184 refuses an unexplained correction of a completed run');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.correct(9710, 9703, 97011, 3, 12); SET CONSTRAINTS ALL IMMEDIATE$$, 'T184 corrects a completed run back into its range without a reason');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO corrections;
-- A batch is weighed piece by piece, dries in loads over repeated passes, and is read as whole plates.
SAVEPOINT loads;
CREATE FUNCTION pg_temp.sampled_run(run INTEGER, caller INTEGER, step INTEGER, template INTEGER, sample INTEGER, batch INTEGER, pass BIGINT DEFAULT 1, status TEXT DEFAULT 'in_progress', started TIMESTAMPTZ DEFAULT now())
RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.create_ownable(pg_temp.u('cc', run));
  PERFORM pg_temp.insert_row('procedures', pg_temp.entity(pg_temp.u('cc', run)) || pg_temp.key('project', '50000000-0000-7000-8000-000000000001')
    || pg_temp.key('procedure_template', pg_temp.u('cb', template)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller))
    || pg_temp.key('parent_template', called.procedure_template_id) || pg_temp.key('step', pg_temp.u('b3', step))
    || pg_temp.key('root_procedure', called.root_procedure_id) || pg_temp.key('for_each_value', pg_temp.u('a1', batch)) || pg_temp.key('for_each_asset', pg_temp.u('da', sample))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'table_name_id', 'procedures', 'status_id', status, 'iteration', pass, 'performed_by_id', authz.caller_id(),
      'started_at', CASE WHEN status = 'in_progress' THEN started END))
    FROM procedures called WHERE called.id = pg_temp.u('cc', caller);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.loaded_sample(value INTEGER, sample INTEGER, caller INTEGER, batch INTEGER, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_load_samples', pg_temp.entity(gen_random_uuid()) || pg_temp.key('load', stored.id) || pg_temp.key('load_resource', stored.resource_id)
    || pg_temp.key('batch', pg_temp.u('a1', batch)) || pg_temp.key('batch_resource', pg_temp.u('cc', caller)) || pg_temp.key('asset', pg_temp.u('da', sample)) || jsonb_build_object('iteration', pass))
    FROM public.values stored WHERE stored.id = pg_temp.u('a1', value);
  RESET ROLE;
END
$$;
-- Runs the drying (9602) or the plate reading (9603) under `caller` over `samples` at `pass`, its load holding the number of the run.
CREATE FUNCTION pg_temp.loaded_run(run INTEGER, caller INTEGER, template INTEGER, batch INTEGER, samples INTEGER[], pass BIGINT DEFAULT 1, status TEXT DEFAULT 'in_progress') RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', template), status, pg_temp.u('cc', caller), pg_temp.u('b3', template));
  SELECT pg_temp.record(run, run, template * 10, 1, '{}');
  SELECT pg_temp.element(run, listed.sample, listed.place::INTEGER) FROM unnest(samples) WITH ORDINALITY listed(sample, place);
  SELECT pg_temp.loaded_sample(run, listed.sample, caller, batch, pass) FROM unnest(samples) listed(sample);
$$;
CREATE FUNCTION pg_temp.set_status(run INTEGER, status TEXT) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = status, started_at = coalesce(started_at, CASE WHEN status = 'in_progress' THEN now() END),
    ended_at = CASE WHEN status <> 'in_progress' THEN now() END, note = 'The status changed.' WHERE id = pg_temp.u('cc', run);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.decide(number INTEGER, caller INTEGER, step INTEGER, batch INTEGER, sample INTEGER, pass BIGINT, kind TEXT, outcome JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || pg_temp.key('parent_template', pg_temp.u('cb', 9604))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', batch)) || pg_temp.key('for_each_asset', pg_temp.u('da', sample))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()));
  SELECT pg_temp.insert_row(format('procedure_%s_decisions', kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || outcome)
$$;
CREATE FUNCTION pg_temp.situations(caller INTEGER, step INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s:%s.%s', right(state.asset_id::TEXT, 3)::INTEGER - 600, state.situation_id, state.iteration), ' ' ORDER BY state.asset_id) FROM sample_step_states state
    WHERE state.parent_procedure_id = pg_temp.u('cc', caller) AND state.step_id = pg_temp.u('b3', step)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'piece ' || number, pg_temp.u('d2', 2)) FROM generate_series(9601, 9613) number;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9601, 'weigh a piece'), (9602, 'dry some pieces'), (9603, 'read a plate'), (9604, 'process a batch')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(96010, 9601, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.collection(96040, 9604, 'batch');
  SELECT pg_temp.variable(96020, 9602, 'load', 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":4,"maximum_count":4,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(96030, 9603, 'plate', 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":3,"maximum_count":5,"shortfall_fails":true}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(96021, 9602, 'speed', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"{rpm}","minimum_float":0,"maximum_float":10000,"nullable":true}'), pg_temp.variable(96041, 9604, 'speed', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"{rpm}","minimum_float":0,"maximum_float":10000,"nullable":true}');
  SELECT pg_temp.variable(96022, 9602, 'leftovers', 'local', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":1,"maximum_count":4,"shortfall_fails":false,"nullable":true}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9601), pg_temp.u('cb', 9602), pg_temp.u('cb', 9603));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9600 + place), pg_temp.u('cb', 9604), pg_temp.u('cb', 9600 + place), name, place - 1) FROM (VALUES (1, 'weigh'), (2, 'dry'), (3, 'read')) steps(place, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9601), pg_temp.u('b3', 9602)), pg_temp.new_edge(pg_temp.u('b3', 9602), pg_temp.u('b3', 9603));
  RESET ROLE;
  SELECT pg_temp.iterate(9604, 9601, 96040);
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 96040),
    waits_for_batch = id = pg_temp.u('b3', 9603), repeated = id <> pg_temp.u('b3', 9601) WHERE parent_template_id = pg_temp.u('cb', 9604);
  SELECT pg_temp.bind(step, step, step * 10, 96040) FROM generate_series(9601, 9603) step;
  SELECT pg_temp.bind(9605, 9602, 96021, 96041);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9604);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9600 + number), pg_temp.u('cb', 9604), 'planned', NULL, NULL) FROM generate_series(1, 2) number;
  SET LOCAL ROLE authenticated; UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '1 day' WHERE id IN (pg_temp.u('cc', 9601), pg_temp.u('cc', 9602)); RESET ROLE;
  SELECT pg_temp.record(9600 + number, 9600 + number, 96040, 1, '{}') FROM generate_series(1, 2) number;
  SELECT pg_temp.element(9601, 9600 + number, number) FROM generate_series(1, 10) number;
  SELECT pg_temp.element(9602, 9600 + number, number) FROM generate_series(1, 10) number;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'two runs process a batch of ten pieces');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9601), '1:S1.1 2:S1.1 3:S1.1 4:S1.1 5:S1.1 6:S1.1 7:S1.1 8:S1.1 9:S1.1 10:S1.1', 'every piece is ready at the first step');
SELECT is(pg_temp.situations(9601, 9602), '1:S0.1 2:S0.1 3:S0.1 4:S0.1 5:S0.1 6:S0.1 7:S0.1 8:S0.1 9:S0.1 10:S0.1', 'no piece reached the second step');
SELECT throws_ok($$SELECT pg_temp.sampled_run(9619, 9601, 9601, 9601, 9611, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'For each run requires its parent collection element', 'T149 refuses a run for a piece outside the batch');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9619), pg_temp.u('cb', 9601), 'in_progress', pg_temp.u('cc', 9601), pg_temp.u('b3', 9601)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'For each run requires its parent collection element', 'T149 refuses a run that names no piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9619, 9601, 9602, 9602, 9601, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009619 takes a sample before a predecessor step closed for it', 'T229 refuses a run over a piece that has not arrived');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.loaded_run(9620, 9601, 9602, 9601, ARRAY[9601, 9602, 9603, 9604], 1, 'planned'), pg_temp.loaded_run(9621, 9601, 9602, 9601, ARRAY[9601, 9605, 9606, 9607], 1, 'planned'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T666 plans two loads over one piece before any was weighed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.loaded_sample(9621, 9610, 9601, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_load_samples_load_fkey"%', 'T154 refuses a load sample that is not in the load');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.loaded_run(9622, 9601, 9602, 9601, ARRAY[9611], 1, 'planned'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_load_samples_batch_fkey"%', 'T154 refuses a load sample that is not in the batch');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S0.1 2:S0.1 3:S0.1 4:S0.1 5:S0.1 6:S0.1 7:S0.1 8:S0.1 9:S0.1 10:S0.1', 'T666 leaves each planned piece where it stood');
SELECT throws_ok($$SELECT pg_temp.set_status(9620, 'in_progress'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009620 takes a sample before a predecessor step closed for it', 'T168 refuses starting a load before its pieces were weighed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9600 + number + 30, 9601, 9601, 9601, 9600 + number, 9601, 1, 'in_progress', now() - interval '1 day') FROM generate_series(1, 7) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T149 T230 starts one weighing for each of seven pieces');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9619, 9601, 9601, 9601, 9601, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample is already in a run of this step', 'T231 refuses a second open run over a piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9600 + number + 30) FROM generate_series(1, 7) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'seven weighings complete');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9601), '1:S5.1 2:S5.1 3:S5.1 4:S5.1 5:S5.1 6:S5.1 7:S5.1 8:S1.1 9:S1.1 10:S1.1', 'a weighed piece is closed and the others wait');
SELECT is(pg_temp.situations(9601, 9602), '1:S1.1 2:S1.1 3:S1.1 4:S1.1 5:S1.1 6:S1.1 7:S1.1 8:S0.1 9:S0.1 10:S0.1', 'T168 hands each weighed piece on as it closes');
SELECT throws_ok($$SELECT pg_temp.sampled_run(9619, 9601, 9601, 9601, 9601, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample is closed at this step', 'T234 refuses a run over a closed piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9620, 'in_progress'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T168 T666 starts the first planned load once its pieces were weighed');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.record(9691, 9620, 96021, 1, '{"float_value":3000}');
SELECT throws_ok($$SELECT pg_temp.set_status(9621, 'in_progress'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample is already in a run of this step', 'T666 refuses starting the second plan over the piece the first one took');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9622, 9601, 9602, 9601, ARRAY[9602, 9605, 9606, 9607]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample is already in a run of this step', 'T156 T158 refuses a load over a piece in an open load');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9622, 9601, 9602, 9601, ARRAY[9605, 9606, 9607, 9608]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009622 takes a sample before a predecessor step closed for it', 'T168 refuses a load holding a piece that was not weighed');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT second_performer;
SELECT pg_temp.loaded_run(9624, 9601, 9602, 9601, ARRAY[9605, 9606, 9607], 1, 'planned');
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'writer');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$SET LOCAL ROLE authenticated; UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = authz.user_id() WHERE id = pg_temp.u('cc', 9624); RESET ROLE; SET CONSTRAINTS ALL IMMEDIATE$$, 'T170 a colleague starts a load of three other pieces');
SELECT results_eq($$SELECT performed_by_id FROM procedures WHERE id IN (pg_temp.u('cc', 9620), pg_temp.u('cc', 9624)) ORDER BY id$$,
  $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID), ('10000000-0000-7000-8000-000000000002')$$, 'T170 keeps the performer of each load');
ROLLBACK TO second_performer;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.start_run(pg_temp.u('cc', 9625), pg_temp.u('cb', 9602), 'in_progress', pg_temp.u('cc', 9601), pg_temp.u('b3', 9602)), pg_temp.record(9625, 9625, 96020, 1, '{}');
SELECT pg_temp.element(9625, 9604 + number, number) FROM generate_series(1, 4) number;
SELECT throws_ok($$SELECT pg_temp.element(9625, 9609, 5)$$, '23514',
  'Collection cardinality does not satisfy its declaration', 'T153 refuses a fifth piece in a load of four');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.loaded_sample(9625, 9609, 9601, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T168 judges each piece written to a running load');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_sample(9625, 9605, 9602, 9602)$$, '23514',
  'Load sample comes from another batch than its step iterates', 'T652 refuses a piece taken from the batch of another run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_sample(9601, 9605, 9601, 9601)$$, '23514',
  'Load is not the bound input of a run of this step', 'T155 refuses a batch standing as a load');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(9689, 9625, 96022, 1, '{}'); SELECT pg_temp.element(9689, 9605, 1); SELECT pg_temp.loaded_sample(9689, 9605, 9601, 9601)$$, '23514',
  'Load is not the bound input of a run of this step', 'T155 refuses a collection of the run that is not its bound input');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.loaded_sample(9625, 9607, 9601, 9601), pg_temp.element(9625, 9607, 9)$$, '%asset_collection_elements_collection_asset_key%', 'T141 holds a piece once in a load');
SELECT lives_ok($$SELECT pg_temp.loaded_sample(9625, 9604 + number, 9601, 9601) FROM generate_series(1, 3) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'a second load takes three other pieces and an unweighed one stands as an added asset');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9619), pg_temp.u('cb', 9602), 'in_progress', pg_temp.u('cc', 9601), pg_temp.u('b3', 9602), 2), pg_temp.record(9619, 9619, 96020, 1, '{}'); SELECT pg_temp.element(9619, 9605, 1), pg_temp.loaded_sample(9619, 9605, 9601, 9601, 2)$$, '23514',
  'Run of a load holds no pass of its own', 'T649 refuses a load whose run holds another pass than the first');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9625, 'aborted'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T158 aborts the second load');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S2.1 2:S2.1 3:S2.1 4:S2.1 5:S6.1 6:S6.1 7:S6.1 8:S0.1 9:S0.1 10:S0.1', 'T158 T230 frees the pieces of an aborted load for a new attempt at the same pass');
SELECT lives_ok($$SELECT pg_temp.loaded_run(9626, 9601, 9602, 9601, ARRAY[9607, 9605, 9606]), pg_temp.complete(9620); SET CONSTRAINTS ALL IMMEDIATE$$, 'T155 T158 T166 T652 take the freed pieces into a new load in another order');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.complete(9626); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Load below its minimum count needs a deviation', 'T146 T164 refuses completing a short load without a deviation');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT short_load;
SELECT lives_ok($$SELECT pg_temp.element(9626, 9613, 4), pg_temp.complete(9626); SET CONSTRAINTS ALL IMMEDIATE$$, 'T163 T448 completes a load whose free place takes a blank');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT count(*) FROM sample_step_states WHERE asset_id = pg_temp.u('da', 9613)), 0::BIGINT, 'T163 gives an added blank no situation');
ROLLBACK TO short_load;
SELECT throws_like($$SET LOCAL ROLE authenticated; UPDATE procedures SET status_id = 'failed', ended_at = now() WHERE id = pg_temp.u('cc', 9626)$$, '%"procedures_failed_times_and_note"%', 'T647 refuses failing a load without a note');
SELECT throws_ok($$SELECT pg_temp.set_status(9601, 'failed')$$, '23514', 'procedure cc000000-0000-7000-8000-000000009601 has children that are still open', 'T647 refuses failing a run over an open load');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9626, 'failed'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T165 T645 T647 fails a load below its minimum without a deviation');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S3.1 2:S3.1 3:S3.1 4:S3.1 5:S6.1 6:S6.1 7:S6.1 8:S0.1 9:S0.1 10:S0.1', 'T645 T647 frees the pieces of a failed load for a new attempt');
ROLLBACK TO short_load;
SELECT pg_temp.record(9692, 9626, 96021, 1, '{"float_value":4000}');
SELECT lives_ok($$SELECT pg_temp.insert_row('value_deviations', pg_temp.entity(pg_temp.u('ae', 9626)) || pg_temp.key('value', pg_temp.u('a1', 9626)) || pg_temp.key('resource', pg_temp.u('cc', 9626)) || '{"reason":"Three pieces remained."}'), pg_temp.complete(9626); SET CONSTRAINTS ALL IMMEDIATE$$, 'T164 completes a short load with its deviation');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9627, 9601, 9602, 9601, ARRAY[9601], 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample awaits its decision at this step', 'T156 T232 refuses a next pass before the decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.loaded_run(9623, 9601, 9602, 9601, ARRAY[9607], 1, 'planned'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T666 plans a load over a piece that an end is about to fail');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decide(9600 + number, 9601, 9602, 9601, 9600 + number, 1, 'loop', '{"outcome_id":"again"}') FROM generate_series(1, 2) number; SELECT pg_temp.decide(9600 + number, 9601, 9602, 9601, 9600 + number, 1, 'loop', '{"outcome_id":"done"}') FROM generate_series(3, 6) number; SELECT pg_temp.decide(9607, 9601, 9602, 9601, 9607, 1, 'loop', '{"outcome_id":"failed","note":"The piece broke."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T195 the dried pieces are decided one by one');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S4.1 2:S4.1 3:S5.1 4:S5.1 5:S5.1 6:S5.1 7:S8.1 8:S0.1 9:S0.1 10:S0.1', 'T241 each decision moves its piece alone');
SELECT throws_ok($$SELECT pg_temp.set_status(9623, 'in_progress'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at this step', 'T666 refuses starting the plan over the piece that failed since');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.set_status(9623, 'aborted');
SELECT throws_ok($$SELECT pg_temp.loaded_run(9627, 9601, 9602, 9601, ARRAY[9607]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample failed at this step', 'T237 refuses a run over a failed piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9627, 9601, 9602, 9601, ARRAY[9601], 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009627 takes a sample at pass 1 of step b3000000-0000-7000-8000-000000009602, whose next pass is 2', 'T667 refuses the pass a piece already went through');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9627, 9601, 9603, 9601, ARRAY[9603, 9604, 9605]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009627 takes a sample before every sample of its batch closed at the predecessor steps', 'T169 refuses a plate while other pieces are on their way');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT next_day;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'writer');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$SELECT pg_temp.sampled_run(9600 + number + 30, 9601, 9601, 9601, 9600 + number, 9601), pg_temp.complete(9600 + number + 30) FROM generate_series(8, 10) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T167 a colleague weighs the remaining pieces the next day');
SELECT results_eq($$SELECT performed_by_id, now() - started_at, count(*) FROM procedures WHERE step_id = pg_temp.u('b3', 9601) AND parent_procedure_id = pg_temp.u('cc', 9601) GROUP BY performed_by_id, started_at ORDER BY performed_by_id$$,
  $$VALUES ('10000000-0000-7000-8000-000000000001'::UUID, interval '1 day', 7::BIGINT), ('10000000-0000-7000-8000-000000000002', interval '0', 3)$$, 'T167 keeps who weighed each piece and when');
ROLLBACK TO next_day;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9600 + number + 30, 9601, 9601, 9601, 9600 + number, 9601), pg_temp.complete(9600 + number + 30) FROM generate_series(8, 10) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'the remaining pieces are weighed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.loaded_run(9628, 9601, 9602, 9601, ARRAY[9608, 9609]); SELECT pg_temp.element(9628, 9601, 3), pg_temp.element(9628, 9602, 4), pg_temp.loaded_sample(9628, 9601, 9601, 9601, 2), pg_temp.loaded_sample(9628, 9602, 9601, 9601, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T159 T195 T649 T667 loads two pieces at their first pass beside two at their second');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S2.2 2:S2.2 3:S5.1 4:S5.1 5:S5.1 6:S5.1 7:S8.1 8:S2.1 9:S2.1 10:S1.1', 'T159 T667 reads the pass of each piece from its load');
SELECT is((SELECT iteration FROM procedures WHERE id = pg_temp.u('cc', 9628)), 1::BIGINT, 'T649 keeps the first pass on the run of a mixed load');
SELECT lives_ok($$SELECT pg_temp.set_status(9621, 'aborted'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T666 aborts the second plan');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9602), '1:S2.2 2:S2.2 3:S5.1 4:S5.1 5:S5.1 6:S5.1 7:S8.1 8:S2.1 9:S2.1 10:S1.1', 'T666 leaves every piece where it stood when a plan is aborted');
SELECT throws_ok($$SELECT pg_temp.complete(9601)$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009601 has children that are still open', 'a parent stays open over an open load');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.record(9693, 9628, 96021, 1, '{"float_value":5000}');
SELECT lives_ok($$SELECT pg_temp.complete(9628); SET CONSTRAINTS ALL IMMEDIATE$$, 'the mixed load completes');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT string_agg(format('%s.%s:%s', right(held.sample_asset_id::TEXT, 3)::INTEGER - 600, held.iteration, stored.float_value), ' ' ORDER BY held.sample_asset_id, held.iteration) FROM frame_values held
    JOIN public.values stored ON (stored.resource_id, stored.id) = (held.value_resource_id, held.value_id) WHERE held.procedure_id = pg_temp.u('cc', 9601) AND held.variable_id = pg_temp.u('b1', 96041)),
  '1.1:3000 1.2:5000 2.1:3000 2.2:5000 3.1:3000 4.1:3000 5.1:4000 6.1:4000 7.1:4000 8.1:5000 9.1:5000', 'T161 reads for each piece and pass the speed of the load that held it');
SELECT throws_ok($$SELECT pg_temp.complete(9601)$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009601 completes with a sample still open at step b3000000-0000-7000-8000-000000009602', 'T167 refuses completing the parent before every piece closed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decide(9610 + number, 9601, 9602, 9601, 9600 + number, CASE WHEN number < 3 THEN 2 ELSE 1 END, 'loop', '{"outcome_id":"done"}') FROM unnest(ARRAY[1, 2, 8, 9]) number; SELECT pg_temp.decide(9620, 9601, 9602, 9601, 9610, 1, 'failure', '{"failed":true,"note":"The piece was lost."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the last pieces are done and one is lost');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9603), '1:S1.1 2:S1.1 3:S1.1 4:S1.1 5:S1.1 6:S1.1 7:S0.1 8:S1.1 9:S1.1 10:S0.1', 'T169 hands on every piece but the failed ones');
SAVEPOINT plates;
CREATE FUNCTION pg_temp.regroup(run INTEGER, variable INTEGER, pieces INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(9989, run, variable, 2, '{}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9989)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || '{"version":2,"reason":"The batch changed.","flips_decisions":false}');
  SELECT pg_temp.element(9989, 9600 + piece, place::INTEGER) FROM unnest(pieces) WITH ORDINALITY listed(piece, place)
$$;
SAVEPOINT plate;
SELECT lives_ok($$SELECT pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, 'T143 T580 T581 add a piece before any plate was read');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9601, 9603), '1:S1.1 2:S1.1 3:S1.1 4:S1.1 5:S1.1 6:S1.1 7:S0.1 8:S1.1 9:S1.1 10:S0.1 11:S0.1', 'T580 and T581 let the added piece hold no reading of the others back until a plate starts');
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009629 takes a sample before every sample of its batch closed at the predecessor steps', 'T143 T580 T581 let the plate wait for the added piece');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO plate;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decide(9680, 9601, 9603, 9601, 9601, 1, 'skip', '{"note":"The well is dirty."}'), pg_temp.decide(9681, 9601, 9603, 9601, 9602, 1, 'failure', '{"failed":true,"note":"It leaked."}'), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, 'T587 and T588 add a piece after one was skipped and one failed without a plate');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9603, 9604, 9608]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009629 takes a sample before every sample of its batch closed at the predecessor steps', 'T587 T588 let the plate wait for the added piece beside a skipped and a failed one');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO plate;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Batch step already started', 'T143 T582 refuses adding a piece once another is being read');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]), pg_temp.complete(9629), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Batch step already started', 'T583 refuses adding a piece once another awaits its decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]), pg_temp.complete(9629); SELECT pg_temp.decide(9680, 9601, 9603, 9601, 9601, 1, 'loop', '{"outcome_id":"again"}'), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Batch step already started', 'T584 refuses adding a piece once another is read again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]), pg_temp.complete(9629); SELECT pg_temp.decide(9680, 9601, 9603, 9601, 9601, 1, 'loop', '{"outcome_id":"done"}'), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Batch step already started', 'T585 refuses adding a piece once another is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9601, 9603, 9608]), pg_temp.set_status(9629, 'aborted'), pg_temp.regroup(9601, 96040, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Batch step already started', 'T586 refuses adding a piece once another was on an aborted plate');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO plates;
SET CONSTRAINTS ALL DEFERRED;
RELEASE SAVEPOINT plates;
SELECT lives_ok($$SELECT pg_temp.loaded_run(9629, 9601, 9603, 9601, ARRAY[9609, 9601, 9603, 9608]), pg_temp.loaded_run(9630, 9601, 9603, 9601, ARRAY[9602, 9604, 9605, 9606]); SET CONSTRAINTS ALL IMMEDIATE$$, 'T162 T166 T169 T195 regroup the pieces into plates once each closed or failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.decide(9631, 9601, 9603, 9601, 9601, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.decide(9632, 9601, 9603, 9601, 9603, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.complete(9629); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Load below its minimum count fails its run', 'T146 T165 T646 refuse completing a plate left with two pieces of three');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT strict_plate;
SELECT lives_ok($$SELECT pg_temp.decide(9631, 9601, 9603, 9601, 9601, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.decide(9632, 9601, 9603, 9601, 9603, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.set_status(9629, 'failed'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T165 T645 fail a strict plate left with two pieces of three');
SELECT is(pg_temp.situations(9601, 9603), '1:S8.1 2:S2.1 3:S8.1 4:S2.1 5:S2.1 6:S2.1 7:S0.1 8:S6.1 9:S6.1 10:S0.1', 'T165 T645 free the two pieces that remain on the failed plate and keep the others failed');
ROLLBACK TO strict_plate;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decide(9631, 9601, 9603, 9601, 9601, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.complete(9629), pg_temp.complete(9630); SET CONSTRAINTS ALL IMMEDIATE$$, 'T449 and T646 complete a plate of four that loses one');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decide(9633, 9601, 9603, 9601, 9603, 1, 'failure', '{"failed":true,"note":"The well leaked."}'), pg_temp.decide(9634, 9601, 9603, 9601, 9608, 1, 'failure', '{"failed":true,"note":"The well leaked."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T646 keeps a completed plate when pieces fail later');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.decide(9640 + number, 9601, 9603, 9601, 9600 + number, 1, 'loop', '{"outcome_id":"done"}') FROM unnest(ARRAY[2, 4, 5, 6, 9]) number;
SELECT lives_ok($$SELECT pg_temp.complete(9601); SET CONSTRAINTS ALL IMMEDIATE$$, 'T167 completes the parent once every piece closed or failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.record(9603, 9602, 96040, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9602)) || pg_temp.key('procedure', pg_temp.u('cc', 9602)) || pg_temp.key('variable', pg_temp.u('b1', 96040)) || '{"version":2,"reason":"Seven pieces went elsewhere.","flips_decisions":false}'); SELECT pg_temp.element(9603, 9600 + number, number) FROM generate_series(1, 3) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'a new version of the batch keeps three pieces');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9602, 9601), '1:S1.1 2:S1.1 3:S1.1', 'a piece without a history leaves with the version that drops it');
-- Decisions of a protocol that weighs pieces, grinds each by hand or by mill, dries it in passes, stores its extract and photographs it.
SAVEPOINT decisions;
CREATE FUNCTION pg_temp.rule_read(number INTEGER, rule INTEGER, template INTEGER, read_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_template_rule_reads', pg_temp.entity(pg_temp.u('b5', number)) || pg_temp.key('procedure_template', pg_temp.u('cb', template))
    || pg_temp.key('rule', pg_temp.u('b2', rule)) || jsonb_build_object('name', read_name))
$$;
-- Decides on a piece of run 9801. `place` is the step, 2 for grinding and 3 for drying.
CREATE FUNCTION pg_temp.settle(number INTEGER, place INTEGER, piece INTEGER, kind TEXT, outcome JSONB, reason TEXT DEFAULT NULL, pass BIGINT DEFAULT 1, attempt INTEGER DEFAULT 1,
    installed BOOLEAN DEFAULT FALSE) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', 9800 + number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9801)) || pg_temp.key('parent_template', pg_temp.u('cb', 9807))
    || pg_temp.key('step', pg_temp.u('b3', 9800 + place)) || pg_temp.key('for_each_value', pg_temp.u('a1', 9801)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9800 + piece))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', attempt, 'override_reason', reason, 'decided_at', now())
    || CASE WHEN installed THEN pg_temp.key('decided_by_installation', pg_temp.u('f2', 1)) ELSE '{"decided_by_id":"10000000-0000-7000-8000-000000000001"}' END);
  SELECT pg_temp.insert_row(format('procedure_%s_decisions', kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', 9800 + number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9801)) || outcome)
$$;
-- The outcome of a grinding decision, by hand (9802) or by mill (9803).
CREATE FUNCTION pg_temp.grinding(chosen INTEGER, proposed INTEGER DEFAULT NULL) RETURNS JSONB LANGUAGE sql AS $$
  SELECT pg_temp.key('step', pg_temp.u('b3', 9802)) || pg_temp.key('parent_template', pg_temp.u('cb', 9807)) || pg_temp.key('chosen_template', pg_temp.u('cb', chosen))
    || CASE WHEN proposed IS NULL THEN '{}' ELSE pg_temp.key('proposed_template', pg_temp.u('cb', proposed)) END
$$;
CREATE FUNCTION pg_temp.decision_input(number INTEGER, decision INTEGER, read_name TEXT, form JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 9800 + number)) || pg_temp.key('decision', pg_temp.u('de', 9800 + decision))
    || pg_temp.key('parent_procedure', (SELECT decided.parent_procedure_id FROM procedure_decisions decided WHERE decided.id = pg_temp.u('de', 9800 + decision)))
    || jsonb_build_object('read_name', read_name) || form)
$$;
CREATE FUNCTION pg_temp.stored(value INTEGER, run INTEGER) RETURNS JSONB LANGUAGE sql AS $$
  SELECT pg_temp.key('value', pg_temp.u('a1', value)) || pg_temp.key('value_resource', pg_temp.u('cc', run))
$$;
CREATE FUNCTION pg_temp.unwritten(variable INTEGER) RETURNS JSONB LANGUAGE sql AS $$
  SELECT pg_temp.key('unwritten_variable', pg_temp.u('b1', variable)) || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 9807))
$$;
CREATE FUNCTION pg_temp.flagged() RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s by %s', right(flag.decision_id::TEXT, 4), right(flag.value_id::TEXT, 4)), ', ' ORDER BY flag.decision_id, flag.value_id) FROM procedure_decision_flags flag
    JOIN procedure_decisions decision ON decision.id = flag.decision_id WHERE decision.parent_procedure_id = pg_temp.u('cc', 9801)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'fragment ' || number, pg_temp.u('d2', 2)) FROM generate_series(9801, 9812) number;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9801, 'weigh a fragment'), (9802, 'grind by hand'), (9803, 'grind by mill'), (9804, 'dry a fragment'), (9805, 'store an extract'),
    (9806, 'photograph a fragment'), (9807, 'prepare fragments')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(98010, 9801, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98011, 9801, 'mass', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000}'), pg_temp.variable(98012, 9801, 'extract', 'output', '{"value_kind_id":"asset","storage_id":"asset","role_id":"produced","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(98020, 9802, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98030, 9803, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98040, 9804, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98041, 9804, 'moisture', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}');
  SELECT pg_temp.variable(98050, 9805, 'extract', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98051, 9805, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98060, 9806, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.collection(98070, 9807, 'batch'), pg_temp.variable(98071, 9807, 'mass', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000}'), pg_temp.variable(98072, 9807, 'extract', 'local', '{"value_kind_id":"asset","storage_id":"asset","role_id":"produced","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.variable(98073, 9807, 'moisture', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}'), pg_temp.variable(98074, 9807, 'observation', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (SELECT pg_temp.u('cb', number) FROM generate_series(9801, 9806) number);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9800 + place), pg_temp.u('cb', 9807), pg_temp.u('cb', template), name, place - 1)
    FROM (VALUES (1, 9801, 'weigh'), (2, 9802, 'grind'), (3, 9804, 'dry'), (4, 9805, 'store'), (5, 9806, 'photograph')) steps(place, template, name);
  SELECT pg_temp.new_alternative(pg_temp.u('b3', 9802), pg_temp.u('cb', 9803), 1);
  SELECT pg_temp.new_edge(pg_temp.u('b3', earlier), pg_temp.u('b3', later)) FROM (VALUES (9801, 9802), (9802, 9803), (9801, 9804), (9801, 9805)) edges(earlier, later);
  RESET ROLE;
  SELECT pg_temp.new_rule(pg_temp.u('b2', 9801), pg_temp.u('cb', 9807), 'mass < 50'), pg_temp.new_rule(pg_temp.u('b2', 9802), pg_temp.u('cb', 9807), 'moisture > 10'),
    pg_temp.new_rule(pg_temp.u('b2', 9803), pg_temp.u('cb', 9807), 'now > weighed or observation > 5');
  SELECT pg_temp.rule_read(9801, 9801, 9807, 'mass'), pg_temp.rule_read(9802, 9802, 9807, 'moisture'), pg_temp.rule_read(9803, 9803, 9807, 'now'), pg_temp.rule_read(9804, 9803, 9807, 'observation');
  SELECT pg_temp.alternative_rule(pg_temp.u('b3', 9802), 0, pg_temp.u('b2', 9801));
  SELECT pg_temp.iterate(9807, 9801, 98070);
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 98070), waits_for_batch = FALSE WHERE parent_template_id = pg_temp.u('cb', 9807);
  UPDATE procedure_template_steps SET repeated = TRUE, decision_overridable = FALSE, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001', decision_rule_id = pg_temp.u('b2', 9802),
    failure_rule_namespace_id = '30000000-0000-7000-8000-000000000001', failure_rule_id = pg_temp.u('b2', 9803) WHERE id = pg_temp.u('b3', 9803);
  SELECT pg_temp.bind(9800 + number, step, child, parent) FROM (VALUES (1, 9801, 98010, 98070), (2, 9801, 98011, 98071), (3, 9801, 98012, 98072), (4, 9802, 98020, 98070), (5, 9802, 98030, 98070),
    (6, 9803, 98040, 98070), (7, 9803, 98041, 98073), (8, 9804, 98050, 98072), (9, 9804, 98051, 98070), (10, 9805, 98060, 98070)) bindings(number, step, child, parent);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9807);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9801), pg_temp.u('cb', 9807), 'planned', NULL, NULL);
  SET LOCAL ROLE authenticated; UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '40 minutes' WHERE id = pg_temp.u('cc', 9801); RESET ROLE;
  SELECT pg_temp.record(9801, 9801, 98070, 1, '{}');
  SELECT pg_temp.element(9801, 9800 + number, number) FROM generate_series(1, 8) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'a protocol weighs, grinds, dries, stores and photographs eight fragments');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9810 + number, 9801, 9801, 9801, 9800 + number, 9801, 1, 'in_progress', now() - interval '40 minutes'), pg_temp.record(9810 + number, 9810 + number, 98011, 1, jsonb_build_object('float_value', number * 20)),
    pg_temp.record(9820 + number, 9810 + number, 98012, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2))), pg_temp.complete(9810 + number) FROM generate_series(1, 6) number;
  SELECT pg_temp.settle(70, 1, 7, 'skip', '{"note":"The balance broke."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'six fragments are weighed and the seventh skips the weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9831, 9801, 9802, 9802, 9801, 9801); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009831 takes a sample through an alternative step without its branch decision', 'T230 refuses grinding a fragment no branch decision names');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9804, 9802), 'The mill is taken.'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_branch_decisions_chosen_template_fkey"%', 'T189 refuses choosing a template that is no alternative');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9802, 9804), 'The mill is taken.'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_branch_decisions_proposed_template_fkey"%', 'T189 refuses proposing a template that is no alternative');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9803, 9802)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision override requires a reason', 'T190 refuses another grinding without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9802), 'Both would do.'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision requires its proposal', 'T459 refuses a choice without a proposal once the mass is written');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(1, 2, 7, 'branch', pg_temp.grinding(9802)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision override requires a reason', 'T459 refuses a choice without a proposal nor a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(1, 2, 9, 'branch', pg_temp.grinding(9802, 9802)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision element is outside its frame', 'T163 refuses a decision on a fragment outside the batch');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9802, 9802), NULL, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_attempt_failure_only"%', 'T461 refuses a second attempt at a branch decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(1, 3, 1, 'loop', '{"outcome_id":"done","proposed_outcome_id":"done"}', NULL, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_attempt_failure_only"%', 'T461 refuses a second attempt at a loop decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(1, 5, 1, 'skip', '{}', NULL, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_attempt_failure_only"%', 'T461 refuses a second attempt at a skip');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(1, 2, 1, 'branch', pg_temp.grinding(9802, 9802)), pg_temp.settle(2, 2, 2, 'branch', pg_temp.grinding(9803, 9802), 'The fragment is hard.'), pg_temp.settle(3, 2, 3, 'branch', pg_temp.grinding(9803, 9803)),
    pg_temp.settle(4, 2, 4, 'branch', pg_temp.grinding(9802, 9803), 'The mill warmed up.', 1, 1, TRUE), pg_temp.settle(5, 2, 5, 'branch', pg_temp.grinding(9803, 9803)), pg_temp.settle(6, 2, 6, 'branch', pg_temp.grinding(9803, 9803)),
    pg_temp.settle(7, 2, 7, 'branch', pg_temp.grinding(9802), 'The fragment was never weighed.'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T189 T190 T192 T194 T196 T459 T461 choose the grinding of each fragment, by proposal, by a person, by an installation and by hand');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(8, 2, 1, 'branch', pg_temp.grinding(9802, 9802)); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_sample_pass_kind_attempt_key"%', 'T194 refuses a second choice for one fragment');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9831, 9801, 9802, 9802, 9802, 9801); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009831 takes a sample through an alternative step without its branch decision', 'T196 refuses grinding a fragment by the alternative it did not take');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9830 + number, 9801, 9802, CASE WHEN number IN (1, 4, 7) THEN 9802 ELSE 9803 END, 9800 + number, 9801), pg_temp.complete(9830 + number) FROM generate_series(1, 7) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T196 T230 grinds each fragment by its own alternative');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9841, 9801, 9804, 9805, 9807, 9801); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample lacks the asset of a skipped step', 'T460 refuses storing the extract of a fragment that skipped the weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9841, 9801, 9804, 9805, 9801, 9801), pg_temp.sampled_run(9847, 9801, 9805, 9806, 9807, 9801); SET CONSTRAINTS ALL IMMEDIATE$$, 'T460 stores the extract of a weighed fragment and photographs the one that skipped');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.decision_input(1, 1, 'mass', '{}'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decision_inputs_one_form"%', 'T455 refuses an input without a form');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.decision_input(1, 1, 'mass', pg_temp.stored(9811, 9811) || jsonb_build_object('now_instant', now())); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decision_inputs_one_form"%', 'T455 refuses an input in two forms');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.decision_input(1, 1, 'mass', pg_temp.stored(9899, 9811)); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decision_inputs_value_fkey"%', 'T188 and T200 refuse an input naming no stored version');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.decision_input(1, 1, 'mass', pg_temp.unwritten(98071)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Unwritten read names a written variable', 'T457 refuses an unwritten read of the mass the fragment has');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decision_input(1, 1, 'mass', pg_temp.stored(9811, 9811)), pg_temp.decision_input(7, 7, 'mass', pg_temp.unwritten(98071)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T188 T200 T455 T457 store the version read and the read that found none');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(11, 3, number, 'failure', '{"failed":true,"proposed_failed":true}') FROM (VALUES (6)) late(number); SET CONSTRAINTS ALL IMMEDIATE$$, 'T197 T198 T200 T305 confirms a proposed failure');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(12, 3, 5, 'failure', '{"failed":false,"proposed_failed":true}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision override requires a reason', 'T198 refuses declining a proposed failure without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(12, 3, 5, 'failure', '{"failed":false,"proposed_failed":true}', 'It was kept cold.', 1, 1, TRUE); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009801 decides otherwise than the rule of its step proposes, which the step does not allow', 'T192 refuses an installation overriding a step that forbids it');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(12, 3, 5, 'failure', '{"failed":true,"note":"It broke."}', NULL, 1, 3); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Failure attempt follows no previous attempt', 'T462 refuses a third attempt without a second');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(12, 3, 5, 'failure', '{"failed":false,"proposed_failed":true}', 'It was kept cold.'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T198 declines a proposed failure with a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.decision_input(12, 12, 'now', jsonb_build_object('now_instant', now() + interval '5 minutes 1 second')); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Instant exceeds clock tolerance', 'T456 refuses a now past the tolerance of the server');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decision_input(12, 12, 'now', jsonb_build_object('now_instant', now() + interval '5 minutes')), pg_temp.decision_input(11, 11, 'now', jsonb_build_object('now_instant', now() - interval '3 days')), pg_temp.decision_input(13, 12, 'observation', pg_temp.unwritten(98074)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T197 T305 T455 T456 record the now of the device beside a decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(13, 3, 5, 'failure', '{"failed":true}', NULL, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_failure_decisions_manual_note"%', 'T199 refuses a failure by hand without a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.flagged(), NULL, 'no decision is flagged while its reads stand');
SELECT lives_ok($$SELECT pg_temp.record(9850, 9801, 98074, 1, '{"float_value":7}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the parent run records its observation');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.flagged(), '9812 by 9850', 'T458 flags the decision whose unwritten read was written since');
SELECT throws_ok($$SELECT pg_temp.decision_input(14, 11, 'observation', pg_temp.unwritten(98074)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Unwritten read names a written variable', 'T457 refuses an unwritten read of a value the whole batch shares');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.insert_row('procedure_decision_evaluations', pg_temp.entity(pg_temp.u('e1', 9812)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9801)) || pg_temp.key('decision', pg_temp.u('de', 9812)) || pg_temp.key('step', pg_temp.u('b3', 9803))
    || pg_temp.key('parent_template', pg_temp.u('cb', 9807)) || pg_temp.stored(9850, 9801) || jsonb_build_object('failed', false, 'confirmed_by_id', '10000000-0000-7000-8000-000000000001', 'confirmed_at', now())); SET CONSTRAINTS ALL IMMEDIATE$$, 'an evaluation answers the observation');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.flagged(), NULL, 'T458 clears the flag an evaluation answered');
SELECT lives_ok($$SELECT pg_temp.record(9851, 9811, 98011, 2, '{"float_value":21}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9851)) || pg_temp.key('procedure', pg_temp.u('cc', 9811))
    || pg_temp.key('variable', pg_temp.u('b1', 98011)) || '{"version":2,"reason":"The tare was off.","flips_decisions":false}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the mass of the first fragment is corrected');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.flagged(), '9801 by 9851', 'T178 T458 flags the decision that read the corrected mass');
SELECT lives_ok($$SELECT pg_temp.settle(13, 3, 5, 'failure', '{"failed":true,"note":"It fell on the floor."}', NULL, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T199 and T462 fail by hand a fragment whose proposal was declined');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT waiting_times;
SELECT lives_ok($$SELECT pg_temp.settle(51, 3, 3, 'failure', '{"failed":false,"proposed_failed":false}'), pg_temp.settle(52, 3, 4, 'failure', '{"failed":true,"proposed_failed":true}'),
    pg_temp.decision_input(51, 51, 'now', jsonb_build_object('now_instant', now() - interval '20 minutes')), pg_temp.decision_input(52, 52, 'now', jsonb_build_object('now_instant', now())); SET CONSTRAINTS ALL IMMEDIATE$$, 'T197 stores the outcome of the time rule after 20 and after 40 minutes');
SELECT results_eq($$SELECT input.now_instant - weighing.started_at, state.situation_id::TEXT FROM procedure_decision_inputs input JOIN procedure_decisions decision ON decision.id = input.decision_id
    JOIN procedures weighing ON (weighing.parent_procedure_id, weighing.for_each_asset_id, weighing.step_id) = (decision.parent_procedure_id, decision.for_each_asset_id, pg_temp.u('b3', 9801))
    JOIN sample_step_states state ON (state.parent_procedure_id, state.step_id, state.asset_id) = (decision.parent_procedure_id, decision.step_id, decision.for_each_asset_id)
    WHERE decision.id IN (pg_temp.u('de', 9851), pg_temp.u('de', 9852)) ORDER BY 1$$,
  $$VALUES (interval '20 minutes', 'S1'), (interval '40 minutes', 'S8')$$, 'T197 fails the fragment that waited 40 minutes and keeps the one that waited 20');
ROLLBACK TO waiting_times;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9860 + number, 9801, 9803, 9804, 9800 + number, 9801), pg_temp.record(9860 + number, 9860 + number, 98041, 1, jsonb_build_object('float_value', number * 10)), pg_temp.complete(9860 + number) FROM generate_series(1, 4) number;
  SELECT pg_temp.sampled_run(9867, 9801, 9803, 9804, 9807, 9801); SET CONSTRAINTS ALL IMMEDIATE$$, 'four fragments dry and a fifth is still drying');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT two_kinds;
SELECT lives_ok($$SELECT pg_temp.settle(53, 3, 2, 'failure', '{"failed":false,"proposed_failed":true}', 'It was kept cold.'), pg_temp.settle(54, 3, 2, 'loop', '{"outcome_id":"done","proposed_outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T194 decides the failure and the end of one pass of a fragment');
SELECT results_eq($$SELECT decision_kind_id::TEXT FROM procedure_decisions WHERE parent_procedure_id = pg_temp.u('cc', 9801) AND step_id = pg_temp.u('b3', 9803) AND for_each_asset_id = pg_temp.u('da', 9802) AND iteration = 1 ORDER BY id$$,
  $$VALUES ('failure'), ('loop')$$, 'T194 keeps both kinds of decision of one fragment and pass');
ROLLBACK TO two_kinds;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(21, 3, 1, 'loop', '{"outcome_id":"again","proposed_outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision override requires a reason', 'T191 T247 refuses another pass without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(21, 3, 1, 'loop', '{"outcome_id":"again","proposed_outcome_id":"done"}', 'It feels wet.', 1, 1, TRUE); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009801 decides otherwise than the rule of its step proposes, which the step does not allow', 'T192 T247 refuses an installation repeating a pass its step calls done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.settle(21, 3, 1, 'loop', '{"outcome_id":"done"}', 'It feels dry.'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision requires its proposal', 'T459 refuses a loop decision without a proposal once the moisture is written');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.settle(21, 3, 1, 'loop', '{"outcome_id":"failed","proposed_outcome_id":"done"}', 'It burnt.'); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_loop_decisions_failed_note"%', 'T193 refuses a failed outcome without a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(21, 3, 1, 'loop', '{"outcome_id":"again","proposed_outcome_id":"done"}', 'It feels wet.'), pg_temp.settle(22, 3, 2, 'loop', '{"outcome_id":"done","proposed_outcome_id":"done"}'),
    pg_temp.settle(23, 3, 3, 'loop', '{"outcome_id":"failed","proposed_outcome_id":"again","note":"It burnt."}', 'Nothing is left.'), pg_temp.settle(24, 3, 4, 'loop', '{"outcome_id":"again","proposed_outcome_id":"again"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T191 T193 T194 T195 T247 T461 repeat two fragments, finish one and fail one');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT reads;
CREATE FUNCTION pg_temp.amend(number INTEGER, run INTEGER, variable INTEGER, version INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(number, run, variable, version, '{"float_value":33}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', version, 'reason', 'The tare was off.', 'flips_decisions', false))
$$;
CREATE FUNCTION pg_temp.fragments() RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s:%s.%s', right(state.asset_id::TEXT, 1), state.situation_id, state.iteration), ' ' ORDER BY state.asset_id) FROM sample_step_states state
    WHERE state.parent_procedure_id = pg_temp.u('cc', 9801) AND state.step_id = pg_temp.u('b3', 9803)
$$;
SELECT is(pg_temp.fragments(), '1:S4.1 2:S5.1 3:S8.1 4:S4.1 5:S8.1 6:S8.1 7:S2.1 8:S0.1', 'T305 the decided fragments are to dry again, done or failed');
SELECT throws_ok($$SELECT pg_temp.decision_input(21, 21, 'moisture', pg_temp.unwritten(98073)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Unwritten read names a written variable', 'T248 checks the read of an uploaded decision on a fragment to dry again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.decision_input(22, 22, 'moisture', pg_temp.unwritten(98073)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Unwritten read names a written variable', 'T249 checks the read of an uploaded decision on a fragment that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.decision_input(23, 23, 'moisture', pg_temp.unwritten(98073)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Unwritten read names a written variable', 'T250 checks the read of an uploaded decision on a fragment that failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.decision_input(20 + number, 20 + number, 'moisture', pg_temp.stored(9860 + number, 9860 + number)) FROM generate_series(1, 3) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T248, T249 and T250 store what the three uploaded decisions read');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.amend(9880 + number, 9860 + number, 98041, 2) FROM generate_series(1, 3) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T255, T256 and T258 correct the moisture of a fragment to dry again, one done and one failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.flagged(), '9801 by 9851, 9821 by 9881, 9822 by 9882, 9823 by 9883', 'T255, T256 and T258 flag the decision that read each corrected moisture');
SELECT lives_ok($$SELECT pg_temp.settle(41, 3, 4, 'failure', '{"failed":false,"proposed_failed":true}', 'It was kept cold.', 2), pg_temp.settle(42, 3, 1, 'failure', '{"failed":true,"proposed_failed":true}', NULL, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T306 declines and confirms a proposed failure before the next pass');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.fragments(), '1:S8.1 2:S5.1 3:S8.1 4:S4.1 5:S8.1 6:S8.1 7:S2.1 8:S0.1', 'T306 fails the confirmed fragment and leaves the declined one');
SELECT lives_ok($$SELECT pg_temp.decision_input(42, 42, 'observation', pg_temp.stored(9850, 9801)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T306 stores what the rule read for the confirmed failure');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT stored.float_value FROM procedure_decision_inputs input JOIN public.values stored ON (stored.resource_id, stored.id) = (input.value_resource_id, input.value_id) WHERE input.decision_id = pg_temp.u('de', 9842)), 7::DOUBLE PRECISION, 'T306 keeps the observation as the cause of the failure');
SELECT lives_ok($$SELECT pg_temp.sampled_run(9874, 9801, 9803, 9804, 9804, 9801, 2), pg_temp.amend(9884, 9814, 98011, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T253 corrects the mass of a fragment in an open run');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9874, 'aborted'), pg_temp.amend(9885, 9814, 98011, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T257 corrects the mass of a fragment whose run was aborted');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT aborted_pass;
SELECT lives_ok($$SELECT pg_temp.settle(43, 3, 4, 'failure', '{"failed":false,"proposed_failed":true}', 'It was kept cold.', 2, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T307 declines a proposed failure after an aborted run');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.fragments(), '1:S8.1 2:S5.1 3:S8.1 4:S6.2 5:S8.1 6:S8.1 7:S2.1 8:S0.1', 'T307 leaves the declined fragment for a new attempt');
SELECT lives_ok($$SELECT pg_temp.settle(44, 3, 4, 'failure', '{"failed":true,"proposed_failed":true}', NULL, 2, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T307 confirms a proposed failure after an aborted run');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.fragments(), '1:S8.1 2:S5.1 3:S8.1 4:S8.2 5:S8.1 6:S8.1 7:S2.1 8:S0.1', 'T307 fails the confirmed fragment');
ROLLBACK TO aborted_pass;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9875, 9801, 9803, 9804, 9804, 9801, 2), pg_temp.complete(9875), pg_temp.amend(9886, 9814, 98011, 4); SET CONSTRAINTS ALL IMMEDIATE$$, 'T254 corrects the mass of a fragment that awaits its decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9818, 9801, 9801, 9801, 9808, 9801), pg_temp.record(9818, 9818, 98011, 1, '{"float_value":160}'), pg_temp.record(9828, 9818, 98012, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2))), pg_temp.complete(9818), pg_temp.amend(9887, 9818, 98011, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T251 corrects the mass of a fragment that has not reached the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(8, 2, 8, 'branch', pg_temp.grinding(9803, 9803)), pg_temp.sampled_run(9838, 9801, 9802, 9803, 9808, 9801), pg_temp.complete(9838), pg_temp.amend(9888, 9818, 98011, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T252 corrects the mass of a fragment that is ready to dry');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.fragments(), '1:S8.1 2:S5.1 3:S8.1 4:S3.2 5:S8.1 6:S8.1 7:S2.1 8:S1.1', 'T251 T252 T253 T254 T257 T462 move no fragment by a correction');
SELECT is(pg_temp.flagged(), '9801 by 9851, 9821 by 9881, 9822 by 9882, 9823 by 9883', 'T251 T252 T253 T254 T257 flag no decision that did not read the corrected mass');
ROLLBACK TO reads;
SET CONSTRAINTS ALL DEFERRED;
RELEASE SAVEPOINT reads;
SELECT throws_ok($$SELECT pg_temp.sampled_run(9872, 9801, 9803, 9804, 9802, 9801, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample is closed at this step', 'T195 refuses another pass of a finished fragment');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(9871, 9801, 9803, 9804, 9801, 9801, 2), pg_temp.complete(9871); SET CONSTRAINTS ALL IMMEDIATE$$, 'the first fragment dries a second time without its moisture');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(25, 3, 1, 'loop', '{"outcome_id":"done"}', 'The probe failed, and it feels dry.', 2), pg_temp.decision_input(25, 25, 'moisture', pg_temp.unwritten(98073)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T194 T459 decides by hand a pass without its moisture, although the pass before has one');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.settle(30, 1, 8, 'skip', '{"note":"The balance broke."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the last fragment skips the weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(9802, 9801, 98070, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9802)) || pg_temp.key('procedure', pg_temp.u('cc', 9801)) || pg_temp.key('variable', pg_temp.u('b1', 98070))
    || '{"version":2,"reason":"The last fragment went elsewhere.","flips_decisions":false}'); SELECT pg_temp.element(9802, 9800 + number, number) FROM generate_series(1, 7) number; SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Sample has a history in this run', 'T447 T590 refuses a batch that drops a fragment with a decision');
SET CONSTRAINTS ALL DEFERRED;
-- A protocol dries fragments in passes until their mass is stable, then stores them, and holds three steps for the room beside.
SAVEPOINT passes;
CREATE FUNCTION pg_temp.conclude_pass(number INTEGER, step INTEGER, piece INTEGER, pass BIGINT, kind TEXT, outcome JSONB, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', 9800 + number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9820)) || pg_temp.key('parent_template', pg_temp.u('cb', 9813))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', 9880)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9800 + piece))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', 1, 'override_reason', reason, 'decided_at', now(), 'decided_by_id', '10000000-0000-7000-8000-000000000001'));
  SELECT pg_temp.insert_row(format('procedure_%s_decisions', kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', 9800 + number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9820)) || outcome)
$$;
-- Dries a fragment at `pass` in the run numbered 98800 + 10 * fragment + pass, down to `reading`.
CREATE FUNCTION pg_temp.dry_pass(piece INTEGER, pass INTEGER, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.sampled_run(98800 + 10 * piece + pass, 9820, 9821, 9811, 9800 + piece, 9880, pass);
  SELECT pg_temp.record(98800 + 10 * piece + pass, 98800 + 10 * piece + pass, 98111, 1, jsonb_build_object('float_value', reading)) WHERE reading IS NOT NULL;
  SELECT pg_temp.record(98900 + 10 * piece + pass, 98800 + 10 * piece + pass, 98112, 1, '{"float_value":100}');
  SELECT pg_temp.complete(98800 + 10 * piece + pass)
$$;
CREATE FUNCTION pg_temp.reads(number INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s %s', variable.name, stored.float_value), ', ' ORDER BY variable.name, stored.float_value) FROM procedure_decision_frames held
    JOIN procedure_template_variables variable ON variable.id = held.variable_id JOIN public.values stored ON (stored.resource_id, stored.id) = (held.value_resource_id, held.value_id)
    WHERE held.id = pg_temp.u('de', 9800 + number) AND stored.float_value IS NOT NULL
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9811, 'dry and weigh'), (9812, 'air the room'), (9813, 'dry to a stable mass')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(98110, 9811, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))),
    pg_temp.variable(98111, 9811, 'mass', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}'),
    pg_temp.variable(98112, 9811, 'mass before', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"default_float":900,"nullable":true}'),
    pg_temp.variable(98120, 9812, 'temperature', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"K","minimum_float":0,"maximum_float":400,"nullable":true}'),
    pg_temp.variable(98121, 9812, 'duration', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"h","minimum_float":0,"maximum_float":24,"nullable":true}');
  SELECT pg_temp.collection(98130, 9813, 'batch'), pg_temp.variable(98131, 9813, 'mass', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}'),
    pg_temp.variable(98132, 9813, 'previous mass', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}');
  UPDATE procedure_template_variables SET previous_of_variable_namespace_id = namespace_id, previous_of_variable_id = pg_temp.u('b1', 98131) WHERE id = pg_temp.u('b1', 98132);
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9811), pg_temp.u('cb', 9812));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9821 + place), pg_temp.u('cb', 9813), pg_temp.u('cb', template), name, place)
    FROM (VALUES (0, 9811, 'dry'), (1, 9811, 'store'), (2, 9812, 'air'), (3, 9812, 'sweep'), (4, 9812, 'lock')) steps(place, template, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9821), pg_temp.u('b3', 9822)), pg_temp.new_edge(pg_temp.u('b3', 9823), pg_temp.u('b3', 9825));
  RESET ROLE;
  SELECT pg_temp.new_rule(pg_temp.u('b2', 9811), pg_temp.u('cb', 9813), 'previous mass - mass > 1'), pg_temp.new_rule(pg_temp.u('b2', 9812), pg_temp.u('cb', 9813), 'mass < 10');
  SELECT pg_temp.rule_read(9811, 9811, 9813, 'mass'), pg_temp.rule_read(9812, 9811, 9813, 'previous mass'), pg_temp.rule_read(9813, 9812, 9813, 'mass');
  SELECT pg_temp.iterate(9813, 9821, 98130);
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 98130), waits_for_batch = FALSE WHERE id = pg_temp.u('b3', 9822);
  UPDATE procedure_template_steps SET repeated = TRUE, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001', decision_rule_id = pg_temp.u('b2', 9811) WHERE id = pg_temp.u('b3', 9821);
  UPDATE procedure_template_steps SET failure_rule_namespace_id = '30000000-0000-7000-8000-000000000001', failure_rule_id = pg_temp.u('b2', 9812) WHERE id = pg_temp.u('b3', 9822);
  SELECT pg_temp.bind(9821, 9821, 98110, 98130), pg_temp.bind(9822, 9821, 98111, 98131), pg_temp.bind(9824, 9821, 98112, 98132), pg_temp.bind(9825, 9822, 98112, 98132), pg_temp.bind(9823, 9822, 98110, 98130);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9813);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9820), pg_temp.u('cb', 9813), 'in_progress', NULL, NULL), pg_temp.record(9880, 9820, 98130, 1, '{}');
  SELECT pg_temp.element(9880, 9800 + number, number) FROM generate_series(1, 3) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'T33 T668 a protocol dries three fragments to a stable mass');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9824), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 9820), pg_temp.u('b3', 9824)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T39 starts a step before the one placed ahead of it');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9825), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 9820), pg_temp.u('b3', 9825)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure cc000000-0000-7000-8000-000000009825 starts before a predecessor step closed', 'T39 refuses a step whose edge names an open step');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9823), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 9820), pg_temp.u('b3', 9823)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T39 starts the earlier placed step afterwards');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.dry_pass(1, 1, 100), pg_temp.dry_pass(2, 1, 500); SELECT pg_temp.conclude_pass(100, 9821, 1, 1, 'loop', '{"outcome_id":"again","proposed_outcome_id":"again"}'), pg_temp.conclude_pass(200, 9821, 2, 1, 'loop', '{"outcome_id":"again","proposed_outcome_id":"again"}');
  SELECT pg_temp.decision_input(100, 100, 'previous mass', pg_temp.key('unwritten_variable', pg_temp.u('b1', 98132)) || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 9813))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T57 finds no previous mass on the first pass');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.dry_pass(1, 2, 80), pg_temp.dry_pass(2, 2, 400); SELECT pg_temp.conclude_pass(101, 9821, 1, 2, 'loop', '{"outcome_id":"again","proposed_outcome_id":"again"}'), pg_temp.conclude_pass(201, 9821, 2, 2, 'loop', '{"outcome_id":"done","proposed_outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T238 two fragments dry a second time');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.reads(100), 'mass 100', 'T57 T441 reads the mass of the first pass alone');
SELECT is(pg_temp.reads(101), 'mass 80, previous mass 100', 'T57 reads the mass of the pass before');
SELECT is(pg_temp.reads(201), 'mass 400, previous mass 500', 'T57 reads the previous mass of each fragment');
SELECT throws_ok($$SELECT pg_temp.decision_input(101, 101, 'previous mass', pg_temp.key('unwritten_variable', pg_temp.u('b1', 98132)) || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 9813))); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Unwritten read names a written variable', 'T57 refuses finding no previous mass on the second pass');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.dry_pass(1, pass, CASE WHEN pass <> 4 THEN 80 - pass END), pg_temp.conclude_pass(99 + pass, 9821, 1, pass, 'loop', CASE WHEN pass = 7 THEN '{"outcome_id":"done","proposed_outcome_id":"done"}' ELSE '{"outcome_id":"again","proposed_outcome_id":"again"}' END::JSONB) FROM generate_series(3, 7) pass; SET CONSTRAINTS ALL IMMEDIATE$$, 'T56 dries a fragment seven times');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.reads(103), 'previous mass 77', 'T57 reads the pass before when this pass wrote no mass');
SELECT is(pg_temp.reads(104), 'mass 75', 'T57 reads no previous mass when the pass before wrote none');
SELECT is(pg_temp.reads(101), 'mass 80, previous mass 100', 'T57 keeps what an earlier decision read');
SELECT is((SELECT count(*) FROM procedure_decision_flags WHERE decision_id IN (pg_temp.u('de', 9900), pg_temp.u('de', 9901))), 0::BIGINT, 'T57 flags no decision because a later pass wrote a mass');
SELECT lives_ok($$SELECT pg_temp.conclude_pass(110, 9822, 1, 1, 'failure', '{"failed":false,"proposed_failed":false}'), pg_temp.conclude_pass(210, 9822, 2, 1, 'failure', '{"failed":false,"proposed_failed":false}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'two dried fragments are judged before the storing');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.reads(110), 'mass 73, previous mass 74', 'T58 reads the mass of the last pass after the loop');
SELECT is(pg_temp.reads(210), 'mass 400, previous mass 500', 'T58 reads the last pass of each fragment');
SELECT is((SELECT string_agg(format('%s:%s', right(procedure_id::TEXT, 2), coalesce(instructed_float::TEXT, 'none')), ' ' ORDER BY procedure_id) FROM instructed_values
    WHERE variable_id = pg_temp.u('b1', 98112)), '11:900 12:100 13:80 14:77 15:900 16:75 17:74 21:900 22:500', 'T669 instructs each pass with the mass of the pass before, or with the default where none was written');
SELECT lives_ok($$SELECT pg_temp.sampled_run(9899, 9820, 9822, 9811, 9801, 9880), pg_temp.record(9899, 9899, 98112, 1, '{"float_value":74}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the first fragment is stored');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT format('%s %s', instructed_float, deviates) FROM instructed_values WHERE procedure_id = pg_temp.u('cc', 9899)), '74 f', 'T669 instructs a later step with the mass before the last');
SAVEPOINT failed_reading;
SELECT lives_ok($$SELECT pg_temp.sampled_run(98831, 9820, 9821, 9811, 9803, 9880), pg_temp.record(99831, 98831, 98111, 1, '{"float_value":42}'), pg_temp.set_status(98831, 'failed'); SELECT pg_temp.sampled_run(98839, 9820, 9821, 9811, 9803, 9880), pg_temp.complete(98839);
  SELECT pg_temp.conclude_pass(130, 9821, 3, 1, 'loop', '{"outcome_id":"again"}', 'The balance was off.'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T645 dries a fragment again after a run that weighed it and failed');
SELECT is((SELECT float_value FROM public.values WHERE id = pg_temp.u('a1', 99831)), 42::DOUBLE PRECISION, 'T645 keeps the mass of the failed run');
SELECT is(pg_temp.reads(130), NULL, 'T645 lets no rule read the mass of the failed run');
ROLLBACK TO failed_reading;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.record(9889, 98817, 98111, 2, '{"float_value":60}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9889)) || pg_temp.key('procedure', pg_temp.u('cc', 98817))
    || pg_temp.key('variable', pg_temp.u('b1', 98111)) || '{"version":2,"reason":"The tare was off.","flips_decisions":false}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the last mass is corrected');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.reads(110), 'mass 60, mass 73, previous mass 74', 'T58 holds both versions of the last mass');
-- A protocol airs a fragment twice for the same fixed time, counts its passes and takes the mass in grams.
CREATE FUNCTION pg_temp.count_pass(number INTEGER, pass BIGINT, outcome JSONB, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9730)) || pg_temp.key('parent_template', pg_temp.u('cb', 9732))
    || pg_temp.key('step', pg_temp.u('b3', 9731)) || pg_temp.key('for_each_value', pg_temp.u('a1', 9730)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9801))
    || jsonb_build_object('decision_kind_id', 'loop', 'iteration', pass, 'attempt', 1, 'override_reason', reason, 'decided_at', now(), 'decided_by_id', '10000000-0000-7000-8000-000000000001'));
  SELECT pg_temp.insert_row('procedure_loop_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9730)) || outcome)
$$;
CREATE FUNCTION pg_temp.air_pass(run INTEGER, pass BIGINT, duration DOUBLE PRECISION, mass DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.sampled_run(run, 9730, 9731, 9731, 9801, 9730, pass);
  SELECT pg_temp.record(10 * run + 1, run, 97311, 1, jsonb_build_object('float_value', duration)), pg_temp.record(10 * run + 2, run, 97312, 1, jsonb_build_object('float_value', mass));
  SELECT pg_temp.complete(run)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9731), 'air and weigh'), pg_temp.new_template(pg_temp.u('cb', 9732), 'air twice and weigh');
  RESET ROLE;
  SELECT pg_temp.variable(97310, 9731, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))),
    pg_temp.variable(97311, 9731, 'duration', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"h","minimum_float":0,"maximum_float":24}'),
    pg_temp.variable(97312, 9731, 'mass', 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000}'),
    pg_temp.collection(97320, 9732, 'batch'), pg_temp.variable(97322, 9732, 'mass', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"g","minimum_float":0,"maximum_float":1000}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9731);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9731), pg_temp.u('cb', 9732), pg_temp.u('cb', 9731), 'air', 0);
  RESET ROLE;
  SELECT pg_temp.new_rule(pg_temp.u('b2', 9731), pg_temp.u('cb', 9732), 'iteration < 2'), pg_temp.rule_read(9731, 9731, 9732, 'iteration');
  SELECT pg_temp.iterate(9732, 9731, 97320);
  UPDATE procedure_template_steps SET repeated = TRUE, waits_for_batch = FALSE, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001', decision_rule_id = pg_temp.u('b2', 9731) WHERE id = pg_temp.u('b3', 9731);
  SELECT pg_temp.bind(9731, 9731, 97310, 97320), pg_temp.bind(9732, 9731, 97312, 97322);
  SELECT pg_temp.value(pg_temp.u('a1', 9731), pg_temp.u('b1', 97311), pg_temp.u('cb', 9732), 'procedure_template_argument_values', '{"float_value":6}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 9731)) || pg_temp.key('parent_template', pg_temp.u('cb', 9732)) || pg_temp.key('step', pg_temp.u('b3', 9731))
    || pg_temp.key('child_template', pg_temp.u('cb', 9731)) || pg_temp.key('child_variable', pg_temp.u('b1', 97311)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9732);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9730), pg_temp.u('cb', 9732), 'in_progress', NULL, NULL), pg_temp.record(9730, 9730, 97320, 1, '{}');
  SELECT pg_temp.element(9730, 9801, 1), pg_temp.air_pass(9732, 1, 6, 250);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a fragment is aired once under a fixed time');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.count_pass(9731, 1, '{"outcome_id":"again"}', 'It smells.'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Decision requires its proposal', 'T61 a rule reading the iteration alone always gives its proposal');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.count_pass(9731, 2, '{"outcome_id":"done","proposed_outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample awaits no decision at this step', 'T61 refuses a decision counting another pass than the current one');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.count_pass(9731, 1, '{"outcome_id":"again","proposed_outcome_id":"again"}'), pg_temp.air_pass(9733, 2, 7, 240);
  SELECT pg_temp.count_pass(9732, 2, '{"outcome_id":"done","proposed_outcome_id":"done"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T61 the second pass ends the airing');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT decision.iteration, rule.expression, taken.proposed_outcome_id FROM procedure_decisions decision JOIN procedure_loop_decisions taken USING (namespace_id, id)
    JOIN procedure_decision_rules ruled USING (namespace_id, id) JOIN procedure_template_rules rule ON (rule.namespace_id, rule.id) = (ruled.rule_namespace_id, ruled.rule_id)
    WHERE decision.parent_procedure_id = pg_temp.u('cc', 9730) ORDER BY decision.iteration$$,
  $$VALUES (1::BIGINT, 'iteration < 2', 'again'), (2, 'iteration < 2', 'done')$$, 'T61 each decision holds the iteration its rule reads');
SELECT results_eq($$SELECT run.iteration, told.instructed_float, told.deviates FROM instructed_values told JOIN procedures run ON run.id = told.procedure_id
    WHERE told.variable_id = pg_temp.u('b1', 97311) ORDER BY run.iteration$$, $$VALUES (1::BIGINT, 6::DOUBLE PRECISION, FALSE), (2, 6, TRUE)$$, 'T55 both passes are instructed by the fixed time of the step');
SELECT results_eq($$SELECT held.iteration, stored.float_value, written.unit, reading.unit FROM frame_values held JOIN public.values stored ON (stored.resource_id, stored.id) = (held.value_resource_id, held.value_id)
    JOIN value_declarations written ON written.id = stored.declaration_id JOIN value_declarations reading ON reading.id = held.variable_id
    WHERE held.procedure_id = pg_temp.u('cc', 9730) AND held.variable_id = pg_temp.u('b1', 97322) ORDER BY held.iteration$$,
  $$VALUES (1::BIGINT, 250::DOUBLE PRECISION, 'mg', 'g'), (2, 240, 'mg', 'g')$$, 'T424 the caller in g reads the value in mg as it was written');
-- Fixes how long the room is aired, as the caller.
CREATE FUNCTION pg_temp.fix_duration(number INTEGER, step INTEGER, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b1', 98121), pg_temp.u('cb', 9814), 'procedure_template_argument_values', jsonb_build_object('float_value', reading));
  PERFORM pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('parent_template', pg_temp.u('cb', 9814)) || pg_temp.key('step', pg_temp.u('b3', step))
    || pg_temp.key('child_template', pg_temp.u('cb', 9812)) || pg_temp.key('child_variable', pg_temp.u('b1', 98121)));
  RESET ROLE;
END
$$;
SELECT lives_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.new_template(pg_temp.u('cb', 9814), 'air twice'); SELECT pg_temp.new_step(pg_temp.u('b3', 9830 + place), pg_temp.u('cb', 9814), pg_temp.u('cb', 9812), 'air ' || place, place) FROM generate_series(0, 1) place; RESET ROLE;
  SELECT pg_temp.fix_duration(9891, 9830, 6); SET CONSTRAINTS ALL IMMEDIATE$$, 'T430 writes a fixed argument of a draft');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SET LOCAL ROLE authenticated; DELETE FROM public.values WHERE id = pg_temp.u('a1', 9891); RESET ROLE; SELECT pg_temp.fix_duration(9892, 9830, 8); SET CONSTRAINTS ALL IMMEDIATE$$, 'T430 T438 replaces a fixed argument of a draft');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT stored.float_value FROM procedure_template_argument_values argument JOIN public.values stored USING (namespace_id, id) WHERE argument.parent_template_id = pg_temp.u('cb', 9814)$$, 'VALUES (8::DOUBLE PRECISION)', 'T430 keeps the argument written last');
SELECT lives_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9814); SET CONSTRAINTS ALL IMMEDIATE$$, 'the plan is published with its argument');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.fix_duration(9893, 9831, 4); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure template cb000000-0000-7000-8000-000000009814 is not a draft, so its definition cannot change', 'T430 refuses another argument once published');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SET LOCAL ROLE authenticated; DELETE FROM public.values WHERE id = pg_temp.u('a1', 9892)$$, '23514', 'procedure template cb000000-0000-7000-8000-000000009814 is not a draft, so its definition cannot change', 'T430 refuses replacing the argument once published');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SET LOCAL ROLE authenticated; SELECT pg_temp.new_template(pg_temp.u('cb', 9817), 'dry from its own mass'); SELECT pg_temp.new_step(pg_temp.u('b3', 9861 + place), pg_temp.u('cb', 9817), pg_temp.u('cb', 9811), 'dry ' || place, place) FROM generate_series(0, 1) place; RESET ROLE;
  SELECT pg_temp.variable(98170 + number, 9817, 'mass ' || number, 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}') FROM generate_series(0, 1) number;
  SELECT pg_temp.bind(9861, 9861, 98111, 98170), pg_temp.bind(9862, 9862, 98112, 98171); SET CONSTRAINTS ALL IMMEDIATE$$, 'a draft writes one mass and takes another');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind(9863, 9861, 98112, 98170)$$, '23514', 'step takes a variable it writes, so declare a previous variable to take the pass before', 'T668 refuses taking the mass the step writes');
SELECT throws_ok($$SELECT pg_temp.bind(9863, 9862, 98111, 98171)$$, '23514', 'step takes a variable it writes, so declare a previous variable to take the pass before', 'T668 refuses writing the mass the step takes');
SELECT lives_ok($$SELECT pg_temp.bind(9863, 9862, 98111, 98172) FROM (SELECT pg_temp.variable(98172, 9817, 'mass 2', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}')) declared$$, 'T668 accepts writing a mass the step does not take');
SAVEPOINT own_mass;
SET LOCAL ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 98715), 'weigh from the mass before');
RESET ROLE;
SELECT pg_temp.variable(987150 + number, 98715, name, direction, '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000,"nullable":true}') FROM (VALUES (1, 'mass before', 'input'), (2, 'mass', 'output')) variables(number, name, direction);
UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 98715);
SET LOCAL ROLE authenticated;
SELECT pg_temp.new_alternative(pg_temp.u('b3', 9861), pg_temp.u('cb', 98715), 1), pg_temp.new_alternative(pg_temp.u('b3', 9862), pg_temp.u('cb', 98715), 1);
RESET ROLE;
SELECT throws_ok($$SELECT pg_temp.bind(9864, 9861, 987151, 98170)$$, '23514', 'step takes a variable it writes, so declare a previous variable to take the pass before', 'T668 refuses taking in one alternative what another writes');
SELECT throws_ok($$SELECT pg_temp.bind(9864, 9862, 987152, 98171)$$, '23514', 'step takes a variable it writes, so declare a previous variable to take the pass before', 'T668 refuses writing in one alternative what another takes');
ROLLBACK TO own_mass;
SET CONSTRAINTS ALL DEFERRED;
-- A protocol whose drying step keeps its lost fragments for inspection while the template discards the others.
CREATE FUNCTION pg_temp.fail_at(number INTEGER, caller INTEGER, step INTEGER, piece INTEGER, batch INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || pg_temp.key('parent_template', pg_temp.u('cb', 9815))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', batch)) || pg_temp.key('for_each_asset', pg_temp.u('da', piece))
    || jsonb_build_object('decision_kind_id', 'failure', 'iteration', 1, 'attempt', 1, 'decided_at', now(), 'decided_by_id', '10000000-0000-7000-8000-000000000001'));
  SELECT pg_temp.insert_row('procedure_failure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || '{"failed":true,"note":"The fragment broke."}')
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9815), 'dry or inspect');
  SELECT pg_temp.new_step(pg_temp.u('b3', 9841 + place), pg_temp.u('cb', 9815), pg_temp.u('cb', 9811), name, place) FROM (VALUES (0, 'weigh'), (1, 'dry'), (2, 'discard'), (3, 'inspect')) steps(place, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9841), pg_temp.u('b3', 9842));
  RESET ROLE;
  SELECT pg_temp.collection(98150, 9815, 'batch');
  UPDATE procedure_template_steps SET waits_for_batch = FALSE, for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 98150) WHERE parent_template_id = pg_temp.u('cb', 9815);
  SELECT pg_temp.bind(9841 + place, 9841 + place, 98110, 98150) FROM generate_series(0, 3) place;
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 9841)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9815)) || pg_temp.key('statement_step', pg_temp.u('b3', 9843)) || '{"case_id":"failure","action_id":"step"}'),
    pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 9842)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9815)) || pg_temp.key('step', pg_temp.u('b3', 9842)) || pg_temp.key('statement_step', pg_temp.u('b3', 9844)) || '{"case_id":"failure","action_id":"step"}');
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', number)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9815)) || pg_temp.key('step', pg_temp.u('b3', number)) || '{"case_id":"failure","action_id":"nothing"}') FROM generate_series(9843, 9844) number;
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9815);
  SELECT pg_temp.start_run(pg_temp.u('cc', run), pg_temp.u('cb', 9815), 'in_progress', NULL, NULL), pg_temp.record(run, run, 98150, 1, '{}') FROM generate_series(98400, 98401) run;
  SELECT pg_temp.element(run, 9800 + piece, piece) FROM generate_series(98400, 98401) run, generate_series(1, 3) piece; SET CONSTRAINTS ALL IMMEDIATE$$, 'two runs of a protocol with two failure steps');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(99400 + piece, 98400, 9841, 9811, 9800 + piece, 98400), pg_temp.complete(99400 + piece) FROM generate_series(2, 3) piece; SELECT pg_temp.fail_at(9940, 98400, 9841, 9801, 98400), pg_temp.fail_at(9941, 98400, 9842, 9802, 98400); SET CONSTRAINTS ALL IMMEDIATE$$, 'one fragment is lost at the weighing and one at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(99411, 98400, 9844, 9811, 9801, 98400); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at no step this step answers', 'T69 keeps a fragment lost at the weighing out of the inspection');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.sampled_run(99412, 98400, 9843, 9811, 9802, 98400); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at no step this step answers', 'T69 keeps a fragment lost at the drying out of the discarding');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(99411, 98400, 9843, 9811, 9801, 98400), pg_temp.sampled_run(99412, 98400, 9844, 9811, 9802, 98400); SET CONSTRAINTS ALL IMMEDIATE$$, 'T69 discards by the statement of the template and inspects by the statement of the step');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.sampled_run(99420 + 10 * step + piece, 98401, 9841 + step, 9811, 9800 + piece, 98401), pg_temp.complete(99420 + 10 * step + piece) FROM generate_series(0, 1) step, generate_series(1, 3) piece; SELECT pg_temp.complete(98401); SET CONSTRAINTS ALL IMMEDIATE$$, 'T75 completes a run whose failure steps took no fragment');
SET CONSTRAINTS ALL DEFERRED;
-- A collection event whose altitude does not hold it back, neither the label that follows nor the end of the event.
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9816), 'collection event');
  SELECT pg_temp.new_step(pg_temp.u('b3', 9851 + place), pg_temp.u('cb', 9816), pg_temp.u('cb', 9812), name, place) FROM (VALUES (0, 'photograph'), (1, 'read altitude'), (2, 'label')) steps(place, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9852), pg_temp.u('b3', 9853));
  UPDATE procedure_template_steps SET blocking = FALSE WHERE id = pg_temp.u('b3', 9852);
  RESET ROLE;
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 9851)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9816)) || '{"case_id":"failure","action_id":"nothing"}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9816);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9850), pg_temp.u('cb', 9816), 'in_progress', NULL, NULL);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9851), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 9850), pg_temp.u('b3', 9851)), pg_temp.complete(9851);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9852), pg_temp.u('cb', 9812), 'planned', pg_temp.u('cc', 9850), pg_temp.u('b3', 9852)); SET CONSTRAINTS ALL IMMEDIATE$$, 'T576 a collection event plans its altitude');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9853), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 9850), pg_temp.u('b3', 9853)), pg_temp.complete(9853); SET CONSTRAINTS ALL IMMEDIATE$$, 'T573 labels while the altitude is open');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.complete(9850); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009850 has children that are still open', 'T574 refuses completing over a planned altitude');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9852, 'in_progress'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the altitude is being read');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT event_fails;
SELECT lives_ok($$SELECT pg_temp.set_status(9850, 'failed'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T575 fails the event while the altitude is being read');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('cc', 9852)), 'in_progress', 'T575 keeps the altitude open once the event failed');
ROLLBACK TO event_fails;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9850); SET CONSTRAINTS ALL IMMEDIATE$$, 'T574 completes the event once the altitude started');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('cc', 9852)), 'in_progress', 'T575 keeps the altitude open once the event completed');
SELECT lives_ok($$SELECT pg_temp.record(9859, 9852, 98120, 1, '{"float_value":281}'), pg_temp.complete(9852); SET CONSTRAINTS ALL IMMEDIATE$$, 'T575 takes the late value of the altitude');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9854), pg_temp.u('cb', 9812), 'planned', pg_temp.u('cc', 9850), pg_temp.u('b3', 9852)); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009854 cannot be planned under a parent that is completed', 'T576 refuses planning an altitude under a completed event');
SET CONSTRAINTS ALL DEFERRED;
-- An event labels by an altitude that may come late and stores by a mean that may be empty.
CREATE FUNCTION pg_temp.choose(number INTEGER, proposed INTEGER DEFAULT NULL, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 98600)) || pg_temp.key('parent_template', pg_temp.u('cb', 98600)) || pg_temp.key('step', pg_temp.u('b3', number))
    || pg_temp.key('for_each_value', pg_temp.u('a1', 98600)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9801)) || jsonb_build_object('decision_kind_id', 'branch', 'iteration', 1, 'attempt', 1, 'override_reason', reason, 'decided_at', now(), 'decided_by_id', '10000000-0000-7000-8000-000000000001'));
  SELECT pg_temp.insert_row('procedure_branch_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 98600)) || pg_temp.key('step', pg_temp.u('b3', number)) || pg_temp.key('parent_template', pg_temp.u('cb', 98600))
    || pg_temp.key('chosen_template', pg_temp.u('cb', 98601)) || CASE WHEN proposed IS NULL THEN '{}' ELSE pg_temp.key('proposed_template', pg_temp.u('cb', proposed)) END)
$$;
CREATE FUNCTION pg_temp.found_unwritten(number INTEGER, decision INTEGER, read_name TEXT, variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', number)) || pg_temp.key('decision', pg_temp.u('de', decision)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 98600))
    || pg_temp.key('unwritten_variable', pg_temp.u('b1', variable)) || pg_temp.key('unwritten_variable_template', pg_temp.u('cb', 98600)) || jsonb_build_object('read_name', read_name))
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 98600), 'label an event'), pg_temp.new_template(pg_temp.u('cb', 98601), 'print a label');
  RESET ROLE;
  SELECT pg_temp.variable(98600 + place, 98600, name, 'local', '{"value_kind_id":"number","storage_id":"float","unit":"K","minimum_float":0,"maximum_float":400,"nullable":true}' || extra) FROM (VALUES (1, 'altitude', '{}'::JSONB), (2, 'mean', '{}'), (3, 'threshold', '{"default_float":5}')) locals(place, name, extra);
  SELECT pg_temp.variable(98611, 98601, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.collection(98604, 98600, 'batch');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 98601);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 98600 + place), pg_temp.u('cb', 98600), pg_temp.u('cb', template), name, place - 1) FROM (VALUES (1, 9812, 'read altitude'), (2, 9812, 'average'), (3, 98601, 'label'), (4, 98601, 'store')) steps(place, template, name);
  SELECT pg_temp.new_alternative(pg_temp.u('b3', 98600 + place), pg_temp.u('cb', 9806), 1) FROM generate_series(3, 4) place;
  SELECT pg_temp.new_edge(pg_temp.u('b3', 98600 + place), pg_temp.u('b3', 98602 + place)) FROM generate_series(1, 2) place;
  UPDATE procedure_template_steps SET blocking = FALSE WHERE id = pg_temp.u('b3', 98601);
  RESET ROLE;
  SELECT pg_temp.new_rule(pg_temp.u('b2', 98601), pg_temp.u('cb', 98600), 'altitude > 200'), pg_temp.new_rule(pg_temp.u('b2', 98602), pg_temp.u('cb', 98600), 'mean > threshold');
  SELECT pg_temp.rule_read(98601, 98601, 98600, 'altitude'), pg_temp.rule_read(98602, 98602, 98600, 'mean'), pg_temp.rule_read(98603, 98602, 98600, 'threshold');
  SELECT pg_temp.alternative_rule(pg_temp.u('b3', 98602 + place), 0, pg_temp.u('b2', 98600 + place)), pg_temp.bind(98600 + place, 98600 + place, 98120, 98600 + place) FROM generate_series(1, 2) place;
  SELECT pg_temp.iterate(98600, 98603, 98604);
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 98604), waits_for_batch = FALSE WHERE id IN (pg_temp.u('b3', 98603), pg_temp.u('b3', 98604));
  SELECT pg_temp.bind(98601 + 2 * place, 98602 + place, 98611, 98604), pg_temp.bind(98602 + 2 * place, 98602 + place, 98060, 98604) FROM generate_series(1, 2) place;
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 98600);
  SELECT pg_temp.start_run(pg_temp.u('cc', 98600), pg_temp.u('cb', 98600), 'in_progress', NULL, NULL);
  SELECT pg_temp.record(98600, 98600, 98604, 1, '{}'); SELECT pg_temp.element(98600, 9801, 1);
  SELECT pg_temp.start_run(pg_temp.u('cc', 98600 + place), pg_temp.u('cb', 9812), 'in_progress', pg_temp.u('cc', 98600), pg_temp.u('b3', 98600 + place)) FROM generate_series(1, 2) place;
  SELECT pg_temp.complete(98602); SET CONSTRAINTS ALL IMMEDIATE$$, 'the altitude is still being read and the mean came out empty');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.choose(98603); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Decision override requires a reason', 'T459 refuses a choice by hand without a reason while the altitude is open');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.record(98601, 98601, 98120, 1, '{"float_value":281}'); SELECT pg_temp.choose(98603, NULL, 'The altitude is late.'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Decision requires its proposal', 'T459 refuses a choice by hand once the open step wrote its altitude');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.choose(98603, NULL, 'The altitude is late.'), pg_temp.found_unwritten(98603, 98603, 'altitude', 98601); SET CONSTRAINTS ALL IMMEDIATE$$, 'T459 chooses by hand while the non-blocking step is open');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.choose(98604, NULL, 'No tube was read.'), pg_temp.found_unwritten(98604, 98604, 'mean', 98602), pg_temp.found_unwritten(98605, 98604, 'threshold', 98603); SET CONSTRAINTS ALL IMMEDIATE$$, 'T457 T459 choose by hand over an empty mean and store that the threshold stood for its default');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT input.read_name, declared.default_float FROM procedure_decision_inputs input JOIN value_declarations declared ON (declared.owner_id, declared.id) = (input.unwritten_variable_template_id, input.unwritten_variable_id)
    WHERE input.decision_id = pg_temp.u('de', 98604) ORDER BY input.read_name$$, $$VALUES ('mean', NULL::DOUBLE PRECISION), ('threshold', 5)$$, 'T457 tells the read that stands for a default from the one that stands for NULL');
SELECT throws_ok($$SELECT pg_temp.record(98605, 98600, 98603, 1, '{"float_value":9}'); SELECT pg_temp.found_unwritten(98606, 98604, 'threshold again', 98603)$$, '23514', 'Unwritten read names a written variable', 'T457 refuses the default once the threshold was written');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO decisions;
-- Ends of a drying step, their reversals and the discarding of what they failed.
SAVEPOINT stops;
CREATE FUNCTION pg_temp.act(kind REGCLASS, fields JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row(kind, fields);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.end_step(number INTEGER, step INTEGER, reason TEXT DEFAULT 'The oven broke.', stopped_at TIMESTAMPTZ DEFAULT now()) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('parent_template', pg_temp.u('cb', 9902))
    || pg_temp.key('step', pg_temp.u('b3', step)) || jsonb_build_object('stop_kind_id', 'ended', 'reason', reason, 'stopped_by_id', '10000000-0000-7000-8000-000000000001', 'stopped_at', stopped_at))
$$;
CREATE FUNCTION pg_temp.end_piece(number INTEGER, stop INTEGER, piece INTEGER, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_step_stop_samples', pg_temp.entity(pg_temp.u('e4', number)) || pg_temp.key('stop', pg_temp.u('e3', stop)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901))
    || pg_temp.key('for_each_value', pg_temp.u('a1', 9901)) || pg_temp.key('asset', pg_temp.u('da', 9600 + piece)) || jsonb_build_object('stop_kind_id', 'ended', 'iteration', pass))
$$;
CREATE FUNCTION pg_temp.reverse_end(number INTEGER, stop_sample INTEGER, reason TEXT DEFAULT 'The oven works again.') RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('stop_sample', pg_temp.u('e4', stop_sample))
    || jsonb_build_object('reason', reason, 'reversed_by_id', '10000000-0000-7000-8000-000000000001', 'reversed_at', now()))
$$;
CREATE FUNCTION pg_temp.conclude(number INTEGER, step INTEGER, piece INTEGER, kind TEXT, outcome JSONB, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('parent_template', pg_temp.u('cb', 9902))
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', 9901)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9600 + piece))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()));
  SELECT pg_temp.act(format('procedure_%s_decisions', kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || outcome)
$$;
-- Runs `step` of run 9901 over a piece.
CREATE FUNCTION pg_temp.handle(run INTEGER, step INTEGER, piece INTEGER, pass BIGINT DEFAULT 1, status TEXT DEFAULT 'in_progress') RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.sampled_run(run, 9901, step, 9601, 9600 + piece, 9901, pass, status)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9901), 'check the oven'), pg_temp.new_template(pg_temp.u('cb', 9902), 'dry pieces for a day');
  RESET ROLE;
  SELECT pg_temp.variable(99010, 9901, 'warmth', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":1000}'), pg_temp.collection(99020, 9902, 'batch');
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9901);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9900 + place), pg_temp.u('cb', 9902), pg_temp.u('cb', template), name, place - 1)
    FROM (VALUES (1, 9601, 'weigh'), (2, 9601, 'dry'), (3, 9601, 'store'), (4, 9601, 'discard'), (5, 9901, 'check')) steps(place, template, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9901), pg_temp.u('b3', 9902)), pg_temp.new_edge(pg_temp.u('b3', 9902), pg_temp.u('b3', 9903));
  RESET ROLE;
  UPDATE procedure_template_steps SET waits_for_batch = FALSE, repeated = id = pg_temp.u('b3', 9902), optional = id IN (pg_temp.u('b3', 9903), pg_temp.u('b3', 9905)),
    for_each_variable_namespace_id = CASE WHEN id <> pg_temp.u('b3', 9905) THEN '30000000-0000-7000-8000-000000000001'::UUID END, for_each_variable_id = CASE WHEN id <> pg_temp.u('b3', 9905) THEN pg_temp.u('b1', 99020) END
    WHERE parent_template_id = pg_temp.u('cb', 9902);
  SELECT pg_temp.bind(9900 + place, 9900 + place, 96010, 99020) FROM generate_series(1, 4) place;
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', 9901)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9902))
    || pg_temp.key('statement_step', pg_temp.u('b3', 9904)) || '{"case_id":"failure","action_id":"step"}');
  SELECT pg_temp.insert_row('procedure_template_statements', pg_temp.entity(pg_temp.u('b6', number)) || pg_temp.key('procedure_template', pg_temp.u('cb', 9902))
    || pg_temp.key('step', pg_temp.u('b3', number)) || '{"case_id":"failure","action_id":"nothing"}') FROM unnest(ARRAY[9904, 9905]) number;
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9902);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9901), pg_temp.u('cb', 9902), 'in_progress', NULL, NULL), pg_temp.record(9901, 9901, 99020, 1, '{}');
  SELECT pg_temp.element(9901, 9600 + piece, piece) FROM generate_series(1, 12) piece;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a protocol weighs, dries and stores twelve pieces, and discards the failed ones');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SELECT pg_temp.handle(9910 + piece, 9901, piece), pg_temp.complete(9910 + piece) FROM unnest(ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]) piece;
  SELECT pg_temp.handle(9930 + piece, 9902, piece) FROM unnest(ARRAY[2, 3, 4, 5, 6, 9, 11]) piece;
  SELECT pg_temp.complete(9930 + piece) FROM unnest(ARRAY[2, 5, 6]) piece;
  SELECT pg_temp.set_status(9933, 'aborted');
  SELECT pg_temp.conclude(9902, 9902, 2, 'loop', '{"outcome_id":"again"}'), pg_temp.conclude(9906, 9902, 6, 'loop', '{"outcome_id":"done"}'),
    pg_temp.conclude(9907, 9902, 7, 'skip', '{"note":"The piece is dry already."}'), pg_temp.conclude(9908, 9902, 8, 'failure', '{"failed":true,"note":"The piece burst."}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'the pieces reach every situation of the drying step');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T221 reads the situation of each piece from what was recorded');
-- A colleague granted the parent run alone reads its child runs, so a refusal names nothing hidden, while a run elsewhere stays unseen.
SAVEPOINT hidden_rows;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  SELECT '30000000-0000-7000-8000-000000000001', granted.id, 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', granted.role
    FROM (VALUES (pg_temp.u('cc', 9901), 'writer'::authz.role), (pg_temp.u('cb', 9902), 'reader'), (pg_temp.u('da', 9601), 'reader')) granted(id, role);
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT is((SELECT count(*) FROM procedures WHERE parent_procedure_id = pg_temp.u('cc', 9901)), 18::BIGINT, 'T495 a reader of a run reads its child runs');
SELECT is((SELECT string_agg(format('%s:%s.%s', right(state.asset_id::TEXT, 3)::INTEGER - 600, state.situation_id, state.iteration), ' ' ORDER BY state.asset_id) FROM sample_step_states state WHERE state.step_id = pg_temp.u('b3', 9902)),
  '1:S1.1 2:S4.1 3:S6.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T495 and the situations its founder reads');
RESET ROLE;
CREATE FUNCTION pg_temp.colleague_skips(number INTEGER, piece INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('parent_template', pg_temp.u('cb', 9902))
    || pg_temp.key('step', pg_temp.u('b3', 9902)) || pg_temp.key('for_each_value', pg_temp.u('a1', 9901)) || pg_temp.key('for_each_asset', pg_temp.u('da', 9600 + piece))
    || jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000002', 'decision_kind_id', 'skip', 'iteration', 1, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000002', 'decided_at', now()));
  SELECT pg_temp.act('procedure_skip_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000002', 'note', 'The day is over.'))
$$;
SELECT throws_ok($$SELECT pg_temp.colleague_skips(9995, 4)$$, '23514', 'Sample is not ready at this step', 'T495 refuses the colleague what it refuses the founder, a piece in an open run');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9971), pg_temp.u('cb', 9902), 'in_progress', NULL, NULL), pg_temp.record(9971, 9971, 99020, 1, '{}'), pg_temp.element(9971, 9601, 1),
    pg_temp.sampled_run(9972, 9971, 9901, 9601, 9601, 9971); SET CONSTRAINTS ALL IMMEDIATE$$, 'the first piece is in a run of another protocol run');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET LOCAL ROLE authenticated;
SELECT is_empty($$SELECT 1 FROM procedures WHERE id IN (pg_temp.u('cc', 9971), pg_temp.u('cc', 9972))$$, 'T495 the colleague reads neither run');
SELECT results_eq('SELECT DISTINCT parent_procedure_id FROM sample_step_states', $$VALUES (pg_temp.u('cc', 9901))$$, 'T493 the situations show the readable run alone');
SELECT results_eq('SELECT DISTINCT procedure_id FROM frame_values WHERE variable_id = pg_temp.u(''b1'', 99020)', $$VALUES (pg_temp.u('cc', 9901))$$, 'T493 and so do the values of a frame');
RESET ROLE;
SELECT lives_ok($$SELECT pg_temp.colleague_skips(9996, 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T495 the hidden runs refuse the colleague nothing');
ROLLBACK TO hidden_rows;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;

SAVEPOINT cells;
-- Each decision against each situation of the drying step, S0 to S8 as pieces 10, 1, 4, 5, 2, 6, 3, 7 and 8.
SELECT throws_ok($$SELECT pg_temp.conclude(9971, 9902, 10, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample awaits no decision at this step', 'T650 refuses deciding a piece that has not arrived');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9972, 9902, 1, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample awaits no decision at this step', 'T651 refuses deciding a piece no run took');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9973, 9902, 4, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009934 is in_progress, and only a completed run decides its samples', 'T240 refuses deciding a piece in an open run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9974, 9902, 5, 'loop', '{"outcome_id":"done"}', 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample awaits no decision at this step', 'T241 refuses deciding a pass the piece has not reached');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.conclude(9975, 9902, 2, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_sample_pass_kind_attempt_key"%', 'T242 refuses deciding a piece twice at one pass');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9976, 9902, 2, 'loop', '{"outcome_id":"done"}', 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample awaits no decision at this step', 'T242 refuses deciding the next pass before its run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.conclude(9977, 9902, 6, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_decisions_sample_pass_kind_attempt_key"%', 'T243 refuses deciding a piece that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9978, 9902, 3, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009933 is aborted, and only a completed run decides its samples', 'T244 refuses deciding a piece whose run was aborted');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9979, 9902, 7, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample skipped at this step', 'T245 refuses deciding a skipped piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9980, 9902, 8, 'loop', '{"outcome_id":"done"}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at this step', 'T246 refuses deciding a failed piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9981, 9902, 10, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T259 refuses skipping a piece that has not arrived');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9982, 9902, 4, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T261 refuses skipping a piece in an open run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9983, 9902, 5, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T262 refuses skipping a piece that awaits its decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9984, 9902, 6, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is closed at this step', 'T264 refuses skipping a piece that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9985, 9902, 7, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample skipped at this step', 'T266 refuses skipping a piece twice');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9986, 9902, 8, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at this step', 'T267 refuses skipping a failed piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9987, 9902, 1, 'skip', '{"note":"The day is over."}', 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T260 refuses skipping a pass the piece has not reached');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9988, 9902, 10, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has not reached this step', 'T268 refuses failing a piece that has not arrived');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9989, 9902, 4, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is in an open run of this step, so it fails when the run completes', 'T270 refuses failing a piece in an open run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9990, 9902, 6, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is closed at this step', 'T273 refuses failing a piece that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9994, 9901, 1, 'failure', '{"failed":true,"note":"It burst."}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is closed at this step', 'T273 refuses failing a piece at a step that does not repeat once its run completed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9991, 9902, 7, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample skipped at this step', 'T275 refuses failing a skipped piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9992, 9902, 8, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at this step', 'T276 refuses failing a piece twice');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9993, 9902, 1, 'failure', '{"failed":true,"note":"It burst."}', 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has not reached this step', 'T269 refuses failing a pass the piece has not reached');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9990, 9902, 1, 'skip', '{"note":"The day is over."}', 1), pg_temp.conclude(9991, 9902, 2, 'skip', '{"note":"The day is over."}', 2), pg_temp.conclude(9992, 9902, 3, 'skip', '{"note":"The day is over."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T260, T263 and T265 skip a piece that is ready, dried once and aborted once');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S7.1 2:S7.1 3:S7.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T260, T263 and T265 leave the three pieces skipped');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9990, 9902, 1, 'failure', '{"failed":true,"note":"It burst."}', 1), pg_temp.conclude(9991, 9902, 2, 'failure', '{"failed":true,"note":"It burst."}', 2), pg_temp.conclude(9992, 9902, 3, 'failure', '{"failed":true,"note":"It burst."}', 1), pg_temp.conclude(9993, 9902, 5, 'failure', '{"failed":true,"note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T269 T271 T272 T274 T443 fail a piece that is ready, awaits its decision, was dried once and was aborted once');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S2.1 5:S8.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T269, T271, T272 and T274 leave the four pieces failed');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9990, 9902, 4, 'failure', '{"failed":true,"note":"It burst."}', 1), pg_temp.complete(9934); SET CONSTRAINTS ALL IMMEDIATE$$, 'T270 fails a piece as its run completes');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S8.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T270 leaves the piece failed');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9990, 9902, 5, 'loop', '{"outcome_id":"failed","note":"It burst."}', 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T241 decides that a piece failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S2.1 5:S8.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T241 leaves the piece failed');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9990, 9902, 2, 2), pg_temp.handle(9991, 9902, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T220 T233 T235 start the second pass of one piece and a new attempt of another');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S2.2 3:S2.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T233 and T235 leave both pieces in a run, the second at the same pass');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.set_status(9901, 'aborted'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T277 T278 T279 T280 T281 T282 T283 T284 T285 abort the parent run');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S6.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S0.1 11:S6.1 12:S1.1', 'T277 T278 T279 T280 T281 T282 T283 T284 T285 move the pieces in an open run alone');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9934), pg_temp.set_status(9939, 'aborted'), pg_temp.set_status(9941, 'failed'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T238, T239 and T645 complete, abort and fail three open runs');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S3.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S0.1 11:S6.1 12:S1.1', 'T238, T239 and T645 leave one piece to decide and two for a new attempt');
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9970, 9903, 10); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T315 refuses storing a piece in S0 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9971, 9903, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T316 refuses storing a piece in S1 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9972, 9903, 4); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T317 refuses storing a piece in S2 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9973, 9903, 5); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T318 refuses storing a piece in S3 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9974, 9903, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T319 refuses storing a piece in S4 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9975, 9903, 6); SET CONSTRAINTS ALL IMMEDIATE$$, 'T320 stores a piece done at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.handle(9976, 9903, 3); SET CONSTRAINTS ALL IMMEDIATE$$, '%takes a sample before a predecessor step closed for it%', 'T321 refuses storing a piece in S6 at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9977, 9903, 7); SET CONSTRAINTS ALL IMMEDIATE$$, 'T322 stores a piece skipped at the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9978, 9903, 8); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at a predecessor step', 'T323 refuses storing a piece that failed at the drying');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
CREATE FUNCTION pg_temp.regroup(run INTEGER, variable INTEGER, pieces INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.record(9989, run, variable, 2, '{}');
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9989)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || '{"version":2,"reason":"The batch changed.","flips_decisions":false}');
  SELECT pg_temp.element(9989, 9600 + piece, place::INTEGER) FROM unnest(pieces) WITH ORDINALITY listed(piece, place)
$$;
SAVEPOINT regrouping;
SELECT lives_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]); SET CONSTRAINTS ALL IMMEDIATE$$, 'T580 T582 T583 T584 T585 T586 add a piece while the drying holds others in every situation');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S1.1 2:S4.1 3:S6.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1 13:S0.1', 'T144 T580 T582 T583 T584 T585 T586 T587 T588 let the new piece wait for its weighing and move no other');
ROLLBACK TO regrouping;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, 'T589 and T590 drop a piece that is ready to weigh and has not reached the drying');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO regrouping;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9980, 9901, 10), pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T589 T591 refuses dropping a piece whose first run is open');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T592 refuses dropping a piece that awaits its decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T593 refuses dropping a piece that dries again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T594 refuses dropping a piece that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.regroup(9901, 99020, ARRAY[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T595 refuses dropping a piece whose run was aborted');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9980, 9901, 10, 'skip', '{"note":"The day is over."}'), pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T596 refuses dropping a piece that was only skipped');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9980, 9901, 10, 'failure', '{"failed":true,"note":"It burst."}'), pg_temp.regroup(9901, 99020, ARRAY[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T597 refuses dropping a piece that only failed');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO cells;
SET CONSTRAINTS ALL DEFERRED;
RELEASE SAVEPOINT cells;
SELECT throws_ok($$SELECT pg_temp.end_step(9901, 9905); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Step does not iterate a collection', 'T201 refuses ending a step without a collection');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_step(9901, 9601); SET CONSTRAINTS ALL IMMEDIATE$$, '42501', 'new row violates row-level security policy for table "procedure_step_stops"', 'T201 refuses ending a step of another protocol');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', 9906)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('parent_template', pg_temp.u('cb', 9902)) || pg_temp.key('step', pg_temp.u('b3', 9601))
    || '{"stop_kind_id":"ended","reason":"The oven broke.","stopped_by_id":"10000000-0000-7000-8000-000000000001"}' || jsonb_build_object('stopped_at', now())); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_step_stops_step_fkey"%', 'T201 refuses the step of another protocol past row-level security');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.end_step(9901, 9902, ''); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_step_stops_reason"%', 'T202 refuses an end without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_step(9901, 9902, stopped_at => now() + interval '6 minutes'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Instant exceeds clock tolerance', 'T203 refuses an end past the clock of the server');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.end_step(9901, 9902, stopped_at => now() + interval '4 minutes'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T201 T202 T203 T225 T443 end the drying with its reason, its person and the time of the device');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_step(9905, 9901), pg_temp.end_piece(9905, 9905, 10); SELECT pg_temp.record(9902, 9901, 99020, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 9902)) || pg_temp.key('procedure', pg_temp.u('cc', 9901)) || pg_temp.key('variable', pg_temp.u('b1', 99020))
    || '{"version":2,"reason":"The tenth piece went elsewhere.","flips_decisions":false}'); SELECT pg_temp.element(9902, 9600 + piece, piece) FROM generate_series(1, 12) piece WHERE piece <> 10; SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample has a history in this run', 'T144 T447 T589 refuses a batch that drops a piece an end failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT recorded_at FROM procedure_step_stops WHERE id = pg_temp.u('e3', 9901)), now(), 'T203 stamps when the server received the end');
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 5, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece that awaits its decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 6, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece that is done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 7, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece that was skipped');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 8, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece that already failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 10, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece that has not arrived');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 1, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece at a pass it has not reached');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 2, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece at a pass it left');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 13, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is not ready at this step', 'T228 refuses ending a piece of no batch');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_piece(9900, 9901, 4); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample is already in a run of this step', 'T223 and T228 refuse ending a piece in an open run');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.end_piece(9901, 9901, 1), pg_temp.end_piece(9902, 9901, 2, 2), pg_temp.end_piece(9903, 9901, 3); SET CONSTRAINTS ALL IMMEDIATE$$, 'T202 T204 T228 T287 T290 T292 end the three ready pieces, each at its pass');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S2.1 5:S3.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T205 T221 T286 T287 T288 T289 T290 T291 T292 T293 T294 fails the ended pieces alone');
SELECT throws_ok($$SELECT pg_temp.handle(9946, 9902, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at this step', 'T212 T219 T666 refuse drying an ended piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9946, 9902, 7); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample skipped at this step', 'T220 T236 refuses drying a skipped piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9946, 9903, 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at a predecessor step', 'T209 T323 refuses storing an ended piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9946, 9904, 12); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at no step this step answers', 'T209 refuses discarding a piece that did not fail');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9904), '1:S1.1 2:S1.1 3:S1.1 4:S0.1 5:S0.1 6:S0.1 7:S0.1 8:S1.1 9:S0.1 10:S0.1 11:S0.1 12:S0.1', 'T209 T287 T290 T292 T323 hands the failed pieces to the discarding alone');
SAVEPOINT late_failure;
SELECT lives_ok($$SELECT pg_temp.conclude(9905, 9902, 5, 'loop', '{"outcome_id":"failed","note":"It burst."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T211 decides after the end that a piece failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S2.1 5:S8.1 6:S5.1 7:S7.1 8:S8.1 9:S2.1 10:S0.1 11:S2.1 12:S1.1', 'T211 leaves the decided piece failed');
ROLLBACK TO late_failure;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9934), pg_temp.conclude(9904, 9902, 4, 'loop', '{"outcome_id":"done"}'), pg_temp.conclude(9905, 9902, 5, 'loop', '{"outcome_id":"again"}'), pg_temp.set_status(9939, 'aborted'), pg_temp.set_status(9941, 'failed'), pg_temp.handle(9920, 9901, 10), pg_temp.complete(9920); SET CONSTRAINTS ALL IMMEDIATE$$, 'T210 T211 T289 T466 T648 complete, decide, abort and fail what was under way at the end');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S5.1 5:S4.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S1.1 11:S6.1 12:S1.1', 'T210 T211 T212 T239 T286 T288 T289 T466 T648 leave the other pieces to go on after the end');
SAVEPOINT late_arrival;
SELECT lives_ok($$SELECT pg_temp.handle(9946, 9902, 10); SET CONSTRAINTS ALL IMMEDIATE$$, 'T212 dries a piece that arrived after the end');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S5.1 5:S4.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S2.1 11:S6.1 12:S1.1', 'T212 holds the late piece in its run');
ROLLBACK TO late_arrival;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.end_piece(9910, 9901, 10); SET CONSTRAINTS ALL IMMEDIATE$$, 'T228 names a piece that arrived later under the end');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S8.1 3:S8.1 4:S5.1 5:S4.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S8.1 11:S6.1 12:S1.1', 'T228 fails the late piece');
ROLLBACK TO late_arrival;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.reverse_end(9902, 9902, ''); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_stop_reversals_reason"%', 'T213 refuses reversing without a reason');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT colleague_reverses;
CREATE FUNCTION pg_temp.colleague_reverses(number INTEGER, stop_sample INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9901)) || pg_temp.key('stop_sample', pg_temp.u('e4', stop_sample))
    || jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000002', 'reason', 'The oven works again.', 'reversed_by_id', '10000000-0000-7000-8000-000000000002', 'reversed_at', now()))
$$;
INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 9901), 'ownable', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT throws_ok($$SELECT pg_temp.colleague_reverses(9909, 9902)$$, '42501', 'new row violates row-level security policy for table "procedure_stop_reversals"', 'T397 refuses a reader of the run reversing an end');
UPDATE user_grants SET role = 'writer' WHERE resource_id = pg_temp.u('cc', 9901);
SELECT lives_ok($$SELECT pg_temp.colleague_reverses(9909, 9902); SET CONSTRAINTS ALL IMMEDIATE$$, 'T397 lets a writer of the run reverse it');
ROLLBACK TO colleague_reverses;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.reverse_end(9902, 9902); SET CONSTRAINTS ALL IMMEDIATE$$, 'T213 T214 T227 T304 T443 T464 reverses the end of one piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S4.1 3:S8.1 4:S5.1 5:S4.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S1.1 11:S6.1 12:S1.1', 'T213 T219 T221 T304 returns the piece to the situation it left');
SELECT throws_like($$SELECT pg_temp.reverse_end(9903, 9902); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_stop_reversals_stop_sample_key"%', 'T227 refuses reversing twice');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.end_piece(9900, 9901, 2, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '%"procedure_step_stop_samples_stop_asset_key"%', 'T204 refuses naming a piece twice under one end');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.handle(9951, 9904, 2); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Sample failed at no step this step answers', 'T209 refuses discarding a piece whose end was reversed');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9942, 9902, 2, 2), pg_temp.complete(9942), pg_temp.conclude(9912, 9902, 2, 'loop', '{"outcome_id":"done"}', 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'T219 dries the reversed piece again');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9951, 9904, 1); SET CONSTRAINTS ALL IMMEDIATE$$, 'T209 T314 T323 discards an ended piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9951); SET CONSTRAINTS ALL IMMEDIATE$$, 'the discarding completes');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.reverse_end(9901, 9901); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Failure step closed for this sample', 'T214 T304 T314 refuses reversing the end of a discarded piece');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.situations(9901, 9902), '1:S8.1 2:S5.2 3:S8.1 4:S5.1 5:S4.1 6:S5.1 7:S7.1 8:S8.1 9:S6.1 10:S1.1 11:S6.1 12:S1.1', 'T314 keeps the discarded piece failed at the drying');
SELECT throws_ok($$SELECT pg_temp.handle(9943, 9902, 12, 1, 'planned'), pg_temp.set_status(9943, 'skipped'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009943 is skipped on a step that takes samples, where a skip decision takes its place', 'T217 refuses a skipped run where a decision skips');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9913, 9902, 12, 'skip', '{}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Skip requires a note', 'T218 T260 refuses skipping a required step without a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9913, 9902, 12, 'skip', '{"note":"The oven is full."}'), pg_temp.conclude(9914, 9903, 6, 'skip', '{}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T217 T218 T260 skip the drying with a note and the optional storage without one');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.handle(9961, 9903, 4), pg_temp.set_status(9961, 'aborted'); SET CONSTRAINTS ALL IMMEDIATE$$, 'a storage run is aborted');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.conclude(9915, 9903, 4, 'skip', '{}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Skip requires a note', 'T218 refuses skipping without a note once the optional step ran');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.complete(9901); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009901 completes with a sample still open at step b3000000-0000-7000-8000-000000009902', 'the parent stays open over the pieces the end left');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.set_status(9901, 'failed'), pg_temp.end_piece(9905, 9901, 9); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009901 is failed, so its steps cannot stop', 'T225 refuses naming a piece under an end once the parent failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.set_status(9901, 'aborted'), pg_temp.reverse_end(9903, 9903); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009901 is aborted, so its stops cannot change', 'T304 T464 refuse reversing once the parent was aborted');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude(9920 + piece, 9902, piece, 'skip', '{"note":"The day is over."}', CASE piece WHEN 5 THEN 2 ELSE 1 END) FROM unnest(ARRAY[5, 9, 10, 11]) piece; SET CONSTRAINTS ALL IMMEDIATE$$, 'T222 T461 skips the remaining pieces under no end');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.complete(9901); SET CONSTRAINTS ALL IMMEDIATE$$, 'T217 T222 completes the parent, two failed pieces never discarded');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.reverse_end(9903, 9903); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009901 is completed, so its stops cannot change', 'T304 T464 refuses reversing once the parent completed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.end_step(9904, 9902); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'procedure cc000000-0000-7000-8000-000000009901 is completed, so its steps cannot stop', 'T225 refuses ending a step once the parent completed');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO stops;
-- A tube is washed, dried and weighed, and the weighing has to start 30 minutes after the drying and 60 after the washing.
CREATE FUNCTION pg_temp.time_limit(template INTEGER, step INTEGER, from_step INTEGER, duration INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('procedure_template_step_time_limits', jsonb_build_object('organization_namespace_id', template_row.organization_namespace_id, 'organization_id', template_row.organization_id)
    || pg_temp.key('parent_template', template_row.id) || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('from_step', pg_temp.u('b3', from_step))
    || pg_temp.key('duration_variable', pg_temp.u('b1', duration))) FROM procedure_templates template_row WHERE template_row.id = pg_temp.u('cb', template);
  RESET ROLE;
END
$$;
-- Runs `step` over a tube, ended the given number of minutes ago.
CREATE FUNCTION pg_temp.timed_run(run INTEGER, caller INTEGER, step INTEGER, tube INTEGER, minutes INTEGER, pass BIGINT DEFAULT 1, status TEXT DEFAULT 'completed') RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  PERFORM pg_temp.sampled_run(run, caller, step, 9951, tube, caller, pass, 'planned');
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - make_interval(mins => minutes + 1) WHERE id = pg_temp.u('cc', run);
  UPDATE procedures SET status_id = status, ended_at = now() - make_interval(mins => minutes), note = 'The drying ended.' WHERE id = pg_temp.u('cc', run) AND status <> 'in_progress';
  RESET ROLE;
END
$$;
-- The minutes left to each tube at the weighing, negative once they passed.
CREATE FUNCTION pg_temp.minutes_left(caller INTEGER, step INTEGER DEFAULT 9953) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s:%s', right(limited.asset_id::TEXT, 3)::INTEGER - 950, round(extract(epoch FROM limited.runs_out_at - now()) / 60)), ' ' ORDER BY limited.asset_id)
    FROM sample_time_limits limited WHERE limited.parent_procedure_id = pg_temp.u('cc', caller) AND limited.step_id = pg_temp.u('b3', step)
$$;
CREATE FUNCTION pg_temp.conclude_tube(number INTEGER, caller INTEGER, step INTEGER, tube INTEGER, decision_kind TEXT, outcome JSONB, pass BIGINT DEFAULT 1, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', called.id) || pg_temp.key('parent_template', called.procedure_template_id)
    || pg_temp.key('step', pg_temp.u('b3', step)) || pg_temp.key('for_each_value', pg_temp.u('a1', caller)) || pg_temp.key('for_each_asset', pg_temp.u('da', tube))
    || jsonb_build_object('decision_kind_id', decision_kind, 'iteration', pass, 'attempt', 1, 'override_reason', reason, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()))
    FROM procedures called WHERE called.id = pg_temp.u('cc', caller);
  SELECT pg_temp.insert_row(format('procedure_%s_decisions', decision_kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', caller)) || outcome)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'timed tube ' || number, pg_temp.u('d2', 2)) FROM generate_series(9951, 9960) number;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (9951, 'handle a tube'), (9952, 'process timed tubes'), (9953, 'call the timed process'), (9954, 'dry tubes together'), (9955, 'heat the oven')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(99510, 9951, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  SELECT pg_temp.variable(99550, 9955, 'temperature', 'local', '{"value_kind_id":"number","storage_id":"float","unit":"K","minimum_float":0,"maximum_float":1000}');
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9951), pg_temp.u('cb', 9955));
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9951 + place), pg_temp.u('cb', 9952), pg_temp.u('cb', 9951), name, place) FROM (VALUES (0, 'wash'), (1, 'dry'), (2, 'weigh'), (3, 'store')) steps(place, name);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9951), pg_temp.u('b3', 9952)), pg_temp.new_edge(pg_temp.u('b3', 9952), pg_temp.u('b3', 9953));
  RESET ROLE;
  SELECT pg_temp.collection(99520, 9952, 'batch'), pg_temp.variable(99521, 9952, 'time after drying', 'input', '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"duration","ucum_code":"s","unit":"s","minimum_float":0,"maximum_float":100000,"default_float":1800}'), pg_temp.variable(99522, 9952, 'time after washing', 'input', '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"duration","ucum_code":"s","unit":"s","minimum_float":0,"maximum_float":100000,"default_float":3600}'),
    pg_temp.variable(99523, 9952, 'speed', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"{rpm}","minimum_float":0,"maximum_float":10000,"default_float":5}');
  SELECT pg_temp.iterate(9952, 9951, 99520);
  UPDATE procedure_template_steps SET waits_for_batch = FALSE, repeated = id = pg_temp.u('b3', 9952), for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 99520)
    WHERE parent_template_id = pg_temp.u('cb', 9952);
  SELECT pg_temp.bind(9951 + place, 9951 + place, 99510, 99520) FROM generate_series(0, 3) place; SET CONSTRAINTS ALL IMMEDIATE$$, 'a protocol washes, dries, weighs and stores tubes');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.time_limit(9952, 9953, 9954, 99521); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9952); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000009952 has a time limit from a step that does not precede it', 'T670 refuses a limit from the storing, which follows no edge to the weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.time_limit(9952, 9952, 9953, 99521); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9952); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000009952 has a time limit from a step that does not precede it', 'T670 refuses a limit from the weighing on the drying before it');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.time_limit(9952, 9953, 9952, 99523); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9952); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'time limit takes a number of the quantity kind duration', 'T671 refuses a speed as the duration');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.time_limit(9952, 9953, 9952, 99520); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9952); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'time limit takes a number of the quantity kind duration', 'T671 refuses a collection as the duration');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.time_limit(9952, 9953, 9952, 99521); UPDATE procedure_template_steps SET for_each_variable_namespace_id = NULL, for_each_variable_id = NULL WHERE id = pg_temp.u('b3', 9953); SET CONSTRAINTS ALL IMMEDIATE$$,
  '%"procedure_template_step_time_limits_for_each"%', 'T672 refuses a limit on a step that iterates no tube');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.time_limit(9952, 9953, 9952, 99521); SET CONSTRAINTS ALL IMMEDIATE$$, 'T670, T671 and T672 limit the weighing from the end of the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.time_limit(9952, 9953, 9952, 99522)$$, '%"procedure_template_step_time_limits_pkey"%', 'T675 refuses a second limit from the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.time_limit(9952, 9953, 9951, 99521); SET LOCAL ROLE authenticated; UPDATE procedure_template_step_time_limits SET duration_variable_id = pg_temp.u('b1', 99522) WHERE from_step_id = pg_temp.u('b3', 9951); RESET ROLE; SET CONSTRAINTS ALL IMMEDIATE$$, 'T90 T675 T678 limit the weighing from the washing too, and change its duration in the draft');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.time_limit(9952, 9954, 9951, 99521); SET LOCAL ROLE authenticated; DELETE FROM procedure_template_step_time_limits WHERE step_id = pg_temp.u('b3', 9954); RESET ROLE; SET CONSTRAINTS ALL IMMEDIATE$$, 'T678 adds and deletes a limit of a draft');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9952); SET CONSTRAINTS ALL IMMEDIATE$$, 'T670 T671 T675 publish the two limits');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.time_limit(9952, 9954, 9951, 99521); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000009952 is not a draft, so its definition cannot change', 'T678 refuses a new limit once published');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SET LOCAL ROLE authenticated; UPDATE procedure_template_step_time_limits SET duration_variable_id = pg_temp.u('b1', 99521) WHERE from_step_id = pg_temp.u('b3', 9951); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000009952 is not a draft, so its definition cannot change', 'T678 refuses a changed limit once published');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SET LOCAL ROLE authenticated; DELETE FROM procedure_template_step_time_limits WHERE from_step_id = pg_temp.u('b3', 9951); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000009952 is not a draft, so its definition cannot change', 'T678 refuses a deleted limit once published');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.start_run(pg_temp.u('cc', 9950), pg_temp.u('cb', 9952), 'planned', NULL, NULL);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '2 hours' WHERE id = pg_temp.u('cc', 9950);
  RESET ROLE;
  SELECT pg_temp.record(9950, 9950, 99520, 1, '{}');
  SELECT pg_temp.element(9950, 9950 + number, number) FROM generate_series(1, 10) number; SET CONSTRAINTS ALL IMMEDIATE$$, 'a run processes ten tubes');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), NULL, 'T673 gives no instant before a drying ended');
SELECT lives_ok($$SELECT pg_temp.timed_run(995000 + tube, 9950, 9951, 9950 + tube, CASE tube WHEN 2 THEN 55 ELSE 25 END) FROM generate_series(1, 9) tube; SET CONSTRAINTS ALL IMMEDIATE$$, 'nine tubes are washed, the second one 55 minutes ago');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '1:35 2:5 3:35 4:35 5:35 6:35 7:35 8:35 9:35', 'T675 counts from the washing alone before the drying');
SELECT lives_ok($$SELECT pg_temp.timed_run(995100 + tube, 9950, 9952, 9950 + tube, CASE tube WHEN 3 THEN 24 ELSE 20 END, 1, CASE tube WHEN 4 THEN 'aborted' WHEN 5 THEN 'failed' WHEN 8 THEN 'in_progress' ELSE 'completed' END) FROM generate_series(1, 9) tube WHERE tube <> 6;
  SELECT pg_temp.conclude_tube(995006, 9950, 9952, 9956, 'skip', '{"note":"The tube is dry."}'), pg_temp.conclude_tube(995007, 9950, 9952, 9957, 'loop', '{"outcome_id":"failed","note":"The tube broke."}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the tubes are dried, one aborted, one failed, one skipped, one lost and one still in the oven');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '1:10 2:5 3:6 4:35 5:35 6:35 8:35 9:10', 'T673 T674 T675 count the earliest limit from the completed runs alone, and give a lost tube none');
SELECT lives_ok($$SELECT pg_temp.conclude_tube(995100 + tube, 9950, 9952, 9950 + tube, 'loop', CASE tube WHEN 3 THEN '{"outcome_id":"again"}' ELSE '{"outcome_id":"done"}' END::JSONB) FROM unnest(ARRAY[1, 2, 3, 9]) tube;
  SELECT pg_temp.timed_run(995203, 9950, 9952, 9953, 2, 2); SET CONSTRAINTS ALL IMMEDIATE$$, 'the third tube is dried again, two minutes ago');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '1:10 2:5 3:28 4:35 5:35 6:35 8:35 9:10', 'T676 counts from the end of the second pass');
SELECT lives_ok($$SELECT pg_temp.sampled_run(995301, 9950, 9953, 9951, 9951, 9950); SET CONSTRAINTS ALL IMMEDIATE$$, 'the weighing of the first tube starts, before its limit');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '2:5 3:28 4:35 5:35 6:35 8:35 9:10', 'T676 gives a tube in its weighing no instant');
SELECT lives_ok($$SELECT pg_temp.set_status(995301, 'aborted'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the weighing is aborted');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '1:10 2:5 3:28 4:35 5:35 6:35 8:35 9:10', 'T676 lets the clock run on once the weighing was aborted');
SELECT lives_ok($$SELECT pg_temp.record(99521, 9950, 99521, 1, '{"float_value":600}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T674 records a shorter duration on the run');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '1:-10 2:-10 3:8 4:35 5:35 6:35 8:35 9:-10', 'T673 and T674 count the recorded duration, and keep an instant that passed');
SELECT throws_ok($$SELECT pg_temp.conclude_tube(995400, 9950, 9953, 9951, 'failure', '{"failed":false,"proposed_failed":true}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'Decision override requires a reason', 'T677 refuses keeping a tube past its limit without a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude_tube(995400, 9950, 9953, 9951, 'failure', '{"failed":true,"proposed_failed":true}');
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 995400)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9950)) || pg_temp.key('decision', pg_temp.u('de', 995400)) || jsonb_build_object('read_name', 'now') || jsonb_build_object('now_instant', now())), pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 995401)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 9950)) || pg_temp.key('decision', pg_temp.u('de', 995400)) || jsonb_build_object('read_name', 'time after drying') || pg_temp.key('value', pg_temp.u('a1', 99521)) || pg_temp.key('value_resource', pg_temp.u('cc', 9950))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T307 T677 confirms the proposal with the instant and the duration it read');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.conclude_tube(995401, 9950, 9953, 9952, 'failure', '{"failed":false,"proposed_failed":true}', 1, 'It was kept cold.'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T305 T677 keeps a tube past its limit with a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9950), '2:-10 3:8 4:35 5:35 6:35 8:35 9:-10', 'T673 gives a tube failed at the weighing no instant');
SELECT lives_ok($$SELECT pg_temp.sampled_run(995302, 9950, 9953, 9951, 9952, 9950), pg_temp.sampled_run(995303, 9950, 9953, 9951, 9959, 9950); SET CONSTRAINTS ALL IMMEDIATE$$, 'T305 T677 weighs two tubes past their limit, one of them without a decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9955), pg_temp.u('cb', 9953), pg_temp.u('cb', 9952), 'process', 0);
  RESET ROLE;
  SELECT pg_temp.collection(99530, 9953, 'batch'), pg_temp.bind(9955, 9955, 99520, 99530);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.value(pg_temp.u('a1', 99530), pg_temp.u('b1', 99521), pg_temp.u('cb', 9953), 'procedure_template_argument_values', '{"float_value":2700}');
  SELECT pg_temp.insert_row('procedure_template_argument_values', pg_temp.entity(pg_temp.u('a1', 99530)) || pg_temp.key('parent_template', pg_temp.u('cb', 9953)) || pg_temp.key('step', pg_temp.u('b3', 9955))
    || pg_temp.key('child_template', pg_temp.u('cb', 9952)) || pg_temp.key('child_variable', pg_temp.u('b1', 99521)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9953);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 9960), pg_temp.u('cb', 9953), 'planned', NULL, NULL);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '2 hours' WHERE id = pg_temp.u('cc', 9960);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 9961), pg_temp.u('cb', 9952), 'planned', pg_temp.u('cc', 9960), pg_temp.u('b3', 9955));
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '2 hours' WHERE id = pg_temp.u('cc', 9961);
  RESET ROLE;
  SELECT pg_temp.record(9960, 9960, 99530, 1, '{}'), pg_temp.record(9961, 9961, 99520, 1, '{}');
  SELECT pg_temp.element(run, 9951, 1) FROM generate_series(9960, 9961) run;
  SELECT pg_temp.timed_run(996101, 9961, 9951, 9951, 25), pg_temp.timed_run(996102, 9961, 9952, 9951, 20); SET CONSTRAINTS ALL IMMEDIATE$$, 'T674 calls the protocol with 45 minutes after the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9961), '1:35', 'T674 counts the washing alone until the run records the 45 minutes its call set');
SELECT lives_ok($$SELECT pg_temp.record(99612, 9961, 99521, 1, '{"float_value":2700}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T674 records the 45 minutes');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9961), '1:25', 'T674 counts the 45 minutes the call set');
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 9956), pg_temp.u('cb', 9954), pg_temp.u('cb', 9955), 'heat', 0), pg_temp.new_step(pg_temp.u('b3', 9957), pg_temp.u('cb', 9954), pg_temp.u('cb', 9602), 'dry', 1),
    pg_temp.new_step(pg_temp.u('b3', 9958), pg_temp.u('cb', 9954), pg_temp.u('cb', 9951), 'weigh', 2);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 9956), pg_temp.u('b3', 9957)), pg_temp.new_edge(pg_temp.u('b3', 9957), pg_temp.u('b3', 9958));
  RESET ROLE;
  SELECT pg_temp.collection(99540, 9954, 'batch'), pg_temp.variable(99541, 9954, 'time after drying', 'input', '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"duration","ucum_code":"s","unit":"s","minimum_float":0,"maximum_float":100000}'), pg_temp.variable(99542, 9954, 'time after heating', 'input', '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"duration","ucum_code":"s","unit":"s","minimum_float":0,"maximum_float":100000,"default_float":3600}');
  SELECT pg_temp.iterate(9954, 9957, 99540);
  UPDATE procedure_template_steps SET waits_for_batch = FALSE, for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 99540) WHERE id IN (pg_temp.u('b3', 9957), pg_temp.u('b3', 9958));
  SELECT pg_temp.bind(9957, 9957, 96020, 99540), pg_temp.bind(9958, 9958, 99510, 99540);
  SELECT pg_temp.time_limit(9954, 9958, 9957, 99541), pg_temp.time_limit(9954, 9958, 9956, 99542);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 9954);
  SELECT pg_temp.start_run(pg_temp.u('cc', 9970), pg_temp.u('cb', 9954), 'planned', NULL, NULL);
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '2 hours' WHERE id = pg_temp.u('cc', 9970);
  RESET ROLE;
  SELECT pg_temp.record(9970, 9970, 99540, 1, '{}');
  SELECT pg_temp.element(9970, 9950 + number, number) FROM generate_series(1, 5) number;
  SELECT pg_temp.start_run(pg_temp.u('cc', 9971), pg_temp.u('cb', 9955), 'planned', pg_temp.u('cc', 9970), pg_temp.u('b3', 9956));
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '45 minutes' WHERE id = pg_temp.u('cc', 9971);
  UPDATE procedures SET status_id = 'completed', ended_at = now() - interval '40 minutes' WHERE id = pg_temp.u('cc', 9971);
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 9972), pg_temp.u('cb', 9602), 'planned', pg_temp.u('cc', 9970), pg_temp.u('b3', 9957));
  SELECT pg_temp.record(9972, 9972, 96020, 1, '{}');
  SELECT pg_temp.element(9972, 9950 + number, number) FROM generate_series(1, 4) number;
  SELECT pg_temp.loaded_sample(9972, 9950 + number, 9970, 9970) FROM generate_series(1, 4) number;
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '30 minutes' WHERE id = pg_temp.u('cc', 9972);
  UPDATE procedures SET status_id = 'completed', ended_at = now() - interval '10 minutes' WHERE id = pg_temp.u('cc', 9972);
  RESET ROLE; SET CONSTRAINTS ALL IMMEDIATE$$, 'four of five tubes are dried together in the heated oven');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9970, 9958), '1:20 2:20 3:20 4:20 5:20', 'T674 and T675 count the heating alone while the time after the drying is unwritten');
SELECT lives_ok($$SELECT pg_temp.record(9973, 9970, 99541, 1, '{"float_value":900}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T674 records the time after the drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.minutes_left(9970, 9958), '1:5 2:5 3:5 4:5 5:20', 'T673 and T675 count the end of the load for the tubes it held');
SAVEPOINT derived_values;
-- A batch of tubes is weighed in passes, and the protocol derives the mean mass.
CREATE FUNCTION pg_temp.holds_number(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, unit TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(number, template, variable_name, direction, jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float', 'unit', unit, 'minimum_float', 0, 'maximum_float', 100, 'nullable', direction <> 'input'))
$$;
CREATE FUNCTION pg_temp.correct(number INTEGER, run INTEGER, variable INTEGER, version INTEGER, reading DOUBLE PRECISION, flips BOOLEAN DEFAULT FALSE) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.record(number, run, variable, version, jsonb_build_object('float_value', reading), authz.user_id());
  PERFORM pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number)) || pg_temp.key('procedure', pg_temp.u('cc', run)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('namespace_id', authz.caller_namespace(), 'version', version, 'reason', 'The reading was checked against the notebook.', 'flips_decisions', flips));
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.derives(variable INTEGER, template INTEGER, function_id TEXT, VARIADIC arguments INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_template_derived_variables', pg_temp.key('variable', pg_temp.u('b1', variable)) || pg_temp.key('resource', pg_temp.u('cb', template)) || pg_temp.key('organization', '20000000-0000-7000-8000-000000000001')
    || jsonb_build_object('catalog_function_id', function_id, 'result_kind_id', 'number'));
  SELECT pg_temp.insert_row('procedure_template_derived_arguments', pg_temp.entity(gen_random_uuid()) || pg_temp.key('derived_variable', pg_temp.u('b1', variable)) || pg_temp.key('resource', pg_temp.u('cb', template))
    || pg_temp.key('argument_variable', pg_temp.u('b1', given.argument)) || jsonb_build_object('catalog_function_id', function_id, 'position', given.place))
    FROM unnest(arguments) WITH ORDINALITY given(argument, place)
$$;
CREATE FUNCTION pg_temp.weigh_tube(run INTEGER, tube INTEGER, reading DOUBLE PRECISION, pass BIGINT DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.sampled_run(run, 12001, 12002, 12001, 12000 + tube, 12001, pass);
  SELECT pg_temp.record(run, run, 120011, 1, jsonb_build_object('float_value', reading));
  SELECT pg_temp.complete(run)
$$;
CREATE FUNCTION pg_temp.settle_tube(number INTEGER, tube INTEGER, pass BIGINT, kind TEXT, outcome JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.insert_row('procedure_decisions', pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || pg_temp.key('parent_template', pg_temp.u('cb', 12002))
    || pg_temp.key('step', pg_temp.u('b3', 12002)) || pg_temp.key('for_each_value', pg_temp.u('a1', 12001)) || pg_temp.key('for_each_asset', pg_temp.u('da', 12000 + tube))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', pass, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()));
  SELECT pg_temp.insert_row(format('procedure_%s_decisions', kind)::REGCLASS, pg_temp.entity(pg_temp.u('de', number)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || outcome)
$$;
CREATE FUNCTION pg_temp.recomputed(variable INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s:%s', iteration, coalesce(float_value::TEXT, 'empty')), ' ' ORDER BY iteration) FROM recomputed_values('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', 12001)) WHERE variable_id = pg_temp.u('b1', variable)
$$;
CREATE FUNCTION pg_temp.means() RETURNS TEXT LANGUAGE sql AS 'SELECT pg_temp.recomputed(120022)';
CREATE FUNCTION pg_temp.derive(number INTEGER, variable INTEGER, pass BIGINT, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b1', variable), pg_temp.u('cc', 12001), 'procedure_values', jsonb_build_object('float_value', reading));
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('procedure', pg_temp.u('cc', 12001)) || pg_temp.key('procedure_template', pg_temp.u('cb', 12002)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', 1, 'iteration', pass, 'recorded_by_id', '10000000-0000-7000-8000-000000000001'))
$$;
CREATE FUNCTION pg_temp.derive_again(number INTEGER, variable INTEGER, pass BIGINT, next_version INTEGER, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.value(pg_temp.u('a1', number), pg_temp.u('b1', variable), pg_temp.u('cc', 12001), 'procedure_values', jsonb_build_object('float_value', reading));
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', number)) || pg_temp.key('procedure', pg_temp.u('cc', 12001)) || pg_temp.key('procedure_template', pg_temp.u('cb', 12002)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', next_version, 'iteration', pass, 'recorded_by_id', '10000000-0000-7000-8000-000000000001'));
  SELECT pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', number)) || pg_temp.key('procedure', pg_temp.u('cc', 12001)) || pg_temp.key('variable', pg_temp.u('b1', variable))
    || jsonb_build_object('version', next_version, 'iteration', pass, 'reason', 'The reading was checked against the notebook.', 'flips_decisions', false))
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'mean tube ' || number, pg_temp.u('d2', 2)) FROM generate_series(12001, 12004) number;
  SELECT pg_temp.new_template(pg_temp.u('cb', number), name) FROM (VALUES (12001, 'weigh one tube'), (12002, 'weigh the tubes')) templates(number, name);
  RESET ROLE;
  SELECT pg_temp.variable(120010, 12001, 'sample', 'input', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))), pg_temp.holds_number(120011, 12001, 'mass', 'output', 'mg');
  SELECT pg_temp.collection(120020, 12002, 'batch'), pg_temp.holds_number(120021, 12002, 'mass', 'local', 'mg'), pg_temp.holds_number(120022, 12002, 'mean_mass', 'local', 'g'), pg_temp.derives(120022, 12002, 'mean_of', 120021), pg_temp.holds_number(120023, 12002, 'tare', 'local', 'mg'), pg_temp.holds_number(120024, 12002, 'gross_mass', 'local', 'mg'), pg_temp.derives(120024, 12002, 'sum', 120022, 120023);
  SELECT pg_temp.holds_number(120025, 12002, 'factor', 'local', '1'), pg_temp.holds_number(120026, 12002, 'scaled_mass', 'local', 'mg'), pg_temp.derives(120026, 12002, 'product', 120024, 120025);
  SELECT pg_temp.variable(120027, 12002, 'poured_mass', 'input', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"default_float":7,"nullable":false}');
  UPDATE procedure_template_derived_variables SET instructs_variable_namespace_id = '30000000-0000-7000-8000-000000000001', instructs_variable_id = pg_temp.u('b1', 120027) WHERE variable_id = pg_temp.u('b1', 120026);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 12001);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 12002), pg_temp.u('cb', 12002), pg_temp.u('cb', 12001), 'weigh', 0);
  RESET ROLE;
  SELECT pg_temp.iterate(12002, 12002, 120020), pg_temp.bind(12021, 12002, 120010, 120020), pg_temp.bind(12022, 12002, 120011, 120021);
  UPDATE procedure_template_steps SET repeated = TRUE, waits_for_batch = FALSE WHERE id = pg_temp.u('b3', 12002);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 12002);
  SELECT pg_temp.start_run(pg_temp.u('cc', 12001), pg_temp.u('cb', 12002), 'in_progress', NULL, NULL), pg_temp.record(12001, 12001, 120020, 1, '{}');
  SELECT pg_temp.element(12001, 12000 + tube, tube) FROM generate_series(1, 3) tube;
  SET CONSTRAINTS ALL IMMEDIATE$$, 'three tubes wait for their weighing');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.means(), '1:empty', 'T599 a tube ready to be weighed leaves the mean empty');
SELECT lives_ok('SELECT pg_temp.weigh_tube(12011, 1, 10), pg_temp.weigh_tube(12012, 2, 20)', 'two weighed');
SELECT is(pg_temp.means(), '1:empty', 'T331 a partial batch has no mean');
SELECT throws_ok($$SELECT pg_temp.derive(12042, 120022, 1, 15); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'T331 refuses a mean of a partial batch');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT third;
SELECT lives_ok($$SELECT pg_temp.settle_tube(12013, 3, 1, 'skip', '{"note":"The balance broke."}')$$, 'the third is skipped');
SELECT is(pg_temp.means(), '1:15', 'T469 T605 a skipped tube is left out');
ROLLBACK TO third;
SELECT lives_ok('SELECT pg_temp.weigh_tube(12013, 3, 60)', 'the third is weighed');
SELECT is(pg_temp.means(), '1:30', 'T331 T473 T601 a whole batch has its mean, in the stored unit of its readings');
SELECT is(pg_temp.recomputed(120022) || ' | ' || pg_temp.recomputed(120024), '1:30 | 1:empty', 'a sum waits for its tare and its stored mean');
SELECT pg_temp.record(12040, 12001, 120023, 1, '{"float_value":5}'), pg_temp.record(12041, 12001, 120025, 1, '{"float_value":2}');
SELECT is(pg_temp.recomputed(120024), '1:empty', 'a sum waits for the mean to be stored');
SAVEPOINT apart;
CREATE FUNCTION pg_temp.computed(run INTEGER, variable INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT string_agg(format('%s:%s', iteration, coalesce(float_value::TEXT, 'empty')), ' ' ORDER BY iteration) FROM recomputed_values('30000000-0000-7000-8000-000000000001', pg_temp.u('cc', run)) WHERE variable_id = pg_temp.u('b1', variable)
$$;
CREATE FUNCTION pg_temp.hold_tube(run INTEGER, caller INTEGER, step INTEGER, tube INTEGER, batch INTEGER, reading DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.sampled_run(run, caller, step, 12001, tube, batch);
  SELECT pg_temp.record(run, run, 120011, 1, jsonb_build_object('float_value', reading));
  SELECT pg_temp.complete(run)
$$;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'apart tube ' || number, pg_temp.u('d2', 2)) FROM generate_series(12011, 12014) number;
  RESET ROLE;
  SELECT pg_temp.start_run(pg_temp.u('cc', 12050), pg_temp.u('cb', 12002), 'in_progress', NULL, NULL), pg_temp.record(12060, 12050, 120020, 1, '{}');
  SELECT pg_temp.element(12060, 12010 + tube, tube) FROM generate_series(1, 2) tube;
  SELECT pg_temp.hold_tube(12061, 12050, 12002, 12011, 12060, 0), pg_temp.hold_tube(12062, 12050, 12002, 12012, 12060, 0);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a second run weighs two empty tubes');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.computed(12001, 120022) || ' | ' || pg_temp.computed(12050, 120022), '1:30 | 1:0', 'T332 each run has the mean of its own batch');
SELECT lives_ok($$
  SELECT pg_temp.value(pg_temp.u('a1', 12063), pg_temp.u('b1', 120022), pg_temp.u('cc', 12050), 'procedure_values', '{"float_value":0}');
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 12063)) || pg_temp.key('procedure', pg_temp.u('cc', 12050)) || pg_temp.key('procedure_template', pg_temp.u('cb', 12002)) || pg_temp.key('variable', pg_temp.u('b1', 120022))
    || '{"version":1,"recorded_by_id":"10000000-0000-7000-8000-000000000001"}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T467 accepts a mean of zero where the recomputed one is zero');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_template(pg_temp.u('cb', 12003), 'rinse and weigh the tubes');
  RESET ROLE;
  SELECT pg_temp.collection(120030, 12003, 'batch'), pg_temp.holds_number(120031, 12003, 'mass', 'local', 'mg'), pg_temp.holds_number(120032, 12003, 'mean_mass', 'local', 'mg'), pg_temp.derives(120032, 12003, 'mean_of', 120031);
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_step(pg_temp.u('b3', 12003), pg_temp.u('cb', 12003), pg_temp.u('cb', 12001), 'rinse', 0), pg_temp.new_step(pg_temp.u('b3', 12004), pg_temp.u('cb', 12003), pg_temp.u('cb', 12001), 'weigh', 1);
  SELECT pg_temp.new_edge(pg_temp.u('b3', 12003), pg_temp.u('b3', 12004));
  RESET ROLE;
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 120030) WHERE id = pg_temp.u('b3', 12004);
  SELECT pg_temp.iterate(12003, 12003, 120030), pg_temp.bind(12031, 12003, 120010, 120030), pg_temp.bind(12032, 12004, 120010, 120030), pg_temp.bind(12033, 12004, 120011, 120031);
  UPDATE procedure_template_steps SET waits_for_batch = FALSE WHERE parent_template_id = pg_temp.u('cb', 12003);
  UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('cb', 12003);
  SELECT pg_temp.start_run(pg_temp.u('cc', 12070), pg_temp.u('cb', 12003), 'in_progress', NULL, NULL), pg_temp.record(12070, 12070, 120030, 1, '{}');
  SELECT pg_temp.element(12070, 12012 + tube, tube) FROM generate_series(1, 2) tube;
  SELECT pg_temp.hold_tube(12071, 12070, 12003, 12013, 12070, 1), pg_temp.hold_tube(12073, 12070, 12004, 12013, 12070, 40);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'one of two tubes is rinsed and weighed');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.computed(12070, 120032), '1:empty', 'T598 a tube that has yet to be rinsed leaves the mean empty');
SELECT lives_ok('SELECT pg_temp.hold_tube(12072, 12070, 12003, 12014, 12070, 1), pg_temp.hold_tube(12074, 12070, 12004, 12014, 12070, 60)', 'the other tube is rinsed and weighed');
SELECT is(pg_temp.computed(12070, 120032), '1:50', 'T598 the mean waits for the step of every tube');
ROLLBACK TO apart;
SAVEPOINT judged;
SELECT throws_ok($$SELECT pg_temp.derive(12042, 120022, 1, 31); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'T333 refuses a mean its readings do not give');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.derive(12042, 120022, 1, 30.000001); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'T467 refuses a mean beyond the tolerance');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.derive(12042, 120022, 1, 30.00000001); SET CONSTRAINTS ALL IMMEDIATE$$, 'T467 accepts a mean within the tolerance');
ROLLBACK TO judged;
SELECT throws_ok($$SELECT pg_temp.derive(12042, 120022, 2, 30); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'refuses a mean for a pass no tube reached');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.derive(12043, 120024, 1, 35); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'refuses a sum stored before its mean');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.derive(12042, 120022, 1, 30);
SELECT is(pg_temp.recomputed(120024) || ' | ' || pg_temp.recomputed(120026), '1:35 | 1:empty', 'a sum reads the stored mean');
SELECT pg_temp.derive(12043, 120024, 1, 35);
SELECT is(pg_temp.recomputed(120026), '1:70', 'a product reads the stored sum');
CREATE FUNCTION pg_temp.shown(variable_name TEXT) RETURNS TEXT LANGUAGE sql AS $$
  SELECT coalesce(string_agg(format('%s:%s', iteration, float_value), ' ' ORDER BY iteration), 'empty') FROM procedure_readings WHERE procedure_id = pg_temp.u('cc', 12001) AND name = variable_name AND float_value IS NOT NULL
$$;
CREATE FUNCTION pg_temp.read_by(decision INTEGER, variable INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT coalesce(string_agg(ltrim(right(value_id::TEXT, 6), '0'), ' ' ORDER BY version), 'empty') FROM procedure_decision_frames WHERE id = pg_temp.u('de', decision) AND variable_id = pg_temp.u('b1', variable)
$$;
CREATE FUNCTION pg_temp.questioned(decision INTEGER) RETURNS TEXT LANGUAGE sql AS $$
  SELECT coalesce(string_agg(ltrim(right(value_id::TEXT, 6), '0'), ' ' ORDER BY value_id), 'none') FROM procedure_decision_flags WHERE decision_id = pg_temp.u('de', decision)
$$;
CREATE FUNCTION pg_temp.instructed() RETURNS TEXT LANGUAGE sql AS $$
  SELECT format('%s %s', instructed_float, deviates) FROM instructed_values WHERE procedure_id = pg_temp.u('cc', 12001) AND variable_id = pg_temp.u('b1', 120027)
$$;
SAVEPOINT reading;
SELECT is(pg_temp.shown('mean_mass') || ' | ' || pg_temp.shown('scaled_mass'), '1:30 | empty', 'a run reads the derived values it stored');
SELECT pg_temp.record(12049, 12001, 120027, 1, '{"float_value":70}');
SELECT is(pg_temp.instructed(), '7 t', 'T625 a derived value not stored yet instructs nothing, and the default does');
SELECT pg_temp.derive(12044, 120026, 1, 70);
SELECT is(pg_temp.instructed(), '70 f', 'T625 a derived value instructs its input before the default');
SELECT is_empty($$SELECT 1 FROM passed_values WHERE procedure_id = pg_temp.u('cc', 12001) AND value_id = pg_temp.u('a1', 12049)$$, 'an input equal to a value its own run derived was passed by no call');
SELECT lives_ok($$SELECT pg_temp.settle_tube(12021, 1, 1, 'loop', '{"outcome_id":"again"}');
  SELECT pg_temp.insert_row('procedure_decision_inputs', pg_temp.entity(pg_temp.u('df', 12021)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || pg_temp.key('decision', pg_temp.u('de', 12021))
    || pg_temp.key('value', pg_temp.u('a1', 12042)) || pg_temp.key('value_resource', pg_temp.u('cc', 12001)) || '{"read_name":"mean_mass"}')$$, 'the rule of the first pass reads the mean');
SELECT is(pg_temp.shown('mean_mass'), 'empty', 'T602 the mean of the next pass is read as empty');
SELECT is(pg_temp.instructed(), '7 t', 'T625 an empty derived value instructs nothing');
SELECT is(pg_temp.read_by(12021, 120022) || ' | ' || pg_temp.read_by(12021, 120026), '12042 | 12044', 'T602 a decision reads the derived values of its own pass');
SELECT is(pg_temp.questioned(12021), 'none', 'the next pass flags no decision of the first');
SELECT lives_ok($$SELECT pg_temp.weigh_tube(12014, 1, 4, 2); SELECT pg_temp.derive(12048, 120022, 2, 28); SELECT pg_temp.settle_tube(12025, 1, 2, 'loop', '{"outcome_id":"done"}')$$, 'the second pass has its mean');
SELECT is(pg_temp.shown('mean_mass'), '2:28', 'T603 a run reads the mean of the last pass');
SELECT is(pg_temp.read_by(12021, 120022) || ' | ' || pg_temp.read_by(12025, 120022), '12042 | 12048', 'each decision reads the mean of its own pass');
SELECT is(pg_temp.questioned(12021), 'none', 'the mean of a later pass flags no earlier decision');
SAVEPOINT emptied;
SELECT lives_ok($$SELECT pg_temp.record(12002, 12001, 120020, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 12002)) || pg_temp.key('procedure', pg_temp.u('cc', 12001)) || pg_temp.key('variable', pg_temp.u('b1', 120020))
  || '{"version":2,"reason":"A tube was found.","flips_decisions":false}'); SELECT pg_temp.element(12002, 12000 + tube, tube) FROM generate_series(1, 4) tube$$, 'a tube joins after the decision');
SELECT is(pg_temp.read_by(12021, 120022) || ' | ' || pg_temp.shown('mean_mass'), 'empty | empty', 'T468 a mean whose batch grew is read as empty');
SELECT is(pg_temp.questioned(12021), '12042', 'T468 the decision that read it is flagged at once');
ROLLBACK TO emptied;
SELECT lives_ok($$SELECT pg_temp.correct(12031, 12012, 120011, 2, 26), pg_temp.derive_again(12045, 120022, 1, 2, 32)$$, 'a reading and the mean of the first pass are corrected');
SELECT is(pg_temp.questioned(12021) || ' | ' || pg_temp.questioned(12025), '12045 | none', 'T468 the new version flags the decision that read the old one');
SELECT ok(step_feeds('30000000-0000-7000-8000-000000000001', pg_temp.u('b3', 12002), '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 120026))
  AND NOT step_feeds('30000000-0000-7000-8000-000000000001', pg_temp.u('b3', 12002), '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 120023)), 'a step feeds the product through the mean and the sum, and not the tare');
ROLLBACK TO reading;
SAVEPOINT followed;
-- Commits as the signed-in person, whose access decides which runs must follow.
CREATE FUNCTION pg_temp.commit_as_person() RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated; SET CONSTRAINTS ALL IMMEDIATE; RESET ROLE; SET CONSTRAINTS ALL DEFERRED;
END
$$;
SELECT pg_temp.derive(12044, 120026, 1, 70);
SELECT lives_ok('SELECT pg_temp.commit_as_person()', 'three derived values are stored');
SELECT throws_ok($$SELECT pg_temp.correct(12031, 12012, 120011, 2, 26); SELECT pg_temp.commit_as_person()$$, '23514', 'Derived value differs from its current inputs', 'T176 refuses a correction that leaves the mean behind');
SELECT throws_ok($$SELECT pg_temp.correct(12031, 12012, 120011, 2, 26), pg_temp.derive_again(12045, 120022, 1, 2, 32); SELECT pg_temp.commit_as_person()$$, '23514', 'Derived value differs from its current inputs', 'T176 refuses a correction that leaves the sum behind');
SELECT throws_ok($$SELECT pg_temp.settle_tube(12022, 3, 1, 'loop', '{"outcome_id":"failed","note":"The tube leaked."}'); SELECT pg_temp.commit_as_person()$$, '23514', 'Derived value differs from its current inputs', 'refuses a failed tube that leaves the mean behind');
SELECT lives_ok($$SELECT pg_temp.correct(12031, 12012, 120011, 2, 26), pg_temp.derive_again(12045, 120022, 1, 2, 32), pg_temp.derive_again(12046, 120024, 1, 2, 37), pg_temp.derive_again(12047, 120026, 1, 2, 74); SELECT pg_temp.commit_as_person()$$, 'T176 a correction reaches every value computed from it');
SELECT pg_temp.settle_tube(12050 + tube, tube, 1, 'loop', '{"outcome_id":"done"}') FROM generate_series(1, 3) tube;
SELECT lives_ok($$SELECT pg_temp.complete(12001); SELECT pg_temp.commit_as_person()$$, 'the run completes with its derived values');
ROLLBACK TO followed;
SELECT pg_temp.settle_tube(12050 + tube, tube, 1, 'loop', '{"outcome_id":"done"}') FROM generate_series(1, 3) tube;
SELECT throws_ok($$SELECT pg_temp.complete(12001); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'Derived value differs from its current inputs', 'refuses completing a run that lacks its product');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO followed;
SELECT lives_ok($$SELECT pg_temp.settle_tube(12021, 1, 1, 'loop', '{"outcome_id":"again"}')$$, 'the first tube goes again');
SELECT is(pg_temp.means(), '1:30 2:empty', 'the pass keeps its mean and the next one is empty');
SELECT is(pg_temp.recomputed(120024) || ' | ' || pg_temp.recomputed(120026), '1:35 2:empty | 1:70 2:empty', 'the next pass is empty for every value read from the mean');
SELECT lives_ok('SELECT pg_temp.weigh_tube(12014, 1, 4, 2)', 'the first tube is weighed again');
SELECT is(pg_temp.means(), '1:30 2:28', 'the second pass has its own mean');
SELECT lives_ok($$SELECT pg_temp.correct(12031, 12012, 120011, 2, 26)$$, 'a mass is corrected');
SELECT is(pg_temp.means(), '1:32 2:30', 'T468 a corrected mass reaches both passes');
SELECT lives_ok($$SELECT pg_temp.settle_tube(12022, 3, 1, 'loop', '{"outcome_id":"failed","note":"The tube leaked."}')$$, 'the third tube failed');
SELECT is(pg_temp.means(), '1:18 2:15', 'T606 a failed tube is left out');
SAVEPOINT late;
SELECT lives_ok($$SELECT pg_temp.record(12002, 12001, 120020, 2, '{}'), pg_temp.insert_row('procedure_value_corrections', pg_temp.entity(pg_temp.u('ac', 12002)) || pg_temp.key('procedure', pg_temp.u('cc', 12001)) || pg_temp.key('variable', pg_temp.u('b1', 120020))
  || '{"version":2,"reason":"A tube was found.","flips_decisions":false}'); SELECT pg_temp.element(12002, 12000 + tube, tube) FROM generate_series(1, 4) tube$$, 'a tube joins the batch');
SELECT is(pg_temp.means(), '1:empty 2:empty', 'a late tube empties the means');
SELECT is(pg_temp.recomputed(120024) || ' | ' || pg_temp.recomputed(120026), '1:empty 2:empty | 1:empty 2:empty', 'a late tube empties what was read from the mean');
ROLLBACK TO late;
SELECT lives_ok($$SELECT pg_temp.settle_tube(12023, 2, 1, 'loop', '{"outcome_id":"again"}'); SELECT pg_temp.sampled_run(12015, 12001, 12002, 12001, 12002, 12001, 2); SELECT pg_temp.record(12015, 12015, 120011, 1, '{"float_value":99}')$$, 'the second tube is in its second pass');
SELECT is(pg_temp.means(), '1:18 2:empty', 'T600 an open run gives no reading');
SELECT lives_ok($$UPDATE procedures SET status_id = 'aborted', ended_at = now(), note = 'The balance drifted.' WHERE id = pg_temp.u('cc', 12015)$$, 'the run is aborted');
SELECT is(pg_temp.means(), '1:18 2:empty', 'T604 an aborted run gives no reading');
SAVEPOINT stopped;
SELECT lives_ok($$SELECT pg_temp.insert_row('procedure_step_stops', pg_temp.entity(pg_temp.u('e3', 12001)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || pg_temp.key('parent_template', pg_temp.u('cb', 12002)) || pg_temp.key('step', pg_temp.u('b3', 12002))
    || jsonb_build_object('stop_kind_id', 'ended', 'reason', 'The balance broke.', 'stopped_by_id', '10000000-0000-7000-8000-000000000001', 'stopped_at', now()));
  SELECT pg_temp.insert_row('procedure_step_stop_samples', pg_temp.entity(pg_temp.u('e4', 12001)) || pg_temp.key('stop', pg_temp.u('e3', 12001)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || pg_temp.key('for_each_value', pg_temp.u('a1', 12001))
    || pg_temp.key('asset', pg_temp.u('da', 12002)) || '{"stop_kind_id":"ended","iteration":2}')$$, 'the second tube is stopped in its second pass');
SELECT is(pg_temp.means(), '1:18 2:4', 'T468 a stopped tube leaves the pass it was stopped in');
SELECT lives_ok($$SELECT pg_temp.insert_row('procedure_stop_reversals', pg_temp.entity(pg_temp.u('e5', 12001)) || pg_temp.key('parent_procedure', pg_temp.u('cc', 12001)) || pg_temp.key('stop_sample', pg_temp.u('e4', 12001))
    || jsonb_build_object('reason', 'The balance works.', 'reversed_by_id', '10000000-0000-7000-8000-000000000001', 'reversed_at', now()))$$, 'the stop is reversed');
SELECT is(pg_temp.means(), '1:18 2:empty', 'T468 a reversed stop empties the pass again');
SELECT throws_ok($$UPDATE procedure_values SET iteration = 2 WHERE id = pg_temp.u('a1', 12011)$$, '23514', NULL, 'a recorded value keeps its pass');
ROLLBACK TO derived_values;
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO loads;
-- Who reads and records values. The founder shares single rows with a colleague, and with a laboratory of another organization.
SAVEPOINT access;
CREATE FUNCTION pg_temp.share(member INTEGER, shared UUID, member_role authz.role) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO user_grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, user_id, role)
    SELECT resource.namespace_id, resource.id, resource.kind, resource.organization_namespace_id, resource.organization_id, ('10000000-0000-7000-8000-00000000000' || member)::UUID, member_role
      FROM resources resource WHERE resource.id = shared
$$;
CREATE FUNCTION pg_temp.person(member INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.act('10000000-0000-7000-8000-00000000000' || member)
$$;
-- Records a value as the acting person, by default under the person's namespace and name.
CREATE FUNCTION pg_temp.records(value INTEGER, run INTEGER, variable INTEGER, payload JSONB, altered JSONB DEFAULT '{}') RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  executed procedures := (SELECT candidate FROM procedures candidate WHERE candidate.id = pg_temp.u('cc', run));
  declared value_declarations := (SELECT candidate FROM value_declarations candidate WHERE candidate.id = pg_temp.u('b1', variable));
  shared JSONB;
BEGIN
  SET LOCAL ROLE authenticated;
  shared := jsonb_build_object('namespace_id', authz.caller_namespace(), 'id', pg_temp.u('a1', value),
    'organization_namespace_id', executed.organization_namespace_id, 'organization_id', executed.organization_id);
  PERFORM pg_temp.insert_row('public.values', shared || jsonb_build_object('resource_namespace_id', executed.namespace_id, 'resource_id', executed.id, 'table_name_id', 'procedure_values',
    'declaration_namespace_id', declared.namespace_id, 'declaration_id', declared.id, 'declaration_owner_namespace_id', declared.owner_namespace_id, 'declaration_owner_id', declared.owner_id,
    'value_kind_id', declared.value_kind_id, 'storage_id', declared.storage_id, 'role_id', declared.role_id, 'maximum_length', declared.maximum_length, 'clock_checked', declared.clock_checked) || payload
    || CASE WHEN altered ? 'namespace_id' THEN jsonb_build_object('namespace_id', altered->'namespace_id') ELSE '{}' END);
  PERFORM pg_temp.insert_row('procedure_values', shared || jsonb_build_object('procedure_namespace_id', executed.namespace_id, 'procedure_id', executed.id,
    'procedure_template_namespace_id', declared.owner_namespace_id, 'procedure_template_id', declared.owner_id, 'variable_namespace_id', declared.namespace_id, 'variable_id', declared.id,
    'version', 1, 'recorded_by_id', authz.user_id(), 'recorded_at', now()) || altered);
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.collects(element INTEGER, collection INTEGER, asset INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  resource UUID := (SELECT stored.resource_id FROM public.values stored WHERE stored.id = pg_temp.u('a1', collection));
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('asset_collection_elements', pg_temp.entity(pg_temp.u('ae', element)) || pg_temp.key('collection', pg_temp.u('a1', collection)) || pg_temp.key('collection_resource', resource)
    || pg_temp.key('asset', pg_temp.u('da', asset)) || jsonb_build_object('namespace_id', authz.caller_namespace(), 'position', element));
  RESET ROLE;
END
$$;
CREATE FUNCTION pg_temp.fills(value INTEGER, asset INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  UPDATE public.values SET bound_asset_namespace_id = '30000000-0000-7000-8000-000000000001', bound_asset_id = pg_temp.u('da', asset) WHERE id = pg_temp.u('a1', value);
  RESET ROLE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.entity(UUID), pg_temp.key(TEXT, UUID), pg_temp.insert_row(REGCLASS, JSONB) TO authenticated;
SELECT lives_ok($$
  SET LOCAL ROLE authenticated;
  SELECT pg_temp.new_asset(pg_temp.u('da', number), 'flask ' || number, pg_temp.u('d2', 1)) FROM generate_series(9971, 9972) number;
  SELECT pg_temp.new_template(pg_temp.u('cb', 9971), 'weigh a flask'), pg_temp.new_template(pg_temp.u('cb', 9972), 'weigh in secret');
  RESET ROLE;
  SELECT pg_temp.variable(number, template, name, 'output', '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}')
    FROM (VALUES (99712, 9971, 'mass'), (99713, 9971, 'tare'), (99721, 9972, 'mass')) numbers(number, template, name);
  SELECT pg_temp.variable(99711, 9971, 'flask', 'output', '{"value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false,"nullable":true}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))),
    pg_temp.variable(99714, 9971, 'design', 'output', '{"value_kind_id":"asset_model","storage_id":"asset_model","nullable":true}' || pg_temp.key('asset_model', pg_temp.u('d2', 1))),
    pg_temp.variable(99715, 9971, 'batch', 'input', '{"value_kind_id":"asset_collection","storage_id":"asset_collection","role_id":"input","minimum_count":1,"maximum_count":14,"shortfall_fails":false}' || pg_temp.key('asset_model', pg_temp.u('d2', 1)));
  UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('cb', 9971), pg_temp.u('cb', 9972));
  SELECT pg_temp.start_run(pg_temp.u('cc', number), pg_temp.u('cb', 9971), 'in_progress', NULL, NULL) FROM generate_series(9971, 9972) number;
  SELECT pg_temp.record(99711, 9971, 99712, 1, '{"float_value":12}'), pg_temp.record(99721, 9972, 99712, 1, '{"float_value":13}');
  SELECT pg_temp.record(99710, 9971, 99715, 1, '{}');
  SELECT pg_temp.share(2, pg_temp.u('cc', 9971), 'reader'), pg_temp.share(2, pg_temp.u('cb', 9971), 'reader');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'two flasks are weighed and one run is shared with a colleague');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO users (id, owned_namespace_id) VALUES ('10000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000004');
SELECT pg_temp.person(4);
SET LOCAL ROLE authenticated;
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id)
  VALUES ('30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003', 'organization', '30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES ('30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000004', '50000000-0000-7000-8000-000000000005', 'project', '30000000-0000-7000-8000-000000000004', '20000000-0000-7000-8000-000000000003', 'organization');
RESET ROLE;

SELECT pg_temp.person(2);
SET LOCAL ROLE authenticated;
SELECT results_eq($$SELECT float_value FROM public.values WHERE declaration_id = pg_temp.u('b1', 99712)$$, 'VALUES (12::DOUBLE PRECISION)', 'T392 a reader of one run reads its mass and not that of the other');
RESET ROLE;
SELECT throws_ok($$SELECT pg_temp.records(99712, 9971, 99713, '{"float_value":2}')$$, '42501', 'new row violates row-level security policy for table "values"', 'T392 refuses a reader recording');
SELECT pg_temp.person(4);
SET LOCAL ROLE authenticated;
SELECT is_empty($$SELECT 1 FROM public.values WHERE declaration_id = pg_temp.u('b1', 99712)$$, 'T392 an unrelated person reads neither');
RESET ROLE;
SELECT throws_ok($$SELECT pg_temp.records(99712, 9971, 99713, '{"float_value":2}')$$, '42501', 'new row violates row-level security policy for table "values"', 'T392 refuses an unrelated person recording');
UPDATE user_grants SET role = 'writer' WHERE resource_id = pg_temp.u('cc', 9971);
SELECT pg_temp.person(2);
SELECT throws_ok($$SELECT pg_temp.records(99712, 9971, 99713, '{"float_value":2}', '{"namespace_id":"30000000-0000-7000-8000-000000000001"}')$$, '42501', 'new row violates row-level security policy for table "values"',
  'T393 refuses a value minted in the namespace of the founder');
SELECT throws_like($$SELECT pg_temp.records(99712, 9971, 99713, '{"float_value":2}', '{"recorded_by_id":"10000000-0000-7000-8000-000000000001"}')$$, 'new row violates row-level security policy % for table "procedure_values"',
  'T398 refuses a value recorded in the name of the founder');
SELECT lives_ok($$SELECT pg_temp.records(99712, 9971, 99713, '{"float_value":2}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T392 and T393 a writer of the run records under the own namespace');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT namespace_id, recorded_by_id FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 9971) AND variable_id <> pg_temp.u('b1', 99715) ORDER BY id$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::UUID, '10000000-0000-7000-8000-000000000001'::UUID), ('30000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000002')$$, 'T398 each value of the run keeps who recorded it');

SELECT pg_temp.share(2, pg_temp.u('da', 9971), 'reader');
SELECT throws_ok($$SELECT pg_temp.records(99713, 9971, 99711, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1)) || pg_temp.key('bound_asset', pg_temp.u('da', 9971)))$$, '42501',
  'new row violates row-level security policy "values_run_asset_insert" for table "values"', 'T488 refuses naming a flask the recorder reads and cannot write');
SELECT throws_ok($$SELECT pg_temp.collects(1, 99710, 9971)$$, '42501',
  'new row violates row-level security policy "asset_collection_elements_run_asset_insert" for table "asset_collection_elements"', 'T488 refuses adding it to a batch');
SAVEPOINT flask_by_model;
SELECT lives_ok($$SELECT pg_temp.records(99713, 9971, 99711, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T488 records the model alone');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.fills(99713, 9971)$$, '42501', 'new row violates row-level security policy "values_run_asset_update" for table "values"', 'T488 refuses filling in the flask later');
UPDATE user_grants SET role = 'writer' WHERE resource_id = pg_temp.u('da', 9971);
SELECT lives_ok($$SELECT pg_temp.fills(99713, 9971); SET CONSTRAINTS ALL IMMEDIATE$$, 'T488 lets a writer of the flask fill it in');
ROLLBACK TO flask_by_model;
SET CONSTRAINTS ALL DEFERRED;
UPDATE user_grants SET role = 'writer' WHERE resource_id = pg_temp.u('da', 9971);
SELECT lives_ok($$SELECT pg_temp.records(99713, 9971, 99711, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1)) || pg_temp.key('bound_asset', pg_temp.u('da', 9971))), pg_temp.collects(1, 99710, 9971); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T488 lets a writer of the flask name it and add it to a batch');
SET CONSTRAINTS ALL DEFERRED;

-- The laboratory runs the shared template in its own organization.
CREATE FUNCTION pg_temp.laboratory_run(run INTEGER, template INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  owned JSONB := jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000004', 'id', pg_temp.u('cc', run),
    'organization_namespace_id', '30000000-0000-7000-8000-000000000004', 'organization_id', '20000000-0000-7000-8000-000000000003');
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.insert_row('resources', owned || jsonb_build_object('parent_namespace_id', '30000000-0000-7000-8000-000000000004', 'parent_id', '50000000-0000-7000-8000-000000000005',
    'created_by_id', authz.caller_id(), 'kind', 'ownable', 'parent_kind', 'project'));
  PERFORM pg_temp.insert_row('procedures', owned || pg_temp.key('procedure_template', pg_temp.u('cb', template)) || jsonb_build_object('project_namespace_id', '30000000-0000-7000-8000-000000000004', 'project_id', '50000000-0000-7000-8000-000000000005',
    'table_name_id', 'procedures', 'status_id', 'in_progress', 'root_procedure_namespace_id', '30000000-0000-7000-8000-000000000004', 'root_procedure_id', pg_temp.u('cc', run), 'started_at', now(), 'performed_by_id', authz.caller_id()));
  RESET ROLE;
END
$$;
SELECT pg_temp.share(4, pg_temp.u('cb', 9971), 'reader');
SELECT pg_temp.person(4);
SELECT throws_ok('SELECT pg_temp.laboratory_run(9973, 9972)', '42501', 'new row violates row-level security policy for table "procedures"', 'T394 refuses running a template the laboratory does not read');
SELECT lives_ok($$SELECT pg_temp.laboratory_run(9973, 9971), pg_temp.records(99731, 9973, 99712, '{"float_value":14}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T394 the laboratory records a mass declared by the shared template');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.records(99732, 9973, 99714, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2)))$$, '42501', 'new row violates row-level security policy for table "values"',
  'T395 refuses a model the laboratory does not read');
SELECT lives_ok($$SELECT pg_temp.records(99732, 9973, 99714, pg_temp.key('bound_asset_model', pg_temp.u('d2', 1))); SET CONSTRAINTS ALL IMMEDIATE$$, 'T395 records the external model the shared template names');
SET CONSTRAINTS ALL DEFERRED;

-- What a readable template or run names is read with it.
SELECT pg_temp.share(4, pg_temp.u('cb', 10), 'reader');
CREATE FUNCTION pg_temp.nested_reads() RETURNS TEXT LANGUAGE sql AS $$
  SELECT format('%s fixed arguments, %s variables', (SELECT count(*) FROM procedure_template_argument_values fixed JOIN public.values stored ON (stored.namespace_id, stored.id) = (fixed.namespace_id, fixed.id) WHERE fixed.parent_template_id = pg_temp.u('cb', 10)),
    (SELECT count(*) FROM procedure_template_variables named WHERE named.procedure_template_id IN (SELECT called.child_template_id FROM procedure_template_step_alternatives called WHERE called.parent_template_id = pg_temp.u('cb', 10))))
$$;
GRANT EXECUTE ON FUNCTION pg_temp.nested_reads() TO authenticated;
CREATE TEMPORARY TABLE nested AS SELECT pg_temp.nested_reads() AS founder;
GRANT SELECT ON nested TO authenticated;
SELECT matches((SELECT founder FROM nested), '^[1-9]\d* fixed arguments, [1-9]\d* variables$', 'the shared template fixes arguments of the templates it calls');
SET LOCAL ROLE authenticated;
SELECT is(pg_temp.nested_reads(), (SELECT founder FROM nested), 'T399 a reader of the template reads its fixed arguments and the variables of the templates it calls');
SELECT is((SELECT count(*) FROM readable_models() WHERE id = pg_temp.u('d2', 1)), 1::BIGINT, 'T494 a declaration of a readable template opens the model it names');
RESET ROLE;
SELECT pg_temp.person(1);
SELECT lives_ok($$SELECT pg_temp.record(99714, 9971, 99714, 1, pg_temp.key('bound_asset_model', pg_temp.u('d2', 2))); SET CONSTRAINTS ALL IMMEDIATE$$, 'the founder records the design of the flask');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.person(2);
SET LOCAL ROLE authenticated;
SELECT is((SELECT count(*) FROM asset_models WHERE id = pg_temp.u('d2', 2)), 1::BIGINT, 'T494 a value of a readable run opens the model it names');
RESET ROLE;
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
  SELECT '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', ('10000000-0000-7000-8000-00000000000' || member)::UUID FROM unnest(ARRAY[2, 4]) member;
SET LOCAL ROLE authenticated;
SELECT is_empty('SELECT 1 FROM asset_models', 'T494 a blocked colleague reads no model through a run');
SELECT is_empty('SELECT 1 FROM readable_runs()', 'T495 nor any run below a shared one');
RESET ROLE;
SELECT pg_temp.person(4);
SET LOCAL ROLE authenticated;
SELECT is(pg_temp.nested_reads(), '0 fixed arguments, 0 variables', 'T399 a blocked laboratory reads nothing of the shared template');
SELECT is_empty('SELECT 1 FROM asset_models', 'T494 and no model through it');
RESET ROLE;
ROLLBACK TO access;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
-- Archiving the topmost run and a model reaches their values, and leaves what was recorded as it was.
SELECT lives_ok($$
  UPDATE resources SET archived_at = now() WHERE id IN (pg_temp.u('cc', 41), pg_temp.u('d2', 1), pg_temp.u('da', 1), pg_temp.u('cb', 10), pg_temp.u('cb', 11));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T440 archives a run, a model, an asset and two templates that own values');
SELECT is((SELECT count(*) FROM public.values WHERE resource_id IN (pg_temp.u('cc', 41), pg_temp.u('d2', 1), pg_temp.u('da', 1), pg_temp.u('cb', 10), pg_temp.u('cb', 11)) AND NOT archived),
  0::BIGINT, 'T440 archives every value of an archived owner');
SELECT is((SELECT bool_and(archived) FROM (SELECT archived FROM procedure_values WHERE procedure_id = pg_temp.u('cc', 41)
    UNION ALL SELECT archived FROM model_property_values WHERE asset_model_id = pg_temp.u('d2', 1)
    UNION ALL SELECT archived FROM asset_property_values WHERE asset_id = pg_temp.u('da', 1)
    UNION ALL SELECT archived FROM procedure_template_argument_values WHERE parent_template_id = pg_temp.u('cb', 10)
    UNION ALL SELECT archived FROM procedure_template_constraint_argument_values WHERE procedure_template_id = pg_temp.u('cb', 10)
    UNION ALL SELECT archived FROM procedure_template_origin_condition_values WHERE procedure_template_id = pg_temp.u('cb', 11)) owned), TRUE,
  'T440 archives the owner row of every such value');
SELECT is((SELECT archived FROM public.values WHERE id = pg_temp.u('a1', 402)), FALSE, 'T440 leaves the value of a model below the archived one');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$SELECT pg_temp.record(142, 501, 5, 1, jsonb_build_object('instant_value', now()), NULL); SET CONSTRAINTS ALL IMMEDIATE$$,
  '%constraint "procedure_values_one_recorder"%', 'T443 refuses a reading that names nobody');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_like($$
  SELECT pg_temp.value(pg_temp.u('a1', 143), pg_temp.u('b1', 5), pg_temp.u('cc', 501), 'procedure_values', jsonb_build_object('instant_value', now()));
  SELECT pg_temp.insert_row('procedure_values', pg_temp.entity(pg_temp.u('a1', 143))
    || pg_temp.key('procedure', pg_temp.u('cc', 501)) || pg_temp.key('procedure_template', pg_temp.u('cb', 1)) || pg_temp.key('variable', pg_temp.u('b1', 5))
    || pg_temp.key('recorded_by_installation', pg_temp.u('f2', 1)) || '{"version":1,"recorded_by_id":"10000000-0000-7000-8000-000000000001"}')$$,
  '%constraint "procedure_values_one_recorder"%', 'T443 refuses a reading that names a user and an installation');
SET CONSTRAINTS ALL DEFERRED;
SELECT * FROM finish();
ROLLBACK;
