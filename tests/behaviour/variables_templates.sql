\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(517);

SELECT set_eq($$SELECT id, storage_id::text FROM value_kinds$$,
  $$VALUES ('number', 'float'), ('integer', 'integer'), ('boolean', 'boolean'), ('text', 'text'), ('choice', 'text'), ('molecular_formula', 'text'),
    ('json', 'text'), ('instant', 'instant'), ('point', 'point'), ('uuid', 'uuid'), ('asset', 'asset'), ('asset_model', 'asset_model'),
    ('asset_collection', 'asset_collection')$$,
  'T1 T400 each kind names its storage');
SELECT is(enum_range(NULL::value_storage)::text[],
  ARRAY['float', 'integer', 'boolean', 'text', 'instant', 'point', 'uuid', 'asset', 'asset_model', 'asset_collection'],
  'T400 the storages are the closed set, with no storage for `json`');
SELECT set_eq($$SELECT id FROM variable_directions$$, ARRAY['input', 'output', 'local'], 'T7 a variable is an input, an output or local');
SELECT set_eq($$SELECT id FROM decision_kinds$$, ARRAY['branch', 'loop', 'failure', 'skip'], 'T7 a decision is a branch, a loop, a failure or a skip');
SELECT set_eq($$SELECT id FROM step_cases$$, ARRAY['failure'], 'T7 a statement answers a failure');
SELECT set_eq($$SELECT id FROM statement_actions$$, ARRAY['nothing', 'instruction', 'step'], 'T7 a statement does nothing, instructs or runs a step');
SELECT set_eq($$SELECT id FROM stop_kinds$$, ARRAY['ended'], 'T7 a step is ended');
SELECT set_eq($$SELECT id FROM origin_presences$$, ARRAY['required', 'forbidden', 'hidden'], 'T402 an origin is required, forbidden or hidden');
SELECT set_eq($$SELECT id FROM unit_rules$$, ARRAY['any', 'unit', 'parameter', 'product'], 'T607 a unit rule is one of the four forms');
SELECT set_eq($$SELECT id FROM catalog_function_uses$$, ARRAY['constraint', 'derived', 'recipe_condition', 'containment_condition'],
  'T403 a catalog function is used as a constraint, a derived value, a recipe condition or a containment condition');

-- A flask model and a tall flask below it, whose properties the declarations below describe.
SELECT pg_temp.new_model('a1000000-0000-7000-8000-000000000001', 'flask', NULL);
SELECT pg_temp.new_model('a1000000-0000-7000-8000-000000000002', 'tall flask', 'a1000000-0000-7000-8000-000000000001');

-- Catalog functions are written by migrations, and the declarations have no grant until their rules arrive, so the
-- rows from here on are written by the owner of the schema.
RESET ROLE;
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id) VALUES
    ('example_constraint', 'boolean', 'constraint', 'Example constraint', 'Holds when its arguments meet the example.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000001')$$,
  'T403 a function used as a constraint holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, result_unit_rule_id, owner_namespace_id, owner_id) VALUES
    ('example_derived', 'number', 'derived', 'Example derived value', 'Computes the example from its arguments.', 'any', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000002')$$,
  'T403 a function used as a derived value holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id) VALUES
    ('example_recipe_condition', 'boolean', 'recipe_condition', 'Minimum share of a family of ingredients', 'Holds when the family makes up at least the share.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000003')$$,
  'a function used as a recipe condition holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id) VALUES
    ('example_containment_condition', 'boolean', 'containment_condition', 'Holds at most', 'Holds when the container holds at most the amount.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000004')$$,
  'a function used as a containment condition holds its label and description');

-- One declaration with the limits of its storage, keyed in the founder's namespace and owned by its model.
CREATE FUNCTION pg_temp.declare(declaration JSONB) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.value_declarations (namespace_id, id, organization_namespace_id, organization_id, owner_namespace_id, owner_id,
      table_name_id, value_kind_id, storage_id, quantity_kind_id, ucum_code, unit, minimum_float, maximum_float, tolerance_percentage,
      range_enforcement_id, default_float, minimum_integer, maximum_integer, default_integer, default_boolean, maximum_length,
      default_text, clock_checked, nullable, asset_model_namespace_id, asset_model_id,
      asset_model_organization_namespace_id, asset_model_organization_id, typing_declaration_namespace_id, typing_declaration_id,
      role_id, requires_asset, placed_into_declaration_namespace_id, placed_into_declaration_id, retrieved_from_declaration_namespace_id,
      retrieved_from_declaration_id, minimum_count, maximum_count, shortfall_fails)
    SELECT declared.namespace_id, declared.id, declared.organization_namespace_id, declared.organization_id, declared.owner_namespace_id,
      declared.owner_id, declared.table_name_id, declared.value_kind_id, declared.storage_id, declared.quantity_kind_id,
      (SELECT ucum_code FROM quantity_kinds WHERE id = declared.quantity_kind_id), declared.unit,
      declared.minimum_float, declared.maximum_float, declared.tolerance_percentage, declared.range_enforcement_id, declared.default_float,
      declared.minimum_integer, declared.maximum_integer, declared.default_integer, declared.default_boolean, declared.maximum_length,
      declared.default_text, declared.clock_checked, coalesce(declared.nullable, false), declared.asset_model_namespace_id, declared.asset_model_id,
      CASE WHEN declared.asset_model_id IS NOT NULL THEN coalesce(declared.asset_model_organization_namespace_id, declared.organization_namespace_id) END,
      CASE WHEN declared.asset_model_id IS NOT NULL THEN coalesce(declared.asset_model_organization_id, declared.organization_id) END,
      declared.typing_declaration_namespace_id, declared.typing_declaration_id, declared.role_id, declared.requires_asset,
      declared.placed_into_declaration_namespace_id, declared.placed_into_declaration_id, declared.retrieved_from_declaration_namespace_id,
      declared.retrieved_from_declaration_id, declared.minimum_count, declared.maximum_count, declared.shortfall_fails
    FROM jsonb_populate_record(NULL::public.value_declarations, declaration) declared;
$$;
-- A property of `model` named `property_name`, with the kind and the limits `limits` states.
CREATE FUNCTION pg_temp.property(property UUID, model UUID, property_name TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000001', 'id', property,
      'organization_namespace_id', '30000000-0000-7000-8000-000000000001', 'organization_id', '20000000-0000-7000-8000-000000000001',
      'owner_namespace_id', '30000000-0000-7000-8000-000000000001', 'owner_id', model, 'table_name_id', 'model_property_declarations') || limits);
  INSERT INTO public.model_property_declarations (namespace_id, id, model_namespace_id, model_id, name, organization_namespace_id, organization_id)
    VALUES ('30000000-0000-7000-8000-000000000001', property, '30000000-0000-7000-8000-000000000001', model, property_name,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
$$;

SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'volume',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0,
      "maximum_float": "Infinity", "tolerance_percentage": 5, "range_enforcement_id": "guideline", "default_float": 0.0005}')$$,
  'T8 T10 T11 T12 T409 T413 T414 a property holds number limits, a finite default and a positive tolerance');
SELECT is((SELECT (owner_namespace_id, owner_id)::text FROM value_declarations WHERE id = 'a2000000-0000-7000-8000-000000000001'),
  '(30000000-0000-7000-8000-000000000001,a1000000-0000-7000-8000-000000000001)', 'T415 a property declaration names its model as its owner');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000002', 'a1000000-0000-7000-8000-000000000001', 'storage temperature',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "temperature", "unit": "K", "minimum_float": 193.15,
      "maximum_float": "Infinity"}')$$,
  'T608 a number with a minimum and no maximum is declared');
SELECT is((SELECT maximum_float FROM value_declarations WHERE id = 'a2000000-0000-7000-8000-000000000002'), 'Infinity'::DOUBLE PRECISION,
  'T608 an absent maximum is stored as its infinity');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000003', 'a1000000-0000-7000-8000-000000000001', 'piece count',
    '{"value_kind_id": "integer", "storage_id": "integer", "minimum_integer": -9223372036854775808, "maximum_integer": 9223372036854775807,
      "default_integer": 1}')$$,
  'T13 T14 T409 T608 an integer holds the BIGINT limits, a default within them and no unit');
SELECT is((SELECT (minimum_integer, maximum_integer)::text FROM value_declarations WHERE id = 'a2000000-0000-7000-8000-000000000003'),
  '(-9223372036854775808,9223372036854775807)', 'T608 an absent integer bound is stored as the BIGINT limit');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000004', 'a1000000-0000-7000-8000-000000000001', 'sterile',
    '{"value_kind_id": "boolean", "storage_id": "boolean", "default_boolean": true}')$$,
  'T15 a boolean declaration carries its default');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000005', 'a1000000-0000-7000-8000-000000000001', 'grade',
    '{"value_kind_id": "text", "storage_id": "text", "maximum_length": 1}')$$,
  'T16 a text of at most one character is declared');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000006', 'a1000000-0000-7000-8000-000000000001', 'notes',
    '{"value_kind_id": "text", "storage_id": "text", "maximum_length": 65536, "default_text": "none"}')$$,
  'T16 T17 a text of at most 65536 characters is declared with a default that fits');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000007', 'a1000000-0000-7000-8000-000000000001', 'calibrated at',
    '{"value_kind_id": "instant", "storage_id": "instant", "clock_checked": false}')$$,
  'T19 an instant declaration carries its clock flag');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000008', 'a1000000-0000-7000-8000-000000000001', 'colour',
    '{"value_kind_id": "choice", "storage_id": "text"}')$$,
  'a choice declaration holds no limit of its own');
SELECT lives_ok($$INSERT INTO declaration_choices (namespace_id, id, declaration_namespace_id, declaration_id, resource_namespace_id, resource_id,
    choice, position, is_default, organization_namespace_id, organization_id) VALUES
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'red', 1, true, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'green', 2, false, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'blue', 3, false, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T20 T21 T22 T23 T416 choices have distinct text and positions, one default and their declaration owner');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000009', 'a1000000-0000-7000-8000-000000000001', 'formula',
      '{"value_kind_id": "molecular_formula", "storage_id": "text"}'),
    pg_temp.property('a2000000-0000-7000-8000-000000000010', 'a1000000-0000-7000-8000-000000000001', 'origin',
      '{"value_kind_id": "point", "storage_id": "point"}'),
    pg_temp.property('a2000000-0000-7000-8000-000000000011', 'a1000000-0000-7000-8000-000000000001', 'batch identifier',
      '{"value_kind_id": "uuid", "storage_id": "uuid"}')$$,
  'T34 a formula, a point and an identifier are declared without a default');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000012', 'a1000000-0000-7000-8000-000000000001', 'settings',
    '{"value_kind_id": "json", "storage_id": "text", "maximum_length": 4096}')$$,
  'T405 a json declaration holds the maximum length of a text and no default');
SELECT lives_ok($$SELECT pg_temp.property(('a2000000-0000-7000-8000-0000000001' || to_char(position, 'FM00'))::uuid,
    'a1000000-0000-7000-8000-000000000001', 'measure in ' || unit,
    jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float', 'unit', unit, 'minimum_float', '-Infinity', 'maximum_float', 'Infinity'))
    FROM unnest(ARRAY['uL', 'Cel', 'mg/kg/min', '{rpm}', 'm2', 'm', 'm.s', 's.m']) WITH ORDINALITY AS unit_list (unit, position)$$,
  'T10 T406 T641 numbers accept strict UCUM units, annotations and either product order');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000013', 'a1000000-0000-7000-8000-000000000001', 'tare',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity"}')$$,
  'T407 a number declared in milligrams names the kind of mass');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000014', 'a1000000-0000-7000-8000-000000000001', 'fill volume',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0.00001,
      "maximum_float": "Infinity", "range_enforcement_id": "strict"}')$$,
  'T412 a strict number holds a finite bound');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000015', 'a1000000-0000-7000-8000-000000000002', 'neck length',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "length", "unit": "mm", "minimum_float": 0, "maximum_float": "Infinity"}')$$,
  'T417 a model below another declares a name its ancestor does not declare');
SELECT is((SELECT count(DISTINCT name) = count(*) FROM model_property_declarations WHERE model_id = 'a1000000-0000-7000-8000-000000000001'),
  true, 'the properties of one model have distinct names');
SELECT lives_ok($$
  INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id) VALUES
    ('example_bound', 'boolean', 'constraint', 'Example bound', 'Holds when the value is at least the bound.', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000006');
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', declared.id,
      'owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'owner_id', 'a4f00000-0000-7000-8000-000000000006',
      'table_name_id', 'catalog_function_parameters', 'value_kind_id', 'number', 'storage_id', 'float',
      'minimum_float', '-Infinity', 'maximum_float', 'Infinity'))
    FROM (VALUES ('a4000000-0000-7000-8000-000000000003'::uuid), ('a4000000-0000-7000-8000-000000000004')) declared (id);
  INSERT INTO catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position, name, label, description, names_property,
      value_kind_id, unit_rule_id, unit_position, ratio_scale) VALUES
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000006', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000003', 'example_bound', 1, 'value', 'Value',
      'The value compared with the bound.', false, 'number', 'any', NULL, false),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000006', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000004', 'example_bound', 2, 'bound', 'Bound',
      'The least admissible value, in the unit of the value.', false, 'number', 'parameter', 1, false)$$,
  'T609 T615 a parameter of a catalog function is a declaration holding its kind and both bounds');
SELECT is((SELECT count(*) FROM value_declarations WHERE table_name_id = 'catalog_function_parameters'
    AND owner_id = 'a4f00000-0000-7000-8000-000000000006' AND organization_id IS NULL), 2::BIGINT,
  'T609 a parameter declaration has no owning resource and belongs to no organization');
SELECT is((SELECT (value_kind_id, minimum_float, maximum_float, unit)::text FROM value_declarations WHERE id = 'a4000000-0000-7000-8000-000000000002'),
  '(number,-Infinity,Infinity,)', 'T609 the bound of a catalog function holds its kind, both bounds and no unit of its own');

-- Names a row of the template cases by its kind prefix and number.
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;

CREATE FUNCTION pg_temp.store_property(value_id UUID, declaration UUID, payload JSONB) RETURNS VOID LANGUAGE sql AS $$
  SET CONSTRAINTS public.values_owner_row DEFERRED;
  INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id, table_name_id,
      declaration_namespace_id, declaration_id, declaration_owner_namespace_id, declaration_owner_id, value_kind_id, storage_id,
      maximum_length, role_id, text_value, uuid_value, point_value, bound_asset_model_namespace_id, bound_asset_model_id, bound_asset_namespace_id, bound_asset_id)
    SELECT declared.namespace_id, value_id, declared.organization_namespace_id, declared.organization_id, declared.owner_namespace_id,
      declared.owner_id, 'model_property_values', declared.namespace_id, declared.id, declared.owner_namespace_id, declared.owner_id,
      declared.value_kind_id, declared.storage_id, declared.maximum_length, declared.role_id, payload ->> 'text', (payload ->> 'uuid')::uuid,
      postgis.ST_GeogFromText(payload ->> 'point'), (payload ->> 'model_namespace')::uuid, (payload ->> 'model')::uuid,
      (payload ->> 'asset_namespace')::uuid, (payload ->> 'asset')::uuid
    FROM value_declarations declared WHERE declared.id = declaration;
  INSERT INTO model_property_values (namespace_id, id, organization_namespace_id, organization_id, asset_model_namespace_id, asset_model_id,
      declaration_namespace_id, declaration_id, declaration_model_namespace_id, declaration_model_id)
    SELECT namespace_id, value_id, organization_namespace_id, organization_id, owner_namespace_id, owner_id,
      namespace_id, id, owner_namespace_id, owner_id FROM value_declarations WHERE id = declaration;
$$;

SELECT lives_ok($$
  INSERT INTO value_kinds (id, storage_id) VALUES ('external_code', 'text');
  SELECT pg_temp.property(pg_temp.u('e1', 2), 'a1000000-0000-7000-8000-000000000001', 'external code',
    '{"value_kind_id":"external_code","storage_id":"text","maximum_length":64}');
  SELECT pg_temp.store_property(pg_temp.u('e2', 2), pg_temp.u('e1', 2), '{"text":"ABC-123"}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T2 adds a text kind without adding a payload column');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('e2', 2)), 'ABC-123',
  'T2 reads the later kind through text storage');
SELECT lives_ok($$SELECT pg_temp.store_property(pg_temp.u('e2', 4), 'a2000000-0000-7000-8000-000000000011',
    '{"uuid":"ffffffff-ffff-4fff-8fff-ffffffffffff"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T4 and T6 store an external identifier without a database reference');
SELECT is((SELECT uuid_value FROM public.values WHERE id = pg_temp.u('e2', 4)), 'ffffffff-ffff-4fff-8fff-ffffffffffff'::uuid,
  'T4 and T6 retain the UUID payload');
SELECT lives_ok($$SELECT pg_temp.store_property(pg_temp.u('e2', 5), 'a2000000-0000-7000-8000-000000000010',
    '{"point":"SRID=4326;POINT(9 45)"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T5 stores a point');
SELECT is((SELECT postgis.ST_AsText(point_value::postgis.geometry) FROM public.values WHERE id = pg_temp.u('e2', 5)), 'POINT(9 45)',
  'T5 reads the stored point');
SELECT lives_ok($$SELECT pg_temp.store_property(pg_temp.u('e2', 401), 'a2000000-0000-7000-8000-000000000012',
    '{"text":"{\"gradient\":[10,20]}"}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T401 stores a JSON model property');
SELECT is((SELECT text_value FROM public.values WHERE id = pg_temp.u('e2', 401)), '{"gradient":[10,20]}',
  'T401 reads the JSON model property');
SET CONSTRAINTS ALL DEFERRED;

-- A variable of `template` named `variable_name`, with the kind and the limits `limits` states.
CREATE FUNCTION pg_temp.variable(variable UUID, template UUID, variable_name TEXT, direction TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000001', 'id', variable,
      'organization_namespace_id', '30000000-0000-7000-8000-000000000001', 'organization_id', '20000000-0000-7000-8000-000000000001',
      'owner_namespace_id', '30000000-0000-7000-8000-000000000001', 'owner_id', template, 'table_name_id', 'procedure_template_variables')
    || limits);
  INSERT INTO public.procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, direction_id,
      organization_namespace_id, organization_id)
    VALUES (coalesce((limits->>'namespace_id')::uuid, '30000000-0000-7000-8000-000000000001'), variable, '30000000-0000-7000-8000-000000000001', template, variable_name, direction,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
$$;
-- Binds `child_variable` of the alternative `child` of `step` to `parent_variable`, copying the name of an output that may be empty unless `misstated`.
CREATE FUNCTION pg_temp.call_binding(binding UUID, step UUID, child UUID, child_variable UUID, parent_variable UUID, misstated BOOLEAN DEFAULT false) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_call_bindings (namespace_id, id, organization_namespace_id, organization_id, step_namespace_id, step_id,
      parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id,
      child_template_organization_id, child_variable_namespace_id, child_variable_id, child_direction_id, parent_variable_namespace_id, parent_variable_id,
      child_has_asset_model, child_has_role, child_asset_model_namespace_id, child_asset_model_id, child_role_id,
      child_value_kind_id, parent_value_kind_id, child_empty_output_name, batch_asset_model_namespace_id, batch_asset_model_id,
      batch_asset_model_organization_namespace_id, batch_asset_model_organization_id)
    SELECT '30000000-0000-7000-8000-000000000001', binding, step_row.organization_namespace_id, step_row.organization_id, step_row.namespace_id,
      step_row.id, step_row.parent_template_namespace_id, step_row.parent_template_id, '30000000-0000-7000-8000-000000000001', child,
      pg_temp.organization_ns(child), pg_temp.organization(child), '30000000-0000-7000-8000-000000000001', child_variable,
      (SELECT variable.direction_id FROM public.procedure_template_variables variable WHERE variable.id = child_variable),
      '30000000-0000-7000-8000-000000000001', parent_variable,
      declaration.asset_model_id IS NOT NULL, declaration.role_id IS NOT NULL,
      declaration.asset_model_namespace_id, declaration.asset_model_id, declaration.role_id,
      declaration.value_kind_id, parent_declaration.value_kind_id,
      (SELECT variable.name FROM public.procedure_template_variables variable WHERE variable.id = child_variable
          AND (variable.direction_id = 'output' AND declaration.nullable
            AND num_nonnulls(declaration.default_float, declaration.default_integer, declaration.default_boolean, declaration.default_text) = 0
            AND NOT EXISTS (SELECT 1 FROM public.declaration_choices choice WHERE choice.declaration_id = child_variable AND choice.is_default)) <> misstated),
      CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_namespace_id END,
      CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_id END,
      CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_organization_namespace_id END,
      CASE WHEN declaration.value_kind_id = 'asset' AND parent_declaration.value_kind_id = 'asset_collection' THEN parent_declaration.asset_model_organization_id END
    FROM public.procedure_template_steps step_row
    JOIN public.value_declarations declaration
      ON declaration.namespace_id = '30000000-0000-7000-8000-000000000001' AND declaration.id = child_variable
    JOIN public.value_declarations parent_declaration
      ON parent_declaration.namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_declaration.id = parent_variable
    WHERE step_row.id = step;
$$;
-- A rule of `template` reading each of `names`.
CREATE FUNCTION pg_temp.rule(rule UUID, template UUID, rule_expression TEXT, names TEXT[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.new_rule(rule, template, rule_expression);
  INSERT INTO public.procedure_template_rule_reads (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, rule_namespace_id, rule_id, name)
    SELECT '30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', template, '30000000-0000-7000-8000-000000000001', rule, read_name
    FROM unnest(names) read_name;
$$;
-- A requirement of `template` on its input `input_variable`, naming `required_variable` of `required_template`.
CREATE FUNCTION pg_temp.requirement(requirement UUID, template UUID, input_variable UUID, required_template UUID, required_variable UUID,
    presence TEXT, details JSONB) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_origin_requirements (namespace_id, id, organization_namespace_id, organization_id,
      procedure_template_namespace_id, procedure_template_id, input_variable_namespace_id, input_variable_id, input_value_kind_id, required_template_namespace_id,
      required_template_id, required_template_organization_namespace_id, required_template_organization_id, required_variable_namespace_id,
      required_variable_id, presence_id, through_sources, maximum_age,
      range_enforcement_id, hidden_variable_namespace_id, hidden_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', requirement, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', template, '30000000-0000-7000-8000-000000000001', input_variable,
      (SELECT declaration.value_kind_id FROM public.value_declarations declaration WHERE declaration.id = input_variable),
      '30000000-0000-7000-8000-000000000001', required_template,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', required_variable, presence,
      coalesce((details ->> 'through_sources')::boolean, false), (details ->> 'maximum_age')::integer,
      coalesce(details ->> 'range_enforcement_id', 'strict'),
      CASE WHEN details ? 'hidden_variable_id' THEN '30000000-0000-7000-8000-000000000001'::uuid END, (details ->> 'hidden_variable_id')::uuid);
$$;
-- Stores the bound 5 of `at_least` at `argument_position` of the constraint or condition `owner` of `template`, in `owner_table`.
CREATE FUNCTION pg_temp.fixed_value(identifier UUID, template UUID, owner_table TEXT, owner_kind TEXT, owner UUID, argument_position INTEGER)
RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET CONSTRAINTS public.values_owner_row DEFERRED;
  INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id, table_name_id,
      declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, value_kind_id, storage_id, float_value)
    VALUES ('30000000-0000-7000-8000-000000000001', identifier, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', template, owner_table::public.table_kind, 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      ('a4000000-0000-7000-8000-00000000000' || argument_position)::uuid, 'number', 'float', 5);
  EXECUTE format('INSERT INTO %I (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id,
      %I, %I, catalog_function_id, position, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id)
    VALUES (%L, %L, %L, %L, %L, %L, %L, %L, %L, %s, %L, %L, %L, %L)', owner_table, owner_kind || '_namespace_id', owner_kind || '_id',
    '30000000-0000-7000-8000-000000000001', identifier, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', template, '30000000-0000-7000-8000-000000000001', owner, 'at_least', argument_position,
    'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', ('a4000000-0000-7000-8000-00000000000' || argument_position)::uuid);
END
$$;
CREATE FUNCTION pg_temp.publish(template UUID) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_templates SET state_id = 'published' WHERE id = template;
$$;
-- A required number parameter, which lets a template holding only variables publish under the slot model.
CREATE FUNCTION pg_temp.parameter(parameter UUID, template UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, name, value_kind_id, quantity_kind_id, required)
    VALUES ('30000000-0000-7000-8000-000000000001', parameter, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', template, 'note', 'number', 'ratio', FALSE);
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.publish(UUID), pg_temp.parameter(UUID, UUID) TO authenticated;

-- Leaf templates: weighing a sample, weighing it again, drying it, allocating an animal to a group and measuring it.
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', n), template_name)
  FROM (VALUES (1, 'weigh'), (2, 'weigh again'), (3, 'dry'), (20, 'allocate to group'), (21, 'measure infarct size')) leaf (n, template_name);
SELECT pg_temp.parameter(pg_temp.u('7b', n), pg_temp.u('cb', n)) FROM unnest(ARRAY[1, 2, 3, 20, 21]) n;
RESET ROLE;
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 1), pg_temp.u('cb', 1), 'sample', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": false}');
  SELECT pg_temp.variable(pg_temp.u('b1', 2), pg_temp.u('cb', 1), 'mass', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity"}');
  SELECT pg_temp.variable(pg_temp.u('b1', 11), pg_temp.u('cb', 2), 'sample', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": false}');
  SELECT pg_temp.variable(pg_temp.u('b1', 12), pg_temp.u('cb', 2), 'mass', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T8 T9 T24 T27 T28 T415 two templates each declare mass and an asset input with its model and role');
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 3), pg_temp.u('cb', 1), 'previous mass', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity",
      "nullable": true}');
  UPDATE procedure_template_variables SET previous_of_variable_namespace_id = '30000000-0000-7000-8000-000000000001', previous_of_variable_id = pg_temp.u('b1', 2)
    WHERE id = pg_temp.u('b1', 3);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T31 T32 T33 T416 a local follows an output of its kind in its template');
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 21), pg_temp.u('cb', 3), 'sample', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": false}');
  SELECT pg_temp.variable(pg_temp.u('b1', 22), pg_temp.u('cb', 3), 'moisture', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "ratio", "unit": "%", "minimum_float": 0, "maximum_float": 100}');
  SELECT pg_temp.variable(pg_temp.u('b1', 51), pg_temp.u('cb', 20), 'group', 'output', '{"value_kind_id": "text", "storage_id": "text", "maximum_length": 64}');
  SELECT pg_temp.variable(pg_temp.u('b1', 52), pg_temp.u('cb', 20), 'weight', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "g", "minimum_float": 0, "maximum_float": "Infinity"}');
  SELECT pg_temp.variable(pg_temp.u('b1', 53), pg_temp.u('cb', 20), 'animal', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": true}');
  SELECT pg_temp.variable(pg_temp.u('b1', 61), pg_temp.u('cb', 21), 'animal', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": true}');
  SELECT pg_temp.variable(pg_temp.u('b1', 62), pg_temp.u('cb', 21), 'body weight', 'input',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "g", "minimum_float": 0, "maximum_float": "Infinity"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T10 the leaf templates declare their inputs and outputs');
SELECT throws_ok($$UPDATE procedure_template_variables SET previous_of_variable_id = pg_temp.u('b1', 1)
    WHERE id = pg_temp.u('b1', 3); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23514', 'previous variable kind differs', 'T31 refuses a previous variable of another kind');
SELECT throws_ok($$UPDATE procedure_template_variables SET previous_of_variable_id = pg_temp.u('b1', 12)
    WHERE id = pg_temp.u('b1', 3); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "procedure_template_variables" violates foreign key constraint "procedure_template_variables_previous_of_variable_fkey"',
    'T32 T416 refuses a previous variable of another template');
SELECT throws_ok($$UPDATE procedure_template_variables SET direction_id = 'input' WHERE id = pg_temp.u('b1', 2); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23514', 'previous variable is an input or itself', 'T33 refuses following an input');
SELECT throws_ok($$UPDATE procedure_template_variables SET previous_of_variable_id = id
    WHERE id = pg_temp.u('b1', 3); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23514', 'previous variable is an input or itself', 'T33 refuses following itself');
SET CONSTRAINTS ALL DEFERRED;
SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', n)) FROM unnest(ARRAY[1, 2, 3, 20]) n; SET CONSTRAINTS ALL IMMEDIATE$$,
  'the leaf templates holding variables publish');
SET CONSTRAINTS ALL DEFERRED;

-- The protocol weighs each sample of a collection, by one of two alternatives, then dries each until dry.
SELECT pg_temp.new_template(pg_temp.u('cb', 10), 'protocol');
SELECT pg_temp.new_step(pg_temp.u('b3', 1), pg_temp.u('cb', 10), pg_temp.u('cb', 1), 'weigh each', 0);
SELECT pg_temp.new_alternative(pg_temp.u('b3', 1), pg_temp.u('cb', 2), 1);
SELECT pg_temp.new_step(pg_temp.u('b3', 2), pg_temp.u('cb', 10), pg_temp.u('cb', 3), 'dry until dry', 1);
SELECT pg_temp.new_step(pg_temp.u('b3', 3), pg_temp.u('cb', 10), pg_temp.u('cb', 2), 'store in freezer', 2);
SELECT pg_temp.new_step(pg_temp.u('b3', 4), pg_temp.u('cb', 10), pg_temp.u('cb', 2), 'take out of freezer', 3);
SELECT lives_ok($$SELECT pg_temp.new_edge(pg_temp.u('b3', 1), pg_temp.u('b3', 2)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T38 an edge follows the step order');
SET CONSTRAINTS ALL DEFERRED;
RESET ROLE;
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 32), pg_temp.u('cb', 10), 'rotor', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000002", "role_id": "instrument", "requires_asset": true}');
  SELECT pg_temp.variable(pg_temp.u('b1', 31), pg_temp.u('cb', 10), 'samples', 'input',
    '{"value_kind_id": "asset_collection", "storage_id": "asset_collection", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "minimum_count": 0, "maximum_count": 8,
      "shortfall_fails": true, "placed_into_declaration_namespace_id": "30000000-0000-7000-8000-000000000001",
      "placed_into_declaration_id": "b1000000-0000-7000-8000-000000000032"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T27 T29 T30 a collection holds zero through eight samples and names its model and role');
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 41), pg_temp.u('cb', 10), 'animal model', 'input',
    '{"value_kind_id": "asset_model", "storage_id": "asset_model", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001"}');
  SELECT pg_temp.variable(pg_temp.u('b1', 42), pg_temp.u('cb', 10), 'specimen', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "typing_declaration_namespace_id": "30000000-0000-7000-8000-000000000001",
      "typing_declaration_id": "b1000000-0000-7000-8000-000000000041", "role_id": "input", "requires_asset": false}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T24 T25 T26 T29 T34 an asset input is typed by a model variable of its template');
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 33), pg_temp.u('cb', 10), 'rotor volume', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0, "maximum_float": "Infinity"}');
  INSERT INTO procedure_template_property_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id,
      organization_id, value_kind_id, unit_text, asset_variable_kind_id,
      asset_variable_namespace_id, asset_variable_id, property_model_namespace_id, property_model_id, property_namespace_id, property_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 33), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10),
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'number', 'mL', 'asset',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 32), '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', 'a2000000-0000-7000-8000-000000000001');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a local reads a property declared on an ancestor of the model of an asset variable of its template, with its kind and unit');

SAVEPOINT property_rules;
SET CONSTRAINTS ALL DEFERRED;
-- Reads, or under `writing` writes, `property` through `asset_variable` in the protocol's `variable`.
CREATE FUNCTION pg_temp.property_variable(variable UUID, asset_variable UUID, property UUID, writing BOOLEAN) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_property_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id,
      organization_id, value_kind_id, unit_text, asset_variable_kind_id, asset_variable_namespace_id, asset_variable_id, property_model_namespace_id,
      property_model_id, property_namespace_id, property_id, writes)
    SELECT declared.namespace_id, declared.id, declared.owner_namespace_id, declared.owner_id, declared.organization_namespace_id, declared.organization_id,
      declared.value_kind_id, declared.unit_text, asset.value_kind_id, asset.namespace_id, asset.id, held.owner_namespace_id, held.owner_id,
      held.namespace_id, held.id, writing
    FROM public.value_declarations declared, public.value_declarations asset, public.value_declarations held
    WHERE declared.id = variable AND asset.id = asset_variable AND held.id = property;
$$;
SELECT pg_temp.property(pg_temp.u('e1', 511), 'a1000000-0000-7000-8000-000000000001', 'remaining volume',
  '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0, "maximum_float": "Infinity"}');
UPDATE model_property_declarations SET applies_to_assets = true WHERE id = pg_temp.u('e1', 511);
SELECT pg_temp.variable(pg_temp.u('b1', 500 + position::integer), pg_temp.u('cb', 10), 'read ' || position, direction, jsonb_build_object('value_kind_id', 'number',
    'storage_id', 'float', 'quantity_kind_id', quantity, 'unit', unit, 'minimum_float', 0, 'maximum_float', 'Infinity', 'nullable', true))
  FROM (VALUES (1, 'local', 'volume', 'mL'), (2, 'local', 'volume', 'uL'), (3, 'local', 'length', 'mm'), (4, 'input', 'volume', 'mL'),
    (5, 'output', 'volume', 'mL')) read_variable (position, direction, quantity, unit);
SELECT pg_temp.variable(pg_temp.u('b1', 506), pg_temp.u('cb', 10), 'read count', 'local',
  '{"value_kind_id": "integer", "storage_id": "integer", "minimum_integer": 0, "maximum_integer": 9}');
SELECT throws_ok(format('SELECT pg_temp.property_variable(%L, %L, %L, %L); SET CONSTRAINTS ALL IMMEDIATE', pg_temp.u('b1', variable), pg_temp.u('b1', asset), property, writing),
    code, message, description)
  FROM (VALUES
    (501, 33, 'a2000000-0000-7000-8000-000000000001', false, '23514',
      'new row for relation "procedure_template_property_variables" violates check constraint "procedure_template_property_variables_asset_variable_kind"',
      'T507 refuses a scalar as the asset variable'),
    (501, 1, 'a2000000-0000-7000-8000-000000000001', false, '23503',
      'insert or update on table "procedure_template_property_variables" violates foreign key constraint "procedure_template_property_variables_asset_variable_fkey"',
      'T507 refuses the asset variable of another template'),
    (503, 41, 'a2000000-0000-7000-8000-000000000015', false, '23514', 'property is not declared for the model of its variable',
      'T508 refuses a property of a model the declared model does not descend from'),
    (503, 42, 'a2000000-0000-7000-8000-000000000015', false, '23514', 'property is not declared for the model of its variable',
      'T508 refuses a property of a model the typing model does not descend from'),
    (502, 32, 'a2000000-0000-7000-8000-000000000001', false, '23503',
      'insert or update on table "procedure_template_property_variables" violates foreign key constraint "procedure_template_property_variables_property_fkey"',
      'T509 refuses another unit than that of the property'),
    (506, 32, 'a2000000-0000-7000-8000-000000000001', false, '23503',
      'insert or update on table "procedure_template_property_variables" violates foreign key constraint "procedure_template_property_variables_property_fkey"',
      'T509 refuses another kind than that of the property'),
    (504, 32, 'a2000000-0000-7000-8000-000000000001', false, '23514', 'property variable is no local', 'T510 refuses an input reading a property'),
    (505, 32, 'a2000000-0000-7000-8000-000000000001', false, '23514', 'property variable is no local', 'T510 refuses an output reading a property'),
    (505, 32, 'a2000000-0000-7000-8000-000000000001', true, '23514', 'property variable writes a property of the model',
      'T511 refuses writing a property of the model alone'),
    (505, 41, 'e1000000-0000-7000-8000-000000000511', true, '23514', 'property variable writes a property of the model',
      'T511 refuses writing through an asset model')) refused (variable, asset, property, writing, code, message, description);
SELECT lives_ok(format('SELECT pg_temp.property_variable(%L, %L, %L, false); SET CONSTRAINTS ALL IMMEDIATE', pg_temp.u('b1', variable), pg_temp.u('b1', asset), property), description)
  FROM (VALUES (501, 32, 'a2000000-0000-7000-8000-000000000001', 'T507 T509 T510 a local reads a property of the ancestor of the model of a rotor'),
    (503, 32, 'a2000000-0000-7000-8000-000000000015', 'T508 a local reads a property of the model of a rotor')) reading (variable, asset, property, description);
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.variable(pg_temp.u('b1', 507), pg_temp.u('cb', 10), 'typing model', 'input',
    '{"value_kind_id": "asset_model", "storage_id": "asset_model", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001"}'),
  pg_temp.variable(pg_temp.u('b1', 508), pg_temp.u('cb', 10), 'typed asset', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "typing_declaration_namespace_id": "30000000-0000-7000-8000-000000000001",
      "typing_declaration_id": "b1000000-0000-7000-8000-000000000507", "role_id": "input", "requires_asset": false}');
  SELECT pg_temp.property_variable(pg_temp.u('b1', 504), pg_temp.u('b1', 508), pg_temp.u('e1', 511), true);
  UPDATE procedure_template_variables SET direction_id = 'local' WHERE id = pg_temp.u('b1', 505);
  SELECT pg_temp.property_variable(pg_temp.u('b1', 505), pg_temp.u('b1', 507), 'a2000000-0000-7000-8000-000000000001', false);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T508 T511 a variable writes a property of assets through the model of its typing variable, and a local reads one of a model');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.variable(pg_temp.u('b1', 512), pg_temp.u('cb', 10), 'typing tall model', 'input',
    '{"value_kind_id": "asset_model", "storage_id": "asset_model", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000002"}'),
  pg_temp.variable(pg_temp.u('b1', 513), pg_temp.u('cb', 10), 'typed tall asset', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "typing_declaration_namespace_id": "30000000-0000-7000-8000-000000000001",
      "typing_declaration_id": "b1000000-0000-7000-8000-000000000512", "role_id": "input", "requires_asset": false}'),
  pg_temp.variable(pg_temp.u('b1', 514), pg_temp.u('cb', 10), 'tall volume', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0, "maximum_float": "Infinity"}');
  SELECT pg_temp.property_variable(pg_temp.u('b1', 514), pg_temp.u('b1', 513), 'a2000000-0000-7000-8000-000000000001', false);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T508 a local reads a property declared on an ancestor of the model of a typing variable');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$UPDATE procedure_template_variables SET direction_id = 'input' WHERE id = pg_temp.u('b1', 501); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'update or delete on table "procedure_template_variables" violates foreign key constraint "procedure_template_property_variables_reading_direction_fkey" on table "procedure_template_property_variables"',
  'T510 keeps a reading variable a local');
ROLLBACK TO property_rules;
SET CONSTRAINTS ALL IMMEDIATE;
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 34), pg_temp.u('cb', 10), 'mass', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "g", "minimum_float": 0, "maximum_float": "Infinity",
      "nullable": true}');
  SELECT pg_temp.variable(pg_temp.u('b1', 35), pg_temp.u('cb', 10), 'tissue_mass', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity",
      "nullable": true}');
  SELECT pg_temp.variable(pg_temp.u('b1', 36), pg_temp.u('cb', 10), 'buffer_mass', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity",
      "default_float": 0}');
  SELECT pg_temp.variable(pg_temp.u('b1', 40), pg_temp.u('cb', 10), 'moisture', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "ratio", "unit": "%", "minimum_float": 0, "maximum_float": 100,
      "nullable": true}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'the protocol declares its output and its locals');
SELECT lives_ok($$
  UPDATE procedure_template_steps SET for_each_variable_namespace_id = '30000000-0000-7000-8000-000000000001', for_each_variable_id = pg_temp.u('b1', 31)
    WHERE id IN (pg_temp.u('b3', 1), pg_temp.u('b3', 2), pg_temp.u('b3', 3), pg_temp.u('b3', 4));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T48 T421 a step names its samples by a collection variable of its template');
SELECT is((SELECT (for_each_variable_value_kind_id, for_each_variable_storage_id)::text FROM procedure_template_steps WHERE id = pg_temp.u('b3', 1)),
  '(asset_collection,asset_collection)', 'T48 a step iterating a variable keys it as a collection');
SELECT lives_ok($$
  SELECT pg_temp.call_binding(pg_temp.u('b4', 1), pg_temp.u('b3', 1), pg_temp.u('cb', 1), pg_temp.u('b1', 1), pg_temp.u('b1', 31));
  SELECT pg_temp.call_binding(pg_temp.u('b4', 3), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 21), pg_temp.u('b1', 31));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T40 T44 T47 the asset input of a callee binds to the collection its step iterates');
SELECT lives_ok($$
  SELECT pg_temp.call_binding(pg_temp.u('b4', 2), pg_temp.u('b3', 1), pg_temp.u('cb', 1), pg_temp.u('b1', 2), pg_temp.u('b1', 34));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T40 T41 T42 T43 T63 T424 an output of a callee in mg binds to one output of the caller in g');
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_direction_id = 'input' WHERE id = pg_temp.u('b4', 2); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23503', 'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_child_direction_fkey"',
  'a call binding holds the direction of its child variable');
SELECT lives_ok($$
  SELECT pg_temp.call_binding(pg_temp.u('b4', 11), pg_temp.u('b3', 1), pg_temp.u('cb', 2), pg_temp.u('b1', 11), pg_temp.u('b1', 31));
  SELECT pg_temp.call_binding(pg_temp.u('b4', 12), pg_temp.u('b3', 1), pg_temp.u('cb', 2), pg_temp.u('b1', 12), pg_temp.u('b1', 34));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T45 the second alternative binds the same parent variables as the first');
SELECT lives_ok($$
  SELECT pg_temp.call_binding(pg_temp.u('b4', 4), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('b1', 40));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'an output of a callee binds to a local the rules of the caller read');
SELECT lives_ok($$
  SELECT pg_temp.rule(pg_temp.u('b2', 1), pg_temp.u('cb', 10), 'tissue_mass < buffer_mass', ARRAY['tissue_mass', 'buffer_mass']);
  INSERT INTO procedure_template_rule_number_pairs (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id,
      left_name, right_name)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b5', 1), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('b2', 1), 'buffer_mass', 'tissue_mass');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T54 T425 T426 a rule reads each local once by name and lists the pair of numbers it compares');
SELECT lives_ok($$
  SELECT pg_temp.rule(pg_temp.u('b2', 2), pg_temp.u('cb', 10), 'iteration > 3', ARRAY['iteration']);
  SELECT pg_temp.rule(pg_temp.u('b2', 3), pg_temp.u('cb', 10), 'moisture > 10', ARRAY['moisture']);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T61 a rule reads the built-in iteration, and another a local a callee writes');
SELECT lives_ok($$
  UPDATE procedure_template_step_alternatives SET rule_namespace_id = '30000000-0000-7000-8000-000000000001', rule_id = pg_temp.u('b2', 1)
    WHERE step_id = pg_temp.u('b3', 1) AND position = 0;
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T49 T53 the first alternative carries a rule of its template and the last none');
SELECT lives_ok($$
  UPDATE procedure_template_steps SET failure_rule_namespace_id = '30000000-0000-7000-8000-000000000001', failure_rule_id = pg_temp.u('b2', 2)
    WHERE id = pg_temp.u('b3', 1);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T52 a step over a collection carries a failure rule');
SELECT lives_ok($$
  UPDATE procedure_template_steps SET repeated = TRUE, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001',
      decision_rule_id = pg_temp.u('b2', 3)
    WHERE id = pg_temp.u('b3', 2);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T51 T53 a repeated step carries its decision rule');
SELECT is((SELECT rule_id FROM procedure_template_step_alternatives WHERE step_id = pg_temp.u('b3', 3)), NULL,
  'T50 a plain call has one alternative and no rule');

-- What the protocol does for the samples that fail a step.
CREATE FUNCTION pg_temp.statement(statement UUID, covered_step UUID, step_case TEXT, action TEXT, instruction_text TEXT, statement_step UUID)
RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_statements (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, step_namespace_id, step_id, case_id, action_id, instruction, statement_step_namespace_id, statement_step_id)
    VALUES ('30000000-0000-7000-8000-000000000001', statement, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), CASE WHEN covered_step IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END,
      covered_step, step_case, action, instruction_text, CASE WHEN statement_step IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END,
      statement_step);
$$;
SELECT lives_ok($$
  SELECT pg_temp.statement(pg_temp.u('b6', 2), NULL, 'failure', 'instruction', 'Discard the sample.', NULL);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T64 T66 the template states its failure case with an instruction');
SELECT lives_ok($$
  SELECT pg_temp.statement(pg_temp.u('b6', 4), pg_temp.u('b3', 1), 'failure', 'step', NULL, pg_temp.u('b3', 3));
  SELECT pg_temp.statement(pg_temp.u('b6', 1), pg_temp.u('b3', 2), 'failure', 'nothing', NULL, NULL);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T64 T67 T68 T70 T71 T73 a step overrides the failure of its template with a step outside its coverage over its collection, another with no action');
SELECT is((SELECT count(*) FROM procedure_template_step_edges WHERE successor_step_id IN (pg_temp.u('b3', 3), pg_temp.u('b3', 4))
    OR predecessor_step_id IN (pg_temp.u('b3', 3), pg_temp.u('b3', 4))), 0::BIGINT, 'T72 the statement steps have no edge');

-- A derived variable instructing an input, and a constraint over a variable and a fixed value.
SELECT pg_temp.declare(jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', 'a4000000-0000-7000-8000-000000000005',
    'owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'owner_id', 'a4f00000-0000-7000-8000-000000000002', 'table_name_id', 'catalog_function_parameters',
    'value_kind_id', 'number', 'storage_id', 'float', 'minimum_float', '-Infinity', 'maximum_float', 'Infinity'));
INSERT INTO catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position, name, label, description, value_kind_id, unit_rule_id, ratio_scale)
  VALUES ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000002', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000005', 'example_derived', 1,
    'value', 'Value', 'The value taken.', 'number', 'any', false);
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 37), pg_temp.u('cb', 10), 'amount', 'input',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity"}');
  SELECT pg_temp.variable(pg_temp.u('b1', 38), pg_temp.u('cb', 10), 'recipe_amount', 'local',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity",
      "nullable": true}');
  INSERT INTO procedure_template_derived_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id,
      organization_id, catalog_function_id, result_kind_id, instructs_variable_namespace_id, instructs_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 38), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10),
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      'example_derived', 'number', '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 37));
  INSERT INTO procedure_template_derived_arguments (namespace_id, id, derived_variable_namespace_id, derived_variable_id, catalog_function_id, position, resource_namespace_id,
      resource_id, organization_namespace_id, organization_id, argument_variable_namespace_id, argument_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 38), 'example_derived', 1, '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10),
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 35));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T617 a nullable derived variable over a nullable argument instructs an input of its template of the kind of its result');
SELECT throws_ok(format('UPDATE procedure_template_derived_variables SET %s WHERE variable_id = pg_temp.u(''b1'', 38); SET CONSTRAINTS ALL IMMEDIATE', change), '23503',
    'insert or update on table "procedure_template_derived_variables" violates foreign key constraint "procedure_template_derived_variables_' || constraint_name || '"',
    'T617 refuses ' || description)
  FROM (VALUES ('instructs_variable_id = pg_temp.u(''b1'', 34)', 'instructs_variable_fkey', 'instructing an output'),
    ('instructs_variable_id = pg_temp.u(''b1'', 62)', 'instructs_variable_fkey', 'instructing a variable of another template'),
    ('instructs_variable_id = pg_temp.u(''b1'', 32)', 'instructs_kind_fkey', 'instructing a variable of another kind'),
    ('result_kind_id = ''asset''', 'result_kind_fkey', 'a kind the function does not compute')) refused (change, constraint_name, description);
SELECT throws_ok($$INSERT INTO procedure_template_derived_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id,
      organization_id, catalog_function_id, result_kind_id, instructs_variable_namespace_id, instructs_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 36), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10),
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      'example_derived', 'number', '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 37))$$, '23505',
  'duplicate key value violates unique constraint "procedure_template_derived_variables_instructs_variable_key"',
  'T617 refuses a second derived variable instructing one input');
SELECT lives_ok($$
  INSERT INTO procedure_template_constraints (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, catalog_function_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), 'at_least');
  INSERT INTO procedure_template_constraint_arguments (namespace_id, id, constraint_namespace_id, constraint_id, position, organization_namespace_id,
      organization_id, procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id, fixed) VALUES
    ('30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 1), 1, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('b1', 35), false),
    ('30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 1), 2, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), NULL, NULL, true);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T610 a constraint takes a variable of its template at one position and a fixed value at the other');
SAVEPOINT constraint_sources;
SELECT throws_ok($$UPDATE procedure_template_constraint_arguments SET fixed = true WHERE constraint_id = pg_temp.u('b9', 1) AND position = 1$$, '23514',
  'new row for relation "procedure_template_constraint_arguments" violates check constraint "procedure_template_constraint_arguments_one_source"',
  'T610 refuses a constraint argument naming a variable and holding a fixed value');
ROLLBACK TO constraint_sources;
SELECT throws_ok($$UPDATE procedure_template_constraint_arguments SET fixed = false WHERE constraint_id = pg_temp.u('b9', 1) AND position = 2$$, '23514',
  'new row for relation "procedure_template_constraint_arguments" violates check constraint "procedure_template_constraint_arguments_one_source"',
  'T610 refuses a constraint argument naming no variable and holding no fixed value');
ROLLBACK TO constraint_sources;
SELECT throws_ok($$SELECT pg_temp.fixed_value(pg_temp.u('e9', 610), pg_temp.u('cb', 10), 'procedure_template_constraint_argument_values',
    'constraint', pg_temp.u('b9', 1), 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_constraint_argument_values" violates foreign key constraint "procedure_template_constraint_argument_values_argument_fkey"',
  'T610 refuses a fixed value for an argument naming a variable');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO constraint_sources;
SELECT lives_ok($$SELECT pg_temp.fixed_value(pg_temp.u('e9', 611), pg_temp.u('cb', 10), 'procedure_template_constraint_argument_values',
    'constraint', pg_temp.u('b9', 1), 2); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T610 a fixed constraint argument holds its value');
SET CONSTRAINTS ALL DEFERRED;

-- Origin requirements of measuring on allocating: a recent weight, no history of treatment, and a hidden group.
SELECT lives_ok($$
  SELECT pg_temp.requirement(pg_temp.u('b7', 1), pg_temp.u('cb', 21), pg_temp.u('b1', 62), pg_temp.u('cb', 20), pg_temp.u('b1', 52), 'required',
    '{"maximum_age": 86400, "range_enforcement_id": "guideline"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T90 T336 T337 T338 T340 T343 an input requires an output of its kind of another template, at most a day old');
SELECT lives_ok($$
  SELECT pg_temp.requirement(pg_temp.u('b7', 2), pg_temp.u('cb', 21), pg_temp.u('b1', 61), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'forbidden',
    '{"through_sources": true}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T336 T341 T342 an asset input forbids a history through its sources');
SELECT lives_ok($$
  SELECT pg_temp.requirement(pg_temp.u('b7', 3), pg_temp.u('cb', 21), pg_temp.u('b1', 61), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'hidden',
    '{"through_sources": true, "hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}');
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T342 T496 T497 T498 a hidden requirement names the group of the allocating run as the value to hide, with no age');
SELECT lives_ok($$
  INSERT INTO procedure_template_origin_conditions (namespace_id, id, organization_namespace_id, organization_id, requirement_namespace_id,
      requirement_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, catalog_function_id)
    SELECT '30000000-0000-7000-8000-000000000001', condition_id, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('b7', 1), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 21),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 20), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'at_least'
    FROM unnest(ARRAY[pg_temp.u('b8', 1), pg_temp.u('b8', 2)]) condition_id;
  INSERT INTO procedure_template_origin_condition_arguments (namespace_id, id, condition_namespace_id, condition_id, position, organization_namespace_id,
      organization_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, origin_variable_namespace_id, origin_variable_id, requiring_variable_namespace_id, requiring_variable_id, fixed)
    SELECT '30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', condition_id, argument_position, '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 21), '30000000-0000-7000-8000-000000000001',
      pg_temp.u('cb', 20), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', CASE WHEN origin_variable IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, origin_variable,
      CASE WHEN requiring_variable IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, requiring_variable,
      origin_variable IS NULL AND requiring_variable IS NULL
    FROM (VALUES (pg_temp.u('b8', 1), 1, pg_temp.u('b1', 52), NULL::uuid), (pg_temp.u('b8', 1), 2, NULL, pg_temp.u('b1', 62)),
      (pg_temp.u('b8', 2), 1, pg_temp.u('b1', 52), NULL), (pg_temp.u('b8', 2), 2, NULL, NULL)) argument (condition_id, argument_position,
      origin_variable, requiring_variable);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T344 T345 a requirement narrows its origin by constraints whose arguments each name an origin variable, a requiring variable or a fixed value');
SAVEPOINT origin_rules;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.variable(pg_temp.u('b1', number), pg_temp.u('cb', 21), variable_name, direction,
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "g", "minimum_float": 0, "maximum_float": "Infinity", "nullable": true}')
  FROM (VALUES (63, 'corrected weight', 'local'), (64, 'final weight', 'output')) variable (number, variable_name, direction);
SELECT pg_temp.variable(pg_temp.u('b1', 65), pg_temp.u('cb', 21), 'animals', 'input',
    '{"value_kind_id": "asset_collection", "storage_id": "asset_collection", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "minimum_count": 1, "maximum_count": 8, "shortfall_fails": true}');
SELECT throws_ok(format('SELECT pg_temp.requirement(%L, %L, %L, %L, %L, %L, %L); SET CONSTRAINTS ALL IMMEDIATE', pg_temp.u('b7', 9), pg_temp.u('cb', 21),
      pg_temp.u('b1', input), pg_temp.u('cb', template), pg_temp.u('b1', required), presence, details), '23514',
    CASE WHEN refusal LIKE 'origin %' THEN refusal ELSE 'new row for relation "procedure_template_origin_requirements" violates check constraint "procedure_template_origin_requirements_'
      || refusal || '"' END, description)
  FROM (VALUES
    (63, 20, 52, 'required', '{}', 'origin requirement names a variable that is no input', 'T336 refuses a requirement on a local'),
    (64, 20, 52, 'required', '{}', 'origin requirement names a variable that is no input', 'T336 refuses a requirement on an output'),
    (62, 20, 51, 'required', '{}', 'origin requirement kinds differ', 'T337 refuses a required variable of another kind'),
    (62, 1, 3, 'required', '{}', 'origin requirement on a value names a variable that is no output', 'T338 refuses a value requirement on a local'),
    (61, 20, 52, 'required', '{}', 'origin requirement on an asset names a variable that is no asset', 'T339 refuses an asset requirement on a number'),
    (62, 21, 64, 'required', '{}', 'origin requirement names a variable of its own template', 'T340 refuses a variable of the requiring template'),
    (62, 20, 52, 'forbidden', '{}', 'asset_only', 'T341 refuses forbidding the history of a scalar'),
    (62, 20, 52, 'required', '{"through_sources": true}', 'asset_only', 'T342 refuses the sources of a scalar'),
    (62, 20, 52, 'required', '{"maximum_age": 0}', 'maximum_age', 'T343 refuses a maximum age of zero'),
    (62, 20, 52, 'required', '{"maximum_age": -1}', 'maximum_age', 'T343 refuses a negative maximum age'),
    (61, 20, 53, 'forbidden', '{"maximum_age": 60}', 'maximum_age', 'T343 refuses a maximum age under forbidden'),
    (61, 20, 53, 'hidden', '{"maximum_age": 60, "hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}', 'maximum_age', 'T498 refuses a maximum age under hidden'),
    (61, 20, 53, 'required', '{"hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}', 'hidden_variable', 'T496 refuses a hidden variable under required'),
    (61, 20, 53, 'forbidden', '{"hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}', 'hidden_variable', 'T496 refuses a hidden variable under forbidden'),
    (61, 20, 53, 'hidden', '{}', 'hidden_variable', 'T496 refuses hidden without the variable to hide'),
    (65, 20, 53, 'required', '{}', 'no_collection', 'refuses a requirement on a collection')
  ) refused (input, template, required, presence, details, refusal, description);
SELECT throws_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 9), pg_temp.u('cb', 21), pg_temp.u('b1', 61), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'hidden',
    '{"hidden_variable_id": "b1000000-0000-7000-8000-000000000002"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_origin_requirements" violates foreign key constraint "procedure_template_origin_requirements_hidden_variable_fkey"',
  'T497 refuses hiding a variable of another template');
SELECT throws_ok($$UPDATE procedure_template_variables SET direction_id = 'local' WHERE id = pg_temp.u('b1', 62); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'update or delete on table "procedure_template_variables" violates foreign key constraint "procedure_template_origin_requirements_input_direction_fkey" on table "procedure_template_origin_requirements"',
  'T336 keeps the variable of a requirement an input');
SELECT throws_ok($$INSERT INTO procedure_template_origin_conditions (namespace_id, id, organization_namespace_id, organization_id, requirement_namespace_id,
      requirement_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, catalog_function_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b8', 9), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('b7', 1), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 21),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 20), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'example_derived')$$, '23514',
  'function has incompatible result or use', 'T344 refuses a derived function as a condition');
-- Adds to the condition of the weight an argument at `argument_position` naming one of the two variables.
CREATE FUNCTION pg_temp.condition_argument(argument_position INTEGER, origin UUID, requiring UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_origin_condition_arguments (namespace_id, id, condition_namespace_id, condition_id, position, organization_namespace_id,
      organization_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, origin_variable_namespace_id, origin_variable_id, requiring_variable_namespace_id, requiring_variable_id, fixed)
    VALUES ('30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('b8', 1), argument_position,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 21),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 20), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', CASE WHEN origin IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, origin,
      CASE WHEN requiring IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, requiring, false);
$$;
DELETE FROM procedure_template_origin_condition_arguments WHERE condition_id = pg_temp.u('b8', 1);
SELECT throws_ok(format('SELECT pg_temp.condition_argument(%L, %L, %L)', argument_position, pg_temp.u('b1', origin), pg_temp.u('b1', requiring)), '23514', refusal, description)
  FROM (VALUES (1, 2, NULL::integer, 'origin condition argument is outside the template of the required variable', 'T346 refuses an origin variable of a third template'),
    (2, NULL, 52, 'origin condition argument is outside the requiring template', 'T347 refuses a requiring variable of the origin template'),
    (1, 51, NULL, 'function argument is incompatible', 'T348 refuses an origin variable of another kind than its parameter'),
    (2, NULL, 61, 'function argument is incompatible', 'T348 refuses a requiring variable of another kind than its parameter'),
    (3, 52, NULL, 'function argument is incompatible', 'T348 refuses an argument at a position without a parameter')
  ) refused (argument_position, origin, requiring, refusal, description);
SELECT lives_ok($$SELECT pg_temp.condition_argument(1, pg_temp.u('b1', 52), NULL), pg_temp.condition_argument(2, NULL, pg_temp.u('b1', 62));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T345 T346 T347 T348 a condition compares the origin weight with the weight of the requiring run');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.fixed_value(pg_temp.u('e9', 649), pg_temp.u('cb', 21), 'procedure_template_origin_condition_values',
    'condition', pg_temp.u('b8', 2), 2); UPDATE public.values SET float_value = 'NaN' WHERE id = pg_temp.u('e9', 649)$$, '23514',
  'new row for relation "values" violates check constraint "values_float_finite"', 'T349 refuses a fixed origin argument that is no finite number');
SELECT lives_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 10 + position), pg_temp.u('cb', 21), pg_temp.u('b1', 62), pg_temp.u('cb', position), required, 'required', '{}')
    FROM (VALUES (1, pg_temp.u('b1', 2)), (2, pg_temp.u('b1', 12))) producer (position, required);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T375 two producers of one input are two requirements');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 13), pg_temp.u('cb', 21), pg_temp.u('b1', 61), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'required',
    '{"maximum_age": 60}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'T343 a required asset has a maximum age');
SET CONSTRAINTS ALL DEFERRED;
DELETE FROM procedure_template_origin_condition_arguments WHERE condition_id = pg_temp.u('b8', 1);
GRANT EXECUTE ON FUNCTION pg_temp.requirement(UUID, UUID, UUID, UUID, UUID, TEXT, JSONB), pg_temp.condition_argument(INTEGER, UUID, UUID) TO authenticated;
SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 20), pg_temp.u('cb', 21), pg_temp.u('b1', 62), pg_temp.u('cb', 20), pg_temp.u('b1', 52), 'required', '{}');
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T480 T663 an author reading the required template writes the requirement');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 22), pg_temp.u('cb', 21), pg_temp.u('b1', 61), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'hidden',
    '{"hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T663 an author reading the required template names one of its variables as the hidden one');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.condition_argument(1, pg_temp.u('b1', 2), NULL)$$, '42501',
  'new row violates row-level security policy for table "procedure_template_origin_condition_arguments"',
  'T346 refuses a client naming an origin variable of a third template');
SELECT lives_ok($$SELECT pg_temp.condition_argument(1, pg_temp.u('b1', 52), NULL); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T346 a client names an origin variable of the required template');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.requirement(pg_temp.u('b7', 21), pg_temp.u('cb', 21), pg_temp.u('b1', 62), pg_temp.u('cb', 99), pg_temp.u('b1', 99), 'required', '{}')$$,
  '42501', 'new row violates row-level security policy for table "procedure_template_origin_requirements"',
  'T480 T663 refuses a variable of a template its author cannot read');
RESET ROLE;
ROLLBACK TO origin_rules;
SET CONSTRAINTS ALL IMMEDIATE;
SAVEPOINT condition_sources;
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 21))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000021 has a fixed origin condition argument without a value',
  'T345 refuses a fixed origin condition argument holding no value');
ROLLBACK TO condition_sources;
SELECT throws_ok($$UPDATE procedure_template_origin_condition_arguments SET fixed = true WHERE condition_id = pg_temp.u('b8', 1) AND position = 1$$, '23514',
  'new row for relation "procedure_template_origin_condition_arguments" violates check constraint "procedure_template_origin_condition_arguments_one_source"',
  'T345 refuses an origin condition argument naming a variable and holding a fixed value');
ROLLBACK TO condition_sources;
SELECT throws_ok($$UPDATE procedure_template_origin_condition_arguments SET fixed = false WHERE condition_id = pg_temp.u('b8', 2) AND position = 2$$, '23514',
  'new row for relation "procedure_template_origin_condition_arguments" violates check constraint "procedure_template_origin_condition_arguments_one_source"',
  'T345 refuses an origin condition argument naming no variable and holding no fixed value');
ROLLBACK TO condition_sources;
SELECT throws_ok($$UPDATE procedure_template_origin_condition_arguments SET requiring_variable_namespace_id = '30000000-0000-7000-8000-000000000001',
    requiring_variable_id = pg_temp.u('b1', 62) WHERE condition_id = pg_temp.u('b8', 1) AND position = 1$$, '23514',
  'new row for relation "procedure_template_origin_condition_arguments" violates check constraint "procedure_template_origin_condition_arguments_one_source"',
  'T345 refuses an origin condition argument naming an origin and a requiring variable');
ROLLBACK TO condition_sources;
SELECT throws_ok($$SELECT pg_temp.fixed_value(pg_temp.u('e9', 660), pg_temp.u('cb', 21), 'procedure_template_origin_condition_values',
    'condition', pg_temp.u('b8', 1), 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_origin_condition_values" violates foreign key constraint "procedure_template_origin_condition_values_argument_fkey"',
  'T345 refuses a fixed value for an origin condition argument naming a variable');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO condition_sources;
SELECT lives_ok($$SELECT pg_temp.fixed_value(pg_temp.u('e9', 661), pg_temp.u('cb', 21), 'procedure_template_origin_condition_values',
    'condition', pg_temp.u('b8', 2), 2); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T345 T349 a fixed origin condition argument holds its value');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 21)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'the measuring template publishes with its origin requirements');
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.call_binding(pg_temp.u('b4', 31), pg_temp.u('b3', 3), pg_temp.u('cb', 2), pg_temp.u('b1', 11), pg_temp.u('b1', 31));
SELECT pg_temp.call_binding(pg_temp.u('b4', 32), pg_temp.u('b3', 4), pg_temp.u('cb', 2), pg_temp.u('b1', 11), pg_temp.u('b1', 31));
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T150 T151 T152 each alternative binds one compatible input to its collection');
SAVEPOINT load_publication;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET batch_asset_model_id = NULL WHERE id = pg_temp.u('b4', 1)$$, '23514',
  'new row for relation "procedure_template_call_bindings" violates check constraint "procedure_template_call_bindings_batch_presence"',
  'T151 an element binding cannot omit its batch model');
ROLLBACK TO load_publication;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET batch_asset_model_id = 'a1000000-0000-7000-8000-000000000002'
    WHERE id = pg_temp.u('b4', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_batch_model_fkey"',
  'T151 a binding cannot copy another batch model');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO load_publication;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET parent_value_kind_id = 'asset',
    batch_asset_model_namespace_id = NULL, batch_asset_model_id = NULL,
    batch_asset_model_organization_namespace_id = NULL, batch_asset_model_organization_id = NULL
    WHERE id = pg_temp.u('b4', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_parent_kind_fkey"',
  'T151 a binding cannot disguise a collection as an asset');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO load_publication;
DELETE FROM procedure_template_call_bindings WHERE id = pg_temp.u('b4', 1);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has a callee of step b3000000-0000-7000-8000-000000000001 that does not bind exactly one input to its collection',
  'T150 refuses zero flow inputs');
ROLLBACK TO load_publication;
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 150), 'weigh two samples');
RESET ROLE;
SELECT pg_temp.parameter(pg_temp.u('7b', 150), pg_temp.u('cb', 150));
SELECT pg_temp.variable(pg_temp.u('e1', n), pg_temp.u('cb', 150), 'sample ' || n, 'input',
  '{"value_kind_id":"asset","storage_id":"asset","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","requires_asset":false}')
  FROM unnest(ARRAY[150, 151]) n;
SELECT pg_temp.publish(pg_temp.u('cb', 150));
SELECT pg_temp.new_alternative(pg_temp.u('b3', 1), pg_temp.u('cb', 150), 2);
SELECT pg_temp.call_binding(pg_temp.u('e4', n), pg_temp.u('b3', 1), pg_temp.u('cb', 150), pg_temp.u('e1', n), pg_temp.u('b1', 31))
  FROM unnest(ARRAY[150, 151]) n;
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has a callee of step b3000000-0000-7000-8000-000000000001 that does not bind exactly one input to its collection',
  'T150 refuses two flow inputs');
ROLLBACK TO load_publication;
UPDATE value_declarations SET asset_model_id = 'a1000000-0000-7000-8000-000000000002' WHERE id = pg_temp.u('b1', 31);
SELECT lives_ok($$UPDATE procedure_template_call_bindings SET batch_asset_model_id = 'a1000000-0000-7000-8000-000000000002'
    WHERE parent_variable_id = pg_temp.u('b1', 31) AND binds_element;
  SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T151 accepts an ancestor model for the load input');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO load_publication;
DELETE FROM procedure_template_call_bindings WHERE child_variable_id = pg_temp.u('b1', 1);
UPDATE value_declarations SET asset_model_id = 'a1000000-0000-7000-8000-000000000002' WHERE id = pg_temp.u('b1', 1);
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('b4', 1), pg_temp.u('b3', 1), pg_temp.u('cb', 1), pg_temp.u('b1', 1), pg_temp.u('b1', 31))$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_batch_ancestor_fkey"',
  'T151 refuses a narrower load input model when binding');
ROLLBACK TO load_publication;
SET ROLE authenticated;
SELECT pg_temp.new_model(pg_temp.u('e9', 151), 'unrelated model', NULL);
RESET ROLE;
DELETE FROM procedure_template_call_bindings WHERE child_variable_id = pg_temp.u('b1', 1);
UPDATE value_declarations SET asset_model_id = pg_temp.u('e9', 151) WHERE id = pg_temp.u('b1', 1);
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('b4', 1), pg_temp.u('b3', 1), pg_temp.u('cb', 1), pg_temp.u('b1', 1), pg_temp.u('b1', 31))$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_batch_ancestor_fkey"',
  'T151 refuses an unrelated load input model when binding');
ROLLBACK TO load_publication;
UPDATE procedure_template_call_bindings SET child_role_id = 'instrument' WHERE child_variable_id = pg_temp.u('b1', 1);
UPDATE value_declarations SET role_id = 'instrument' WHERE id = pg_temp.u('b1', 1);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'binding roles are incompatible', 'T152 refuses an incompatible load input role');
ROLLBACK TO load_publication;

SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T386 a holder chain terminates');
SAVEPOINT holder_publication;
SELECT throws_ok($$UPDATE value_declarations SET placed_into_declaration_namespace_id = '30000000-0000-7000-8000-000000000001',
    placed_into_declaration_id = pg_temp.u('b1', 32) WHERE id = 'a4000000-0000-7000-8000-000000000001';
    SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'new row for relation "value_declarations" violates check constraint "value_declarations_placed_into_owner"',
  'T385 refuses an ownerless catalog parameter naming a placed-into holder');
ROLLBACK TO holder_publication;
SELECT throws_ok($$UPDATE value_declarations SET retrieved_from_declaration_namespace_id = '30000000-0000-7000-8000-000000000001',
    retrieved_from_declaration_id = pg_temp.u('b1', 32) WHERE id = 'a4000000-0000-7000-8000-000000000001';
    SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'new row for relation "value_declarations" violates check constraint "value_declarations_retrieved_from_owner"',
  'T385 refuses an ownerless catalog parameter naming a retrieved-from holder');
ROLLBACK TO holder_publication;
UPDATE value_declarations SET placed_into_declaration_namespace_id = namespace_id, placed_into_declaration_id = id
  WHERE id = pg_temp.u('b1', 32);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'holder variable contains itself', 'T386 refuses a direct holder cycle');
ROLLBACK TO holder_publication;
UPDATE value_declarations SET placed_into_declaration_namespace_id = namespace_id, placed_into_declaration_id = pg_temp.u('b1', 42)
  WHERE id = pg_temp.u('b1', 32);
UPDATE value_declarations SET retrieved_from_declaration_namespace_id = namespace_id, retrieved_from_declaration_id = pg_temp.u('b1', 32)
  WHERE id = pg_temp.u('b1', 42);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'holder variable contains itself', 'T386 refuses an indirect holder cycle');
ROLLBACK TO holder_publication;
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T385 a collection input names the rotor variable of its template');
SELECT lives_ok($$UPDATE value_declarations SET retrieved_from_declaration_namespace_id = namespace_id,
    retrieved_from_declaration_id = pg_temp.u('b1', 32) WHERE id = pg_temp.u('b1', 31);
    SET CONSTRAINTS ALL IMMEDIATE$$,
  'T385 a collection input names the rotor variable of its template as what its samples are retrieved from');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO holder_publication;
SELECT throws_ok($$UPDATE value_declarations SET placed_into_declaration_id = pg_temp.u('b1', 33) WHERE id = pg_temp.u('b1', 31);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_placed_into_declaration_fkey"',
  'T385 refuses a scalar holder');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO holder_publication;
SELECT throws_ok($$UPDATE value_declarations SET placed_into_declaration_id = pg_temp.u('b1', 53) WHERE id = pg_temp.u('b1', 31);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_placed_into_declaration_fkey"',
  'T385 refuses a placed-into holder from another template at write time');
ROLLBACK TO holder_publication;
SELECT throws_ok($$UPDATE value_declarations SET retrieved_from_declaration_namespace_id = namespace_id,
    retrieved_from_declaration_id = pg_temp.u('b1', 53) WHERE id = pg_temp.u('b1', 31);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_retrieved_from_declaration_fkey"',
  'T385 refuses a retrieved-from holder from another template at write time');
ROLLBACK TO holder_publication;

SAVEPOINT statement_checks;
SELECT throws_ok($$UPDATE procedure_template_statements SET instruction = NULL WHERE id = pg_temp.u('b6', 2)$$, '23514',
  'new row for relation "procedure_template_statements" violates check constraint "procedure_template_statements_action_payload"',
  'T64 refuses an instruction without text');
SELECT throws_ok($$UPDATE procedure_template_statements SET statement_step_namespace_id = NULL, statement_step_id = NULL
    WHERE id = pg_temp.u('b6', 4)$$, '23514',
  'new row for relation "procedure_template_statements" violates check constraint "procedure_template_statements_action_payload"',
  'T64 refuses a step action without its step');
SELECT throws_ok($$UPDATE procedure_template_statements SET instruction = 'Unexpected text' WHERE id = pg_temp.u('b6', 1)$$, '23514',
  'new row for relation "procedure_template_statements" violates check constraint "procedure_template_statements_action_payload"',
  'T64 refuses text on another action');
SELECT throws_ok($$UPDATE procedure_template_statements SET action_id = 'nothing' WHERE id = pg_temp.u('b6', 4)$$, '23514',
  'new row for relation "procedure_template_statements" violates check constraint "procedure_template_statements_action_payload"',
  'T64 refuses a step on another action');
ROLLBACK TO statement_checks;
SELECT throws_ok($$SELECT pg_temp.statement(pg_temp.u('e6', 66), NULL, 'failure', 'nothing', NULL, NULL)$$, '23505',
  'duplicate key value violates unique constraint "procedure_template_statements_template_case_key"',
  'T66 refuses two template statements for one case');
SELECT throws_ok($$SELECT pg_temp.statement(pg_temp.u('e6', 67), pg_temp.u('b3', 1), 'failure', 'nothing', NULL, NULL)$$, '23505',
  'duplicate key value violates unique constraint "procedure_template_statements_step_case_key"',
  'T67 refuses two step statements for one case');
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 64), 'foreign statement steps');
SELECT pg_temp.new_step(pg_temp.u('b3', 64), pg_temp.u('cb', 64), pg_temp.u('cb', 1), 'foreign step', 0);
RESET ROLE;
SELECT throws_ok($$UPDATE procedure_template_statements SET step_id = pg_temp.u('b3', 64) WHERE id = pg_temp.u('b6', 4);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_statements" violates foreign key constraint "procedure_template_statements_step_fkey"',
  'T68 refuses a covered step of another template');
SELECT throws_ok($$UPDATE procedure_template_statements SET statement_step_id = pg_temp.u('b3', 64) WHERE id = pg_temp.u('b6', 4);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_statements" violates foreign key constraint "procedure_template_statements_statement_step_fkey"',
  'T68 refuses an action step of another template');
ROLLBACK TO statement_checks;
SELECT pg_temp.variable(pg_temp.u('e1', 71), pg_temp.u('cb', 10), 'other samples', 'input',
  '{"value_kind_id":"asset_collection","storage_id":"asset_collection","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","minimum_count":0,"maximum_count":8,"shortfall_fails":false}');
UPDATE procedure_template_steps SET for_each_variable_id = pg_temp.u('e1', 71) WHERE id = pg_temp.u('b3', 3);
UPDATE procedure_template_call_bindings SET parent_variable_id = pg_temp.u('e1', 71) WHERE id = pg_temp.u('b4', 31);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has statement step b3000000-0000-7000-8000-000000000003 iterating another collection than step b3000000-0000-7000-8000-000000000001',
  'T71 refuses a statement step iterating another collection');
ROLLBACK TO statement_checks;
SET ROLE authenticated;
SELECT pg_temp.new_edge(pg_temp.u('b3', 2), pg_temp.u('b3', 3));
RESET ROLE;
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has statement step b3000000-0000-7000-8000-000000000003 with an edge',
  'T72 refuses an edge on a statement step');
ROLLBACK TO statement_checks;
UPDATE procedure_template_statements SET step_id = pg_temp.u('b3', 3) WHERE id = pg_temp.u('b6', 4);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has statement step b3000000-0000-7000-8000-000000000003 covered by its own statement',
  'T73 refuses a statement covering its action step');
ROLLBACK TO statement_checks;

-- The template body of the protocol, each refused case rolled back.
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T35 T37 T40 T41 T42 T43 T44 T62 T71 T73 T372 rules read bound outputs, locals and nullable previous values of published callees');
SAVEPOINT body_checks;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_has_asset_model = false, child_has_role = false,
    child_asset_model_namespace_id = NULL, child_asset_model_id = NULL, child_role_id = NULL WHERE id = pg_temp.u('b4', 1);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'new row for relation "procedure_template_call_bindings" violates check constraint "procedure_template_call_bindings_batch_presence"',
  'T44 refuses absent copies of a callee model and role');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_asset_model_id = 'a1000000-0000-7000-8000-000000000002'
    WHERE id = pg_temp.u('b4', 1); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_batch_ancestor_fkey"',
  'T44 refuses an incorrect callee model copy');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_role_id = 'instrument' WHERE id = pg_temp.u('b4', 1);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_call_bindings" violates foreign key constraint "procedure_template_call_bindings_child_role_fkey"',
  'T44 refuses an incorrect callee role copy');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_asset_model_namespace_id = NULL, child_asset_model_id = NULL
    WHERE id = pg_temp.u('b4', 1)$$, '23514',
  'new row for relation "procedure_template_call_bindings" violates check constraint "procedure_template_call_bindings_child_model_presence"',
  'T44 requires a model copy when its presence flag is true');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_call_bindings SET child_role_id = NULL WHERE id = pg_temp.u('b4', 1)$$, '23514',
  'new row for relation "procedure_template_call_bindings" violates check constraint "procedure_template_call_bindings_child_role_presence"',
  'T44 requires a role copy when its presence flag is true');
ROLLBACK TO body_checks;
SELECT pg_temp.requirement(pg_temp.u('b7', 72), pg_temp.u('cb', 10), pg_temp.u('b1', 37), pg_temp.u('cb', 20), pg_temp.u('b1', 52), 'required', '{}');
UPDATE procedure_template_rule_reads SET name = 'weight' WHERE rule_id = pg_temp.u('b2', 3);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Decision rule of step dry until dry of procedure template protocol reads weight, which the template does not declare',
  'T76 T372 refuses a rule reading the origin run of a requirement of its template');
UPDATE procedure_template_rule_reads SET name = 'amount' WHERE rule_id = pg_temp.u('b2', 3);
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T372 accepts a rule reading the input that takes the weight of the origin run');
ROLLBACK TO body_checks;
UPDATE procedure_template_rule_reads SET name = 'sample' WHERE rule_id = pg_temp.u('b2', 3);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Decision rule of step dry until dry of procedure template protocol reads sample, which the template does not declare',
  'T35 T76 refuses a read of a name of a callee the template does not declare');
ROLLBACK TO body_checks;
SELECT pg_temp.variable(pg_temp.u('e1', 36), pg_temp.u('cb', 10), 'dry moisture', 'local',
  '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"ratio","unit":"%","minimum_float":0,"maximum_float":100}');
UPDATE procedure_template_rule_reads SET name = 'dry moisture' WHERE rule_id = pg_temp.u('b2', 3);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Decision rule of step dry until dry of procedure template protocol reads dry moisture, which no step writes on the path from the start of the template. Give dry moisture a default or a nullable type, bind it on that path, or move the rule.',
  'T36 refuses a read of a variable no call binds onward');
UPDATE procedure_template_call_bindings SET parent_variable_id = pg_temp.u('e1', 36) WHERE id = pg_temp.u('b4', 4);
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T36 accepts the read once the call binds the output of its callee onward');
ROLLBACK TO body_checks;
SELECT pg_temp.variable(pg_temp.u('e1', 62), pg_temp.u('cb', 10), 'previous moisture', 'local',
  '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"ratio","unit":"%","minimum_float":0,"maximum_float":100}');
UPDATE procedure_template_variables SET previous_of_variable_namespace_id = namespace_id, previous_of_variable_id = pg_temp.u('b1', 40)
  WHERE id = pg_temp.u('e1', 62);
UPDATE procedure_template_rule_reads SET name = 'previous moisture' WHERE rule_id = pg_temp.u('b2', 3);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Decision rule of step dry until dry of procedure template protocol reads previous moisture, which no step writes on the path from the start of the template. Give previous moisture a default or a nullable type, bind it on that path, or move the rule.',
  'T57 T62 refuses a previous value with neither a default nor a nullable type');
UPDATE value_declarations SET nullable = true WHERE id = pg_temp.u('e1', 62);
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T62 accepts a nullable previous value');
UPDATE value_declarations SET nullable = false, default_float = 50 WHERE id = pg_temp.u('e1', 62);
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T62 accepts a previous value with a default');
ROLLBACK TO body_checks;
UPDATE procedure_templates SET state_id = 'deprecated' WHERE id = pg_temp.u('cb', 3);
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T37 permits parent publication after callee deprecation');
ROLLBACK TO body_checks;
UPDATE procedure_templates SET state_id = 'deprecated' WHERE id = pg_temp.u('cb', 3);
SET ROLE authenticated;
SELECT throws_ok($$SELECT pg_temp.new_alternative(pg_temp.u('b3', 1), pg_temp.u('cb', 3), 2)$$, '23514',
  'step b3000000-0000-7000-8000-000000000001 runs template cb000000-0000-7000-8000-000000000003, which is not published', 'T37 refuses a deprecated callee in a new call');
RESET ROLE;
ROLLBACK TO body_checks;
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 37), 'draft callee');
SELECT throws_ok($$SELECT pg_temp.new_alternative(pg_temp.u('b3', 2), pg_temp.u('cb', 37), 1)$$, '23503',
  'insert or update on table "procedure_template_step_alternatives" violates foreign key constraint "procedure_template_step_alternatives_child_published_fkey"',
  'T37 refuses a draft callee at alternative write time');
RESET ROLE;
ROLLBACK TO body_checks;
SET ROLE authenticated;
SELECT throws_ok($$SELECT pg_temp.new_edge(pg_temp.u('b3', 2), pg_temp.u('b3', 1))$$, '23514',
  'new row for relation "procedure_template_step_edges" violates check constraint "procedure_template_step_edges_position_order"',
  'T38 refuses a backward edge');
RESET ROLE;
ROLLBACK TO body_checks;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 40), pg_temp.u('b3', 2), pg_temp.u('cb', 1), pg_temp.u('b1', 2), pg_temp.u('b1', 35))$$,
  '23514', 'callee is not a step alternative', 'T40 refuses a binding to a callee the step does not list');
ROLLBACK TO body_checks;
SELECT throws_ok($$WITH binding AS (
    DELETE FROM procedure_template_call_bindings WHERE id = pg_temp.u('b4', 4) RETURNING *)
  INSERT INTO procedure_template_call_bindings
  (namespace_id, id, organization_namespace_id, organization_id, step_namespace_id, step_id,
    parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id,
    child_template_organization_namespace_id, child_template_organization_id, child_variable_namespace_id, child_variable_id,
    child_value_kind_id, parent_value_kind_id, batch_asset_model_namespace_id, batch_asset_model_id,
    batch_asset_model_organization_namespace_id, batch_asset_model_organization_id, child_has_asset_model, child_has_role,
    child_asset_model_namespace_id, child_asset_model_id, child_role_id, child_direction_id, parent_variable_namespace_id, parent_variable_id)
  SELECT namespace_id, id, organization_namespace_id, '20000000-0000-7000-8000-000000000009', step_namespace_id, step_id,
    parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id,
    child_template_organization_namespace_id, child_template_organization_id, child_variable_namespace_id, child_variable_id,
    child_value_kind_id, parent_value_kind_id, batch_asset_model_namespace_id, batch_asset_model_id,
    batch_asset_model_organization_namespace_id, batch_asset_model_organization_id, child_has_asset_model, child_has_role,
    child_asset_model_namespace_id, child_asset_model_id, child_role_id, child_direction_id, parent_variable_namespace_id, parent_variable_id FROM binding$$,
  '23514', 'callee is not a step alternative', 'T40 refuses a binding naming another organization than its step');
ROLLBACK TO body_checks;
DELETE FROM procedure_template_call_bindings WHERE id = pg_temp.u('b4', 4);
SAVEPOINT unbound_moisture;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 41), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 2), pg_temp.u('b1', 40))$$,
  '23514', 'child variable belongs to another template', 'T41 refuses a child variable of another template');
ROLLBACK TO unbound_moisture;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 42), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('b1', 12))$$,
  '23514', 'parent variable belongs to another template', 'T42 refuses a parent variable of another template');
ROLLBACK TO unbound_moisture;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 43), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('b1', 41))$$,
  '23514', 'binding kinds differ', 'T43 refuses a number bound to a model variable');
ROLLBACK TO unbound_moisture;
SELECT pg_temp.variable(pg_temp.u('e1', 43), pg_temp.u('cb', 10), 'remark', 'local', '{"value_kind_id":"text","storage_id":"text","maximum_length":64}');
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 44), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('e1', 43))$$,
  '23514', 'binding kinds differ', 'T43 refuses a number bound to a text');
ROLLBACK TO unbound_moisture;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 424), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('b1', 35))$$,
  '23514', 'binding units differ', 'T424 refuses numbers of incommensurable units');
ROLLBACK TO unbound_moisture;
SELECT pg_temp.variable(pg_temp.u('e1', 424), pg_temp.u('cb', 10), 'spin', 'local',
  '{"value_kind_id":"number","storage_id":"float","quantity_kind_id":"rotational_speed","unit":"{rpm}","minimum_float":0,"maximum_float":"Infinity","nullable":true}');
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 425), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 22), pg_temp.u('e1', 424))$$,
  '23514', 'binding units differ', 'T424 refuses numbers of two different named kinds');
ROLLBACK TO body_checks;
DELETE FROM procedure_template_call_bindings WHERE id = pg_temp.u('b4', 3);
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 44), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 21), pg_temp.u('b1', 32))$$,
  '23514', 'binding roles are incompatible', 'T44 refuses an input bound to an instrument');
ROLLBACK TO body_checks;
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 45), pg_temp.u('b3', 3), pg_temp.u('cb', 2), pg_temp.u('b1', 12), pg_temp.u('b1', 34))$$,
  '23514', 'parent variable has multiple writers', 'T45 refuses a second step writing the same parent variable');
ROLLBACK TO body_checks;
SELECT pg_temp.variable(pg_temp.u('e1', 47), pg_temp.u('cb', 10), 'other samples', 'input',
  '{"value_kind_id":"asset_collection","storage_id":"asset_collection","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","minimum_count":0,"maximum_count":8,"shortfall_fails":false}');
DELETE FROM procedure_template_call_bindings WHERE id = pg_temp.u('b4', 3);
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('b4', 3), pg_temp.u('b3', 2), pg_temp.u('cb', 3), pg_temp.u('b1', 21), pg_temp.u('e1', 47))$$,
  '23514', 'collection is not iterated by this step', 'T47 refuses passing an element of a collection the step does not iterate');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_steps SET for_each_variable_id = pg_temp.u('b1', 32) WHERE id = pg_temp.u('b3', 1);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_steps" violates foreign key constraint "procedure_template_steps_for_each_variable_fkey"',
  'T48 refuses iterating an asset variable');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO body_checks;
UPDATE procedure_template_step_alternatives SET rule_namespace_id = step_namespace_id, rule_id = pg_temp.u('b2', 1)
  WHERE step_id = pg_temp.u('b3', 1) AND position = 1;
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has a step whose last alternative carries a rule',
  'T49 refuses a guarded last alternative');
ROLLBACK TO body_checks;
UPDATE procedure_template_step_alternatives SET rule_namespace_id = NULL, rule_id = NULL WHERE step_id = pg_temp.u('b3', 1) AND position = 0;
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has a step whose alternative before the last carries no rule',
  'T49 refuses an unguarded alternative before the last');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_steps SET decision_rule_namespace_id = namespace_id, decision_rule_id = pg_temp.u('b2', 3)
    WHERE id = pg_temp.u('b3', 1)$$, '23514',
  'new row for relation "procedure_template_steps" violates check constraint "procedure_template_steps_decision_rule_repeated"',
  'T51 refuses a decision rule on a step that does not repeat');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_steps SET for_each_variable_namespace_id = NULL, for_each_variable_id = NULL,
    failure_rule_namespace_id = namespace_id, failure_rule_id = pg_temp.u('b2', 2) WHERE id = pg_temp.u('b3', 2)$$, '23514',
  'new row for relation "procedure_template_steps" violates check constraint "procedure_template_steps_failure_rule_for_each"',
  'T52 refuses a failure rule on a step without an iterated collection');
ROLLBACK TO body_checks;
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 53), 'dry elsewhere');
RESET ROLE;
SELECT pg_temp.new_rule(pg_temp.u('e5', 53), pg_temp.u('cb', 53), 'moisture > 10');
SELECT throws_ok($$UPDATE procedure_template_steps SET decision_rule_id = pg_temp.u('e5', 53) WHERE id = pg_temp.u('b3', 2);
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_steps" violates foreign key constraint "procedure_template_steps_decision_rule_fkey"',
  'T53 refuses a rule of another template');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO body_checks;
SELECT throws_ok($$INSERT INTO procedure_template_rule_reads (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, name)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('e2', 54), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('b2', 1), 'tissue_mass')$$, '23505',
  'duplicate key value violates unique constraint "procedure_template_rule_reads_rule_name_key"', 'T54 refuses a duplicate read name');
ROLLBACK TO body_checks;
SELECT is_empty($$SELECT table_name, column_name FROM information_schema.columns
    WHERE table_schema = 'public' AND table_name IN ('procedure_template_steps', 'procedure_template_step_alternatives', 'procedure_template_call_bindings',
        'procedure_template_argument_values') AND (column_name LIKE '%expression%' OR column_name LIKE '%instruction%')$$,
  'T55 no column of a call holds an expression for its instruction');
SELECT throws_ok($$SELECT pg_temp.call_binding(pg_temp.u('e4', 63), pg_temp.u('b3', 1), pg_temp.u('cb', 1), pg_temp.u('b1', 2), pg_temp.u('b1', 35))$$,
  '23505', 'duplicate key value violates unique constraint "procedure_template_call_bindings_child_variable_key"',
  'T63 refuses binding one child output twice');
ROLLBACK TO body_checks;
SELECT throws_ok($$UPDATE procedure_template_steps SET flow_slot_namespace_id = namespace_id, flow_slot_id = pg_temp.u('e8', 421)
    WHERE id = pg_temp.u('b3', 1)$$, '23514',
  'new row for relation "procedure_template_steps" violates check constraint "procedure_template_steps_one_sample_source"',
  'T421 refuses a step naming its samples by a slot and a collection');
ROLLBACK TO body_checks;
UPDATE procedure_template_steps SET for_each_variable_namespace_id = NULL, for_each_variable_id = NULL WHERE id = pg_temp.u('b3', 2);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has an alternative or repeated step without a collection',
  'T422 refuses a repeated step naming no collection');
ROLLBACK TO body_checks;
SELECT throws_ok($$INSERT INTO procedure_template_rule_number_pairs (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id,
      left_name, right_name)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b5', 425), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('b2', 1), 'amount', 'tissue_mass')$$, '23503',
  'insert or update on table "procedure_template_rule_number_pairs" violates foreign key constraint "procedure_template_rule_number_pairs_left_name_fkey"',
  'T425 refuses a pair naming a name the rule does not read');
ROLLBACK TO body_checks;
SELECT throws_ok($$INSERT INTO procedure_template_rule_number_pairs (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id,
      left_name, right_name)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b5', 426), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('b2', 1), 'buffer_mass', 'tissue_mass')$$, '23505',
  'duplicate key value violates unique constraint "procedure_template_rule_number_pairs_rule_names_key"',
  'T425 refuses a pair stored twice');
ROLLBACK TO body_checks;
UPDATE value_declarations SET unit = 'g' WHERE id = pg_temp.u('b1', 36);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Condition of branch 0 of step weigh each of procedure template protocol compares buffer_mass in g with tissue_mass in mg',
  'T426 refuses a rule comparing numbers in mg and in g');
ROLLBACK TO body_checks;
UPDATE value_declarations SET quantity_kind_id = 'length', ucum_code = 'm', unit = CASE id WHEN pg_temp.u('b1', 35) THEN 'km' ELSE '1000.m' END
  WHERE id IN (pg_temp.u('b1', 35), pg_temp.u('b1', 36));
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T635 publishes a rule comparing numbers in km and in 1000.m');
ROLLBACK TO body_checks;
UPDATE value_declarations SET quantity_kind_id = 'rotational_speed', ucum_code = '{rpm}', unit = '{rpm}'
  WHERE id IN (pg_temp.u('b1', 35), pg_temp.u('b1', 36));
SELECT lives_ok($$SELECT require_publishable_procedure_template('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$,
  'T636 publishes a rule comparing two rotational speeds in {rpm}');
UPDATE value_declarations SET quantity_kind_id = 'ratio', ucum_code = '%', unit = '1' WHERE id = pg_temp.u('b1', 36);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'Condition of branch 0 of step weigh each of procedure template protocol compares buffer_mass in 1 with tissue_mass in {rpm}',
  'T636 refuses a rule comparing a rotational speed with a ratio');
ROLLBACK TO body_checks;
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('cb', 423), 'empty');
SELECT pg_temp.new_template(pg_temp.u('cb', 424), 'scalar only');
RESET ROLE;
SELECT pg_temp.variable(pg_temp.u('e1', 423), pg_temp.u('cb', 424), 'note', 'output',
  '{"value_kind_id":"text","storage_id":"text","maximum_length":64}');
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 423))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000423 records nothing, having no variable and no step',
  'T423 refuses a template with no variable and no step');
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 424)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T423 publishes a template holding only a scalar variable');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO body_checks;
SAVEPOINT fixed_value_missing;
DELETE FROM public.values WHERE id = pg_temp.u('e9', 611);
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 has a fixed constraint argument without a value',
  'T610 refuses a fixed constraint argument holding no value');
ROLLBACK TO fixed_value_missing;

SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 10)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T49 T61 T71 T72 T73 T76 T90 T422 T426 a template authored with variables, calls, rules, statements, a derived variable and a constraint publishes');
SET CONSTRAINTS ALL DEFERRED;

-- A caller of the published protocol binds its output onward, and one parent calls the allocating and the measuring templates.
SELECT pg_temp.new_template(pg_temp.u('cb', 22), 'study');
SELECT pg_temp.new_step(pg_temp.u('b3', 21), pg_temp.u('cb', 22), pg_temp.u('cb', 10), 'run the protocol', 0);
SELECT pg_temp.new_step(pg_temp.u('b3', 22), pg_temp.u('cb', 22), pg_temp.u('cb', 20), 'allocate', 1);
SELECT pg_temp.new_step(pg_temp.u('b3', 23), pg_temp.u('cb', 22), pg_temp.u('cb', 21), 'measure', 2);
SELECT pg_temp.new_edge(pg_temp.u('b3', 22), pg_temp.u('b3', 23));
RESET ROLE;
SELECT lives_ok($$
  SELECT pg_temp.variable(pg_temp.u('b1', 71), pg_temp.u('cb', 22), 'mass', 'output',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "g", "minimum_float": 0, "maximum_float": "Infinity",
      "nullable": true}');
  SELECT pg_temp.call_binding(pg_temp.u('b4', 21), pg_temp.u('b3', 21), pg_temp.u('cb', 10), pg_temp.u('b1', 34), pg_temp.u('b1', 71));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T36 a published callee is called and the output its own callee writes crosses the call to the caller');
SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 22)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T36 T50 one parent calling the allocating and the measuring templates publishes');
SET CONSTRAINTS ALL DEFERRED;

-- One parent allocates an animal and measures it by a template that hides its group.
SAVEPOINT blinded_study;
SELECT pg_temp.new_template(pg_temp.u('cb', 498), 'measure blinded');
SELECT pg_temp.new_template(pg_temp.u('cb', 499), 'blinded study');
RESET ROLE;
SELECT pg_temp.variable(pg_temp.u('b1', number), pg_temp.u('cb', template), 'animal', 'input',
    '{"value_kind_id": "asset", "storage_id": "asset", "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001",
      "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input", "requires_asset": true}')
  FROM (VALUES (498, 498), (499, 499)) animal (number, template);
SELECT pg_temp.requirement(pg_temp.u('b7', 498), pg_temp.u('cb', 498), pg_temp.u('b1', 498), pg_temp.u('cb', 20), pg_temp.u('b1', 53), 'hidden',
  '{"hidden_variable_id": "b1000000-0000-7000-8000-000000000051"}');
SET ROLE authenticated;
SELECT pg_temp.publish(pg_temp.u('cb', 498));
SELECT pg_temp.new_step(pg_temp.u('b3', 498), pg_temp.u('cb', 499), pg_temp.u('cb', 20), 'allocate', 0);
SELECT pg_temp.new_step(pg_temp.u('b3', 499), pg_temp.u('cb', 499), pg_temp.u('cb', 498), 'measure', 1);
SELECT pg_temp.new_edge(pg_temp.u('b3', 498), pg_temp.u('b3', 499));
RESET ROLE;
SELECT pg_temp.call_binding(pg_temp.u('b4', 498), pg_temp.u('b3', 498), pg_temp.u('cb', 20), pg_temp.u('b1', 53), pg_temp.u('b1', 499));
SELECT pg_temp.call_binding(pg_temp.u('b4', 499), pg_temp.u('b3', 499), pg_temp.u('cb', 498), pg_temp.u('b1', 498), pg_temp.u('b1', 499));
SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('cb', 499)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T499 a parent passing one animal to its allocation and to the measurement that hides its group publishes');
ROLLBACK TO blinded_study;
SET CONSTRAINTS ALL DEFERRED;

-- A second version of the protocol keeps the first as its first version.
SELECT pg_temp.create_ownable(pg_temp.u('cb', 11));
-- Writes the version `template_version` of the protocol under `first_version`.
CREATE FUNCTION pg_temp.protocol_version(template_version INTEGER, first_version UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name,
      version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 11), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates',
      CASE WHEN template_version = 1 THEN 'other protocol' ELSE 'protocol' END, template_version,
      CASE WHEN template_version > 1 THEN '30000000-0000-7000-8000-000000000001'::uuid END, CASE WHEN template_version > 1 THEN pg_temp.u('cb', 10) END,
      nullif(template_version - 1, 0), '30000000-0000-7000-8000-000000000001', first_version, '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 11));
$$;
SELECT throws_ok($$SELECT pg_temp.protocol_version(2, pg_temp.u('cb', 1))$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000011 does not keep the first version of the version it follows',
  'T350 refuses a later version of another chain');
SELECT throws_ok($$SELECT pg_temp.protocol_version(1, pg_temp.u('cb', 1))$$, '23514',
  'new row for relation "procedure_templates" violates check constraint "procedure_templates_first_version_itself"',
  'T350 refuses a first version naming another template');
SELECT lives_ok($$
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name,
      version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 11), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'protocol', 2,
      '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), 1, '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 11));
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T350 a later version names the first version of its predecessor');
SELECT is((SELECT (first_version_id = id) FROM procedure_templates WHERE id = pg_temp.u('cb', 10)), true, 'T350 a first version names itself');
RESET ROLE;

SAVEPOINT kind_storage;
SELECT throws_ok($$SELECT pg_temp.property(pg_temp.u('e1', 1), 'a1000000-0000-7000-8000-000000000001', 'wrong storage',
    '{"value_kind_id":"uuid","storage_id":"text","maximum_length":64}')$$, '23503',
  'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_kind_storage_fkey"',
  'T1 refuses a kind paired with another storage');
ROLLBACK TO kind_storage;

SELECT pg_temp.property(pg_temp.u('e1', 4), 'a1000000-0000-7000-8000-000000000001', 'referenced asset',
  '{"value_kind_id":"asset","storage_id":"asset","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","requires_asset":true}');
SAVEPOINT asset_reference;
SELECT throws_ok($$SELECT pg_temp.store_property(pg_temp.u('e2', 44), pg_temp.u('e1', 4),
    '{"model_namespace":"30000000-0000-7000-8000-000000000001","model":"a1000000-0000-7000-8000-000000000001",
      "asset_namespace":"30000000-0000-7000-8000-000000000001","asset":"ffffffff-ffff-4fff-8fff-ffffffffffff"}');
    SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "values" violates foreign key constraint "values_asset_fkey"',
  'T4 refuses an asset identifier without a referenced asset');
ROLLBACK TO asset_reference;

SELECT lives_ok($$UPDATE value_declarations SET minimum_float = 1, maximum_float = 100
    WHERE id = 'a4000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'T404 a number parameter holds a positive lower bound and an upper bound');
SAVEPOINT parameter_bounds;
SELECT throws_ok($$UPDATE value_declarations SET value_kind_id = 'text', storage_id = 'text', maximum_float = NULL
    WHERE id = 'a4000000-0000-7000-8000-000000000001'$$, '23514',
  'new row for relation "value_declarations" violates check constraint "value_declarations_number_columns"',
  'T8 T404 refuses a lower number bound on a text parameter');
ROLLBACK TO parameter_bounds;
SELECT throws_ok($$UPDATE value_declarations SET value_kind_id = 'text', storage_id = 'text', minimum_float = NULL
    WHERE id = 'a4000000-0000-7000-8000-000000000001'$$, '23514',
  'new row for relation "value_declarations" violates check constraint "value_declarations_number_columns"',
  'T404 refuses an upper number bound on a text parameter');
ROLLBACK TO parameter_bounds;
SELECT throws_ok($$UPDATE catalog_function_parameters SET unit_rule_id = 'undeclared'
    WHERE id = 'a4000000-0000-7000-8000-000000000001'$$, '23503',
  'insert or update on table "catalog_function_parameters" violates foreign key constraint "catalog_function_parameters_unit_rule_id_fkey"',
  'T607 refuses an undeclared unit rule');
ROLLBACK TO parameter_bounds;

-- A catalog function `scale` of a number in any unit, a factor in `1`, a bound in the unit of the number and a flag.
SELECT lives_ok($$
  INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, result_unit_rule_id, result_unit_position, owner_namespace_id, owner_id)
    VALUES ('scale', 'number', 'derived', 'Scale', 'Multiplies the number by the factor.', 'parameter', 1,
      'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000614');
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', pg_temp.u('d6', position),
      'owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'owner_id', 'a4f00000-0000-7000-8000-000000000614',
      'table_name_id', 'catalog_function_parameters') || limits)
    FROM (VALUES (1, '{"value_kind_id": "number", "storage_id": "float", "minimum_float": "-Infinity", "maximum_float": "Infinity"}'::jsonb),
      (2, '{"value_kind_id": "number", "storage_id": "float", "minimum_float": 0, "maximum_float": "Infinity", "unit": "1"}'),
      (3, '{"value_kind_id": "number", "storage_id": "float", "minimum_float": "-Infinity", "maximum_float": "Infinity"}'),
      (4, '{"value_kind_id": "boolean", "storage_id": "boolean"}')) declared (position, limits);
  INSERT INTO catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position, name, label, description,
      value_kind_id, unit_text, unit_rule_id, unit_position, ratio_scale)
    SELECT 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000614', 'bc3cf2e2-768c-4af9-bf86-65f23378a212',
      pg_temp.u('d6', position), 'scale', position, 'parameter ' || position, 'Parameter', 'An argument.', kind, unit, rule, followed, ratio
    FROM (VALUES (1, 'number', '', 'any', NULL::integer, true), (2, 'number', '1', 'unit', NULL, true), (3, 'number', '', 'parameter', 1, false),
      (4, 'boolean', '', NULL, NULL, NULL)) parameter (position, kind, unit, rule, followed, ratio);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'T614 T615 T616 T639 a function states a unit rule and a ratio scale for each number and none for a boolean');
SET CONSTRAINTS ALL DEFERRED;
-- Refuses the change `change` of the parameter at `parameter_position` of `scale` by `constraint_name`.
CREATE FUNCTION pg_temp.refuses_parameter(parameter_position INTEGER, change TEXT, constraint_name TEXT, description TEXT) RETURNS TEXT LANGUAGE sql AS $$
  SELECT throws_ok(format('UPDATE catalog_function_parameters SET %s WHERE catalog_function_id = ''scale'' AND position = %s', change, parameter_position),
    '23514', format('new row for relation "catalog_function_parameters" violates check constraint "%s"', constraint_name), description)
$$;
SELECT pg_temp.refuses_parameter(4, $$unit_rule_id = 'any'$$, 'catalog_function_parameters_unit_rule', 'T614 refuses a unit rule on a boolean parameter');
SELECT pg_temp.refuses_parameter(1, 'unit_rule_id = NULL', 'catalog_function_parameters_unit_rule', 'T614 refuses a number parameter without a unit rule');
SELECT pg_temp.refuses_parameter(1, $$unit_rule_id = 'product'$$, 'catalog_function_parameters_unit_rule', 'T614 refuses the rule product on a parameter');
SELECT pg_temp.refuses_parameter(1, $$unit_rule_id = 'unit'$$, 'catalog_function_parameters_unit_rule', 'T614 refuses the rule unit without its unit');
SELECT pg_temp.refuses_parameter(2, $$unit_rule_id = 'any'$$, 'catalog_function_parameters_unit_rule', 'T614 refuses a unit without the rule unit');
SELECT throws_ok($$UPDATE catalog_function_parameters SET unit_text = 'mg' WHERE catalog_function_id = 'scale' AND position = 2; SET CONSTRAINTS ALL IMMEDIATE$$,
  '23503', 'insert or update on table "catalog_function_parameters" violates foreign key constraint "catalog_function_parameters_declaration_unit_fkey"',
  'T614 refuses a parameter naming another unit than its declaration');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.refuses_parameter(1, 'unit_position = 2', 'catalog_function_parameters_unit_position', 'T615 refuses a position without the rule parameter');
SELECT pg_temp.refuses_parameter(3, 'unit_position = NULL', 'catalog_function_parameters_unit_position', 'T615 refuses the rule parameter without a position');
SELECT pg_temp.refuses_parameter(3, 'unit_position = 3', 'catalog_function_parameters_unit_position', 'T615 refuses the position of the parameter itself');
SELECT throws_ok($$UPDATE catalog_function_parameters SET unit_position = 4 WHERE catalog_function_id = 'scale' AND position = 3$$, '23503',
  'insert or update on table "catalog_function_parameters" violates foreign key constraint "catalog_function_parameters_unit_position_fkey"',
  'T615 refuses the position of a boolean parameter');
SELECT pg_temp.refuses_parameter(4, 'ratio_scale = false', 'catalog_function_parameters_ratio_scale', 'T639 refuses a ratio scale on a boolean parameter');
SELECT pg_temp.refuses_parameter(1, 'ratio_scale = NULL', 'catalog_function_parameters_ratio_scale', 'T639 refuses a number parameter without a ratio scale');
SELECT throws_ok(format('UPDATE catalog_functions SET %s WHERE id = %L', change, function), '23514',
    'new row for relation "catalog_functions" violates check constraint "catalog_functions_result_unit_rule"', 'T616 refuses ' || description)
  FROM (VALUES ('at_least', $$result_unit_rule_id = 'any'$$, 'a unit rule on a boolean result'),
    ('scale', 'result_unit_rule_id = NULL, result_unit_position = NULL', 'a number result without a unit rule'),
    ('scale', $$result_unit_rule_id = 'unit', result_unit_position = NULL$$, 'the rule unit on a result'),
    ('scale', $$result_unit_rule_id = 'product'$$, 'a position without the rule parameter'),
    ('scale', 'result_unit_position = NULL', 'the rule parameter without a position')) refused (function, change, description);
SELECT lives_ok($$UPDATE catalog_functions SET result_unit_rule_id = 'product', result_unit_position = NULL WHERE id = 'scale'$$,
  'T616 a number result follows the product of its arguments');
SET ROLE authenticated;
SELECT is((SELECT count(*) FROM catalog_functions WHERE id = 'scale'), 1::BIGINT, 'T324 a client reads a function a migration added');
SELECT throws_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, owner_namespace_id, owner_id)
    VALUES ('forged', 'boolean', 'constraint', 'Forged', 'Written by a client.', '30000000-0000-7000-8000-000000000001', gen_random_uuid())$$, '42501',
  'permission denied for table catalog_functions', 'T324 a client adds no function to the catalog');
RESET ROLE;
ROLLBACK TO parameter_bounds;

SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('ec', 90), 'JSON consumer');
SELECT pg_temp.parameter(pg_temp.u('e7', 90), pg_temp.u('ec', 90));
RESET ROLE;
SELECT pg_temp.variable(pg_temp.u('e1', 90), pg_temp.u('ec', 90), 'settings', 'input',
  '{"value_kind_id":"json","storage_id":"text","maximum_length":4096}');
SELECT pg_temp.variable(pg_temp.u('e6', 90), pg_temp.u('ec', 90), 'sample', 'input',
  '{"value_kind_id":"asset","storage_id":"asset","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","requires_asset":false}');
SELECT pg_temp.publish(pg_temp.u('ec', 90));
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('ec', number), 'stored ' || kind)
  FROM (VALUES (5, 'point'), (6, 'uuid'), (401, 'json')) cases(number, kind);
SELECT pg_temp.new_step(pg_temp.u('e3', number), pg_temp.u('ec', number), pg_temp.u('ec', 90), 'inspect', 0)
  FROM unnest(ARRAY[5, 6, 401]) number;
RESET ROLE;
SELECT pg_temp.variable(pg_temp.u('e1', number), pg_temp.u('ec', number), 'stored', 'input',
    jsonb_build_object('value_kind_id', kind, 'storage_id', storage, 'maximum_length', CASE WHEN kind = 'json' THEN 4096 END))
  FROM (VALUES (5, 'point', 'point'), (6, 'uuid', 'uuid'), (401, 'json', 'text')) cases(number, kind, storage);
SELECT pg_temp.variable(pg_temp.u('e4', number), pg_temp.u('ec', number), 'readable', 'input',
  '{"value_kind_id":"boolean","storage_id":"boolean","default_boolean":true}')
  FROM unnest(ARRAY[5, 6, 401]) number;
SELECT pg_temp.rule(pg_temp.u('e5', number), pg_temp.u('ec', number), 'stored IS NOT NULL', ARRAY['stored'])
  FROM unnest(ARRAY[5, 6, 401]) number;
UPDATE procedure_template_steps SET decision_rule_namespace_id = namespace_id, decision_rule_id = pg_temp.u('e5', 6),
  repeated = true WHERE id = pg_temp.u('e3', 6);
SELECT pg_temp.variable(pg_temp.u('e6', number), pg_temp.u('ec', number), 'samples', 'input',
  '{"value_kind_id":"asset_collection","storage_id":"asset_collection","asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
    "asset_model_id":"a1000000-0000-7000-8000-000000000001","role_id":"input","minimum_count":0,"maximum_count":10,"shortfall_fails":false}')
  FROM unnest(ARRAY[5, 6, 401]) number;
UPDATE procedure_template_steps SET for_each_variable_namespace_id = namespace_id,
  for_each_variable_id = CASE id WHEN pg_temp.u('e3', 5) THEN pg_temp.u('e6', 5) WHEN pg_temp.u('e3', 6) THEN pg_temp.u('e6', 6) ELSE pg_temp.u('e6', 401) END
  WHERE id IN (pg_temp.u('e3', 5), pg_temp.u('e3', 6), pg_temp.u('e3', 401));
UPDATE procedure_template_steps SET failure_rule_namespace_id = namespace_id, failure_rule_id = pg_temp.u('e5', 5)
  WHERE id = pg_temp.u('e3', 5);
UPDATE procedure_template_step_alternatives SET rule_namespace_id = step_namespace_id, rule_id = pg_temp.u('e5', 401)
  WHERE step_id = pg_temp.u('e3', 401);
SET ROLE authenticated;
SELECT pg_temp.new_alternative(pg_temp.u('e3', 401), pg_temp.u('cb', 1), 1);
RESET ROLE;

SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$
  INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id, table_name_id,
      declaration_namespace_id, declaration_id, declaration_owner_namespace_id, declaration_owner_id, value_kind_id, storage_id,
      maximum_length, text_value)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('e2', 402), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('ec', 401),
      'procedure_template_argument_values', '30000000-0000-7000-8000-000000000001', pg_temp.u('e1', 90),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('ec', 90), 'json', 'text', 4096, '{"gradient":[10,20]}');
  INSERT INTO procedure_template_argument_values (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id,
      parent_template_id, step_namespace_id, step_id, child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('e2', 402), '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('ec', 401),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('e3', 401), '30000000-0000-7000-8000-000000000001', pg_temp.u('ec', 90),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('e1', 90));
  SET CONSTRAINTS ALL IMMEDIATE$$, 'T401 stores a JSON fixed argument');
SELECT is((SELECT stored.text_value FROM public.values stored JOIN procedure_template_argument_values argument
    USING (namespace_id, id) WHERE argument.id = pg_temp.u('e2', 402)), '{"gradient":[10,20]}',
  'T401 reads the JSON fixed argument');

SELECT pg_temp.call_binding(pg_temp.u('e4', number), pg_temp.u('e3', number), pg_temp.u('ec', 90), pg_temp.u('e6', 90), pg_temp.u('e6', number))
  FROM unnest(ARRAY[5, 6, 401]) number;
SELECT pg_temp.call_binding(pg_temp.u('e4', 402), pg_temp.u('e3', 401), pg_temp.u('cb', 1), pg_temp.u('b1', 1), pg_temp.u('e6', 401));

INSERT INTO procedure_template_statements (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, case_id, action_id)
  SELECT '30000000-0000-7000-8000-000000000001', pg_temp.u('e4', number), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('ec', number), 'failure', 'nothing' FROM unnest(ARRAY[5, 6, 401]) number;

SAVEPOINT unreadable_rule;
SELECT throws_ok(format('SELECT pg_temp.publish(%L)', pg_temp.u('ec', number)), '23514',
    label || ' of step inspect of procedure template stored ' || kind || ' reads stored, whose kind no rule reads',
    description)
  FROM (VALUES (5, 'point', 'Failure rule', 'T5 refuses a rule reading point at publication'),
    (6, 'uuid', 'Decision rule', 'T6 refuses a rule reading uuid at publication'),
    (401, 'json', 'Condition of branch 0', 'T401 refuses a rule reading json at publication')) cases(number, kind, label, description);
ROLLBACK TO unreadable_rule;
UPDATE procedure_template_rule_reads SET name = 'readable' WHERE rule_id IN (pg_temp.u('e5', 5), pg_temp.u('e5', 6), pg_temp.u('e5', 401));
UPDATE procedure_template_rules SET expression = 'readable' WHERE id IN (pg_temp.u('e5', 5), pg_temp.u('e5', 6), pg_temp.u('e5', 401));
SELECT lives_ok($$SELECT pg_temp.publish(pg_temp.u('ec', number)) FROM unnest(ARRAY[5, 6, 401]) number; SET CONSTRAINTS ALL IMMEDIATE$$,
  'T5 T6 T401 publish stored kinds when the rules read a boolean');

SELECT lives_ok($$SELECT pg_temp.property(pg_temp.u('e1', 377), 'a1000000-0000-7000-8000-000000000001', 'different property',
    '{"value_kind_id":"boolean","storage_id":"boolean"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'T377 T417 declares different property names on one model');
SELECT throws_ok($$SELECT pg_temp.property(pg_temp.u('e2', 377), 'a1000000-0000-7000-8000-000000000001', 'different property',
    '{"value_kind_id":"boolean","storage_id":"boolean"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23505',
  'duplicate key value violates unique constraint "model_property_declarations_model_name_key"',
  'T377 refuses the same property name on one model');
SELECT is((SELECT count(*) FROM model_property_declarations property
    JOIN asset_model_ancestors ancestor ON (ancestor.ancestor_model_namespace_id, ancestor.ancestor_model_id) =
      (property.model_namespace_id, property.model_id)
    WHERE ancestor.descendant_model_id = 'a1000000-0000-7000-8000-000000000002' AND property.name = 'different property'), 1::bigint,
  'T378 a descendant inherits its ancestor property');
SELECT throws_ok($$SELECT pg_temp.property(pg_temp.u('e1', 378), 'a1000000-0000-7000-8000-000000000002', 'different property',
    '{"value_kind_id":"boolean","storage_id":"boolean"}'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514',
  'property name is already inherited', 'T378 refuses redeclaring an inherited property name');

SAVEPOINT declaration_limits;
SELECT throws_ok(
    format('UPDATE value_declarations SET %s WHERE id = %L', assignment, declaration),
    '23514', format('new row for relation "value_declarations" violates check constraint "%s"', constraint_name),
    row_id || ' refuses ' || refusal)
FROM (VALUES
    ('T8', 'a2000000-0000-7000-8000-000000000004', 'unit = ''m''', 'value_declarations_number_columns', 'number limits on a boolean'),
    ('T10', 'a2000000-0000-7000-8000-000000000001', 'minimum_float = 2, maximum_float = 1, default_float = NULL', 'value_declarations_float_bounds', 'reversed number bounds'),
    ('T11', 'a2000000-0000-7000-8000-000000000001', 'default_float = -1', 'value_declarations_float_default', 'a default below its bound'),
    ('T12', 'a2000000-0000-7000-8000-000000000001', 'default_float = ''Infinity''', 'value_declarations_float_default', 'an infinite default'),
    ('T12', 'a2000000-0000-7000-8000-000000000001', 'default_float = ''NaN''', 'value_declarations_float_default', 'a NaN default'),
    ('T13', 'a2000000-0000-7000-8000-000000000003', 'minimum_integer = 2, maximum_integer = 1, default_integer = NULL', 'value_declarations_integer_bounds', 'reversed integer bounds'),
    ('T14', 'a2000000-0000-7000-8000-000000000003', 'minimum_integer = 0, default_integer = -1', 'value_declarations_integer_default', 'an integer default below its bound'),
    ('T15', 'a2000000-0000-7000-8000-000000000005', 'default_boolean = true', 'value_declarations_boolean_columns', 'a boolean default on text'),
    ('T16', 'a2000000-0000-7000-8000-000000000005', 'maximum_length = 0', 'value_declarations_maximum_length', 'zero text length'),
    ('T16', 'a2000000-0000-7000-8000-000000000005', 'maximum_length = 65537', 'value_declarations_maximum_length', 'an excessive text length'),
    ('T17', 'a2000000-0000-7000-8000-000000000005', 'default_text = ''ab''', 'value_declarations_text_default', 'a text default beyond its limit'),
    ('T19', 'a2000000-0000-7000-8000-000000000007', 'clock_checked = NULL', 'value_declarations_instant_columns', 'an instant without clock policy'),
    ('T19', 'a2000000-0000-7000-8000-000000000005', 'clock_checked = false', 'value_declarations_instant_columns', 'clock policy on text'),
    ('T24', 'b1000000-0000-7000-8000-000000000042', 'typing_declaration_namespace_id = NULL, typing_declaration_id = NULL', 'value_declarations_model_columns', 'an asset without a typing source'),
    ('T24', 'b1000000-0000-7000-8000-000000000042', 'asset_model_namespace_id = namespace_id, asset_model_id = ''a1000000-0000-7000-8000-000000000001'', asset_model_organization_namespace_id = organization_namespace_id, asset_model_organization_id = organization_id', 'value_declarations_model_columns', 'an asset with two typing sources'),
    ('T27', 'b1000000-0000-7000-8000-000000000042', 'role_id = NULL', 'value_declarations_role_columns', 'an asset without a role'),
    ('T27', 'b1000000-0000-7000-8000-000000000031', 'role_id = NULL', 'value_declarations_role_columns', 'a collection without a role'),
    ('T27', 'a2000000-0000-7000-8000-000000000005', 'role_id = ''input''', 'value_declarations_role_columns', 'a role on text'),
    ('T28', 'a2000000-0000-7000-8000-000000000005', 'requires_asset = false', 'value_declarations_role_columns', 'an asset requirement on text'),
    ('T28', 'b1000000-0000-7000-8000-000000000042', 'requires_asset = NULL', 'value_declarations_role_columns', 'an asset that does not say whether it requires one'),
    ('T29', 'b1000000-0000-7000-8000-000000000041', 'asset_model_namespace_id = NULL, asset_model_id = NULL, asset_model_organization_namespace_id = NULL, asset_model_organization_id = NULL, typing_declaration_namespace_id = namespace_id, typing_declaration_id = id', 'value_declarations_model_columns', 'a typing variable in place of a model'),
    ('T29', 'b1000000-0000-7000-8000-000000000031', 'asset_model_namespace_id = NULL, asset_model_id = NULL, asset_model_organization_namespace_id = NULL, asset_model_organization_id = NULL, typing_declaration_namespace_id = namespace_id, typing_declaration_id = ''b1000000-0000-7000-8000-000000000041''', 'value_declarations_model_columns', 'a typing variable in place of the model of a collection'),
    ('T30', 'b1000000-0000-7000-8000-000000000031', 'minimum_count = -1', 'value_declarations_counts', 'a negative collection minimum'),
    ('T30', 'b1000000-0000-7000-8000-000000000031', 'minimum_count = 9', 'value_declarations_counts', 'reversed collection counts'),
    ('T34', 'a2000000-0000-7000-8000-000000000009', 'default_text = ''H2O''', 'value_declarations_text_columns', 'a formula default'),
    ('T34', 'a2000000-0000-7000-8000-000000000010', 'default_text = ''x''', 'value_declarations_text_columns', 'a default on a point'),
    ('T34', 'a2000000-0000-7000-8000-000000000011', 'default_text = ''x''', 'value_declarations_text_columns', 'a default on an identifier'),
    ('T34', 'b1000000-0000-7000-8000-000000000042', 'default_text = ''x''', 'value_declarations_text_columns', 'a default on an asset'),
    ('T34', 'b1000000-0000-7000-8000-000000000041', 'default_text = ''x''', 'value_declarations_text_columns', 'a default on an asset model'),
    ('T34', 'b1000000-0000-7000-8000-000000000031', 'default_text = ''x''', 'value_declarations_text_columns', 'a default on a collection'),
    ('T405', 'a2000000-0000-7000-8000-000000000012', 'maximum_length = NULL', 'value_declarations_text_columns', 'JSON without a length limit'),
    ('T405', 'a2000000-0000-7000-8000-000000000012', 'default_text = ''{}''', 'value_declarations_text_columns', 'a JSON default'),
    ('T406', 'a2000000-0000-7000-8000-000000000013', 'unit = ''no-such-unit''', 'value_declarations_unit_ucum', 'an invalid unit'),
    ('T407', 'a2000000-0000-7000-8000-000000000013', 'unit = ''s''', 'value_declarations_unit_kind', 'a unit outside its quantity kind'),
    ('T409', 'a2000000-0000-7000-8000-000000000003', 'unit = ''m''', 'value_declarations_number_columns', 'a unit on an integer'),
    ('T409', 'a2000000-0000-7000-8000-000000000005', 'unit = ''m''', 'value_declarations_number_columns', 'a unit on text'),
    ('T412', 'a2000000-0000-7000-8000-000000000014', 'minimum_float = ''-Infinity'', maximum_float = ''Infinity''', 'value_declarations_strict_bound', 'strict enforcement without a finite bound'),
    ('T413', 'a2000000-0000-7000-8000-000000000005', 'tolerance_percentage = 5', 'value_declarations_number_columns', 'a tolerance on text'),
    ('T414', 'a2000000-0000-7000-8000-000000000001', 'tolerance_percentage = 0', 'value_declarations_tolerance_positive', 'zero tolerance'),
    ('T414', 'a2000000-0000-7000-8000-000000000001', 'tolerance_percentage = -1', 'value_declarations_tolerance_positive', 'negative tolerance'),
    ('T608', 'a2000000-0000-7000-8000-000000000002', 'minimum_float = NULL', 'value_declarations_number_columns', 'an absent number minimum'),
    ('T608', 'a2000000-0000-7000-8000-000000000002', 'maximum_float = NULL', 'value_declarations_number_columns', 'an absent number maximum'),
    ('T608', 'a2000000-0000-7000-8000-000000000003', 'minimum_integer = NULL', 'value_declarations_integer_columns', 'an absent integer minimum'),
    ('T608', 'a2000000-0000-7000-8000-000000000003', 'maximum_integer = NULL', 'value_declarations_integer_columns', 'an absent integer maximum'),
    ('T609', 'a4000000-0000-7000-8000-000000000001', 'organization_namespace_id = ''30000000-0000-7000-8000-000000000001'', organization_id = ''20000000-0000-7000-8000-000000000001''', 'value_declarations_owner_presence', 'a parameter with an owner'),
    ('T609', 'a2000000-0000-7000-8000-000000000005', 'organization_namespace_id = NULL, organization_id = NULL', 'value_declarations_owner_presence', 'a property without an owner'),
    ('T609', 'b1000000-0000-7000-8000-000000000002', 'organization_namespace_id = NULL, organization_id = NULL', 'value_declarations_owner_presence', 'a variable without an owner')
) cases(row_id, declaration, assignment, constraint_name, refusal);
ROLLBACK TO declaration_limits;

SELECT throws_ok(format('UPDATE value_declarations SET unit = %L WHERE id = %L', spelling, 'a2000000-0000-7000-8000-000000000013'),
    '23514', 'new row for relation "value_declarations" violates check constraint "value_declarations_unit_ucum"',
    'T641 refuses declaration unit ' || spelling)
FROM unnest(ARRAY['m+2', 'm02', 'm1', '(m)']) spelling;
SELECT throws_ok(format('INSERT INTO quantity_kinds (id, unit_symbol, ucum_code) VALUES (%L, %L, %L)', spelling, spelling, spelling),
    '23514', 'new row for relation "quantity_kinds" violates check constraint "quantity_kinds_ucum_code"',
    'T408 T641 refuses quantity code ' || spelling)
FROM unnest(ARRAY['no-such-unit', 'm+2', 'm02', 'm1', '(m)']) spelling;
SELECT lives_ok($$INSERT INTO quantity_kinds (id, unit_symbol, ucum_code)
    SELECT spelling, spelling, spelling FROM unnest(ARRAY['m2', 'm', 'm.s', 's.m']) spelling$$,
    'T408 T641 accepts strict quantity codes');
SELECT is(evaluated, expected, 'T474 ' || expression) FROM (VALUES
  ('mg is strict', ucum_is_strict('mg'), true),
  ('no-such-unit is not strict', ucum_is_strict('no-such-unit'), false),
  ('mg is commensurable with kg', ucum_is_commensurable('mg', 'kg'), true),
  ('mg is not commensurable with mL', ucum_is_commensurable('mg', 'mL'), false),
  ('km is the same unit as 1000.m', ucum_is_same_unit('km', '1000.m'), true),
  ('mg is not the same unit as g', ucum_is_same_unit('mg', 'g'), false),
  ('mg is on a ratio scale', ucum_is_ratio_scale('mg'), true),
  ('Cel is not on a ratio scale', ucum_is_ratio_scale('Cel'), false),
  ('the coherent unit of Cel is K', ucum_coherent_unit('Cel') = 'K', true),
  ('the coherent unit of mL is m3', ucum_coherent_unit('mL') = 'm3', true),
  ('25 Cel is 298.15 K', ucum_convert(25, 'Cel', 'K') = 298.15, true),
  ('5 mg is 0.000005 kg', ucum_convert(5, 'mg', 'kg') = 0.000005, true)) agreement (expression, evaluated, expected);
SELECT ok(ucum_is_valid('m+2') AND ucum_is_strict('m2') AND ucum_is_commensurable('mg', 'kg')
    AND ucum_is_same_unit('km', '1000.m') AND ucum_is_ratio_scale('mg')
    AND ucum_coherent_unit('Cel') = 'K' AND abs(ucum_convert(5, 'mg', 'kg') - 0.000005) < 1e-12,
    'T474 UCUM functions parse compare and convert units');

SELECT throws_ok($$SELECT pg_temp.variable(pg_temp.u('f1', 9), pg_temp.u('cb', 1), 'mass', 'local',
    '{"value_kind_id":"boolean","storage_id":"boolean"}')$$, '23505',
    'duplicate key value violates unique constraint "procedure_template_variables_template_name_key"',
    'T9 refuses a duplicate variable name within one template');
SELECT throws_ok($$UPDATE declaration_choices SET choice = 'red' WHERE id = 'a3000000-0000-7000-8000-000000000002'$$,
    '23505', 'duplicate key value violates unique constraint "declaration_choices_declaration_choice_key"',
    'T20 refuses duplicate choice text');
SELECT throws_ok($$UPDATE declaration_choices SET position = 1 WHERE id = 'a3000000-0000-7000-8000-000000000002'$$,
    '23505', 'duplicate key value violates unique constraint "declaration_choices_declaration_position_key"',
    'T21 refuses duplicate choice positions');
SELECT throws_ok($$UPDATE declaration_choices SET is_default = true WHERE id = 'a3000000-0000-7000-8000-000000000002'$$,
    '23505', 'duplicate key value violates unique constraint "declaration_choices_one_default"',
    'T22 refuses two default choices');
SELECT throws_ok($$UPDATE declaration_choices SET declaration_id = 'a2000000-0000-7000-8000-000000000005'
    WHERE id = 'a3000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "declaration_choices" violates foreign key constraint "declaration_choices_declaration_fkey"',
    'T23 refuses a choice of a text declaration');
SELECT throws_ok($$UPDATE value_declarations SET typing_declaration_id = pg_temp.u('b1', 33)
    WHERE id = pg_temp.u('b1', 42); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_typing_declaration_fkey"',
    'T25 refuses a scalar typing declaration');
SELECT throws_ok($$UPDATE value_declarations SET asset_model_namespace_id = NULL, asset_model_id = NULL,
    asset_model_organization_namespace_id = NULL, asset_model_organization_id = NULL,
    typing_declaration_namespace_id = namespace_id, typing_declaration_id = pg_temp.u('b1', 41)
    WHERE id = pg_temp.u('b1', 53); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "value_declarations" violates foreign key constraint "value_declarations_typing_declaration_fkey"',
    'T26 refuses a typing declaration of another template');
SELECT throws_ok($$UPDATE procedure_template_variables SET procedure_template_id = pg_temp.u('cb', 2)
    WHERE id = pg_temp.u('b1', 3); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "procedure_template_variables" violates foreign key constraint "procedure_template_variables_declaration_owner_fkey"',
    'T415 refuses a variable whose declaration has another owner');
SELECT throws_ok($$UPDATE declaration_choices SET resource_id = 'a1000000-0000-7000-8000-000000000002'
    WHERE id = 'a3000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$$,
    '23503', 'insert or update on table "declaration_choices" violates foreign key constraint "declaration_choices_declaration_fkey"',
    'T416 refuses a choice whose declaration has another owner');
SELECT throws_ok($$SELECT pg_temp.property(pg_temp.u('f1', 417), 'a1000000-0000-7000-8000-000000000001', 'neck length',
    '{"value_kind_id":"boolean","storage_id":"boolean"}'); SET CONSTRAINTS ALL IMMEDIATE$$,
    '23514', 'property name is already declared below', 'T417 refuses a name already declared below the model');
SELECT is((SELECT requires_asset FROM value_declarations WHERE id = pg_temp.u('b1', 1)), false,
    'T28 an asset declaration accepts its model alone');
SELECT lives_ok($$UPDATE declaration_choices SET is_default = false
    WHERE declaration_id = 'a2000000-0000-7000-8000-000000000008'$$,
    'T22 accepts a declaration without a default choice');

SET LOCAL ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('f2', 420), 'archive declarations');
SELECT pg_temp.new_model(pg_temp.u('f2', 422), 'archive properties', NULL);
RESET ROLE;
SELECT pg_temp.variable(pg_temp.u('f2', 421), pg_temp.u('f2', 420), 'flag', 'input',
    '{"value_kind_id":"boolean","storage_id":"boolean"}');
SELECT pg_temp.property(pg_temp.u('f2', 423), pg_temp.u('f2', 422), 'flag',
    '{"value_kind_id":"boolean","storage_id":"boolean"}');
SELECT lives_ok($$UPDATE resources SET archived_at = now() WHERE id = pg_temp.u('f2', 420);
    DO $check$ BEGIN
        IF NOT (SELECT archived FROM value_declarations WHERE id = pg_temp.u('f2', 421))
            OR NOT (SELECT archived FROM procedure_template_variables WHERE id = pg_temp.u('f2', 421)) THEN
            RAISE EXCEPTION 'template declaration archive did not cascade';
        END IF;
    END $check$; SET CONSTRAINTS ALL IMMEDIATE$$,
    'T420 archiving a template archives its declaration and variable');
SELECT lives_ok($$UPDATE resources SET archived_at = now() WHERE id = pg_temp.u('f2', 422);
    DO $check$ BEGIN
        IF NOT (SELECT archived FROM value_declarations WHERE id = pg_temp.u('f2', 423))
            OR NOT (SELECT archived FROM model_property_declarations WHERE id = pg_temp.u('f2', 423)) THEN
            RAISE EXCEPTION 'model declaration archive did not cascade';
        END IF;
    END $check$; SET CONSTRAINTS ALL IMMEDIATE$$,
    'T420 archiving a model archives its declaration and property');

GRANT EXECUTE ON FUNCTION pg_temp.act(TEXT), pg_temp.declare(JSONB), pg_temp.variable(UUID, UUID, TEXT, TEXT, JSONB) TO authenticated;
SET LOCAL ROLE authenticated;
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_template(pg_temp.u('f2', 418), 'model access');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f2', 418), 'ownable',
    '10000000-0000-7000-8000-000000000002', 'writer');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT throws_ok($$SELECT pg_temp.variable(pg_temp.u('f2', 424), pg_temp.u('f2', 418), 'hidden model', 'input',
    '{"namespace_id":"30000000-0000-7000-8000-000000000002","value_kind_id":"asset_model","storage_id":"asset_model",
      "asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
      "asset_model_id":"a1000000-0000-7000-8000-000000000002"}')$$,
    '42501', 'new row violates row-level security policy for table "value_declarations"',
    'T418 refuses a declaration naming an unreadable model');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000002', 'ownable',
    '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$SELECT pg_temp.variable(pg_temp.u('f2', 424), pg_temp.u('f2', 418), 'shared model', 'input',
    '{"namespace_id":"30000000-0000-7000-8000-000000000002","value_kind_id":"asset_model","storage_id":"asset_model",
      "asset_model_namespace_id":"30000000-0000-7000-8000-000000000001",
      "asset_model_id":"a1000000-0000-7000-8000-000000000002"}')$$,
    'T418 accepts a declaration naming a readable model');
SELECT throws_ok(format($$SELECT pg_temp.variable(pg_temp.u('f2', 425), pg_temp.u('f2', 418), 'hidden holder', 'input',
    '{"namespace_id":"30000000-0000-7000-8000-000000000002","value_kind_id":"asset","storage_id":"asset","role_id":"input","requires_asset":false,
      "asset_model_namespace_id":"30000000-0000-7000-8000-000000000001","asset_model_id":"a1000000-0000-7000-8000-000000000002",
      "%1$s_namespace_id":"30000000-0000-7000-8000-000000000001","%1$s_id":"b1000000-0000-7000-8000-000000000001"}')$$, holder),
    '42501', 'new row violates row-level security policy for table "value_declarations"',
    format('T418 refuses a declaration naming an unreadable %s', holder))
    FROM unnest(ARRAY['placed_into_declaration', 'retrieved_from_declaration']) holder;
SELECT lives_ok($$DO $check$ BEGIN
    IF (SELECT count(*) FROM value_declarations WHERE owner_id = 'a1000000-0000-7000-8000-000000000001') = 0
        OR (SELECT count(*) FROM model_property_declarations WHERE model_id = 'a1000000-0000-7000-8000-000000000001') = 0 THEN
        RAISE EXCEPTION 'ancestor property declarations are hidden';
    END IF;
END $check$;$$, 'T419 a model reader reads the property declarations of its ancestors');
SELECT lives_ok($$DO $check$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM value_declarations WHERE id = pg_temp.u('f2', 424))
        OR NOT EXISTS (SELECT 1 FROM procedure_template_variables WHERE id = pg_temp.u('f2', 424)) THEN
        RAISE EXCEPTION 'template variable is hidden';
    END IF;
END $check$;$$, 'T419 a template reader reads its variable and declaration');
SELECT lives_ok($$DO $check$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM value_declarations WHERE table_name_id = 'catalog_function_parameters')
        OR NOT EXISTS (SELECT 1 FROM catalog_function_parameters) THEN
        RAISE EXCEPTION 'catalog parameters are hidden';
    END IF;
END $check$;$$, 'T609 catalog parameter declarations are readable without an owner grant');
SELECT lives_ok($$DO $check$ BEGIN
    IF EXISTS (SELECT 1 FROM value_declarations WHERE owner_id = pg_temp.u('cb', 1))
        OR EXISTS (SELECT 1 FROM procedure_template_variables WHERE procedure_template_id = pg_temp.u('cb', 1)) THEN
        RAISE EXCEPTION 'unshared template declarations are visible';
    END IF;
END $check$;$$, 'T419 unshared templates reveal no variable declarations');
RESET ROLE;

SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET LOCAL ROLE authenticated;
SELECT pg_temp.new_procedure(pg_temp.u('f3', 419), pg_temp.u('cb', 1), 'planned', NULL, NULL);
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 419), 'ownable',
    '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$DO $check$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM procedures WHERE id = pg_temp.u('f3', 419))
        OR EXISTS (SELECT 1 FROM value_declarations WHERE owner_id = pg_temp.u('cb', 1))
        OR EXISTS (SELECT 1 FROM procedure_template_variables WHERE procedure_template_id = pg_temp.u('cb', 1)) THEN
        RAISE EXCEPTION 'run-only declaration visibility differs';
    END IF;
END $check$;$$, 'T419 a run-only reader reads no variable names, kinds or units');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('cb', 10), 'ownable',
    '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$DO $check$ BEGIN
    IF (SELECT count(*) FROM value_declarations WHERE id IN (pg_temp.u('b1', 1), pg_temp.u('b1', 31))) <> 2
        OR (SELECT count(*) FROM procedure_template_variables WHERE id IN (pg_temp.u('b1', 1), pg_temp.u('b1', 31))) <> 2 THEN
        RAISE EXCEPTION 'called template declarations are hidden';
    END IF;
END $check$;$$, 'T419 a template reader reads its declarations and those of a called template');

SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO organizations (namespace_id, id, created_by_id)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1), authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1), 'organization',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1));
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1), authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 2), 'project',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1), 'organization');
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind, created_by_id)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 3), 'ownable',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 2), 'project', authz.caller_id());
INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 3),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 2), 'asset_models', 'external model');
SELECT pg_temp.add_member(pg_temp.u('f3', 1), '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 1),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('f3', 3), 'ownable',
    '10000000-0000-7000-8000-000000000002', 'reader');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$SELECT pg_temp.variable(pg_temp.u('f3', 4), pg_temp.u('f2', 418), 'external model', 'input',
    jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000002', 'value_kind_id', 'asset_model', 'storage_id', 'asset_model',
      'asset_model_namespace_id', '30000000-0000-7000-8000-000000000001', 'asset_model_id', pg_temp.u('f3', 3),
      'asset_model_organization_namespace_id', '30000000-0000-7000-8000-000000000001', 'asset_model_organization_id', pg_temp.u('f3', 1)))$$,
    'T418 accepts a model shared by another organization');
RESET ROLE;

-- A choice property of the flask, and a property of the tall flask that the second user reads but does not write.
SELECT pg_temp.property(pg_temp.u('f4', 1), 'a1000000-0000-7000-8000-000000000001', 'finish', '{"value_kind_id": "choice", "storage_id": "text"}');
INSERT INTO declaration_choices (namespace_id, id, declaration_namespace_id, declaration_id, resource_namespace_id, resource_id,
    choice, position, is_default, organization_namespace_id, organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('f4', 2), '30000000-0000-7000-8000-000000000001', pg_temp.u('f4', 1),
    '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'matte', 1, true,
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.property(pg_temp.u('f4', 3), 'a1000000-0000-7000-8000-000000000002', 'neck height', '{"value_kind_id": "boolean", "storage_id": "boolean"}');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SET LOCAL ROLE authenticated;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT lives_ok($$DELETE FROM value_declarations WHERE id = pg_temp.u('f4', 3);
    DO $check$ BEGIN
        IF NOT EXISTS (SELECT 1 FROM value_declarations WHERE id = pg_temp.u('f4', 3)) THEN
            RAISE EXCEPTION 'a reader deleted a declaration';
        END IF;
    END $check$;$$,
    'T659 a caller who reads a model but does not write it deletes none of its declarations');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT lives_ok($$DELETE FROM value_declarations WHERE id = pg_temp.u('f2', 424);
    DO $check$ BEGIN
        IF EXISTS (SELECT 1 FROM procedure_template_variables WHERE id = pg_temp.u('f2', 424)) THEN
            RAISE EXCEPTION 'the variable outlived its declaration';
        END IF;
    END $check$; SET CONSTRAINTS ALL IMMEDIATE$$,
    'T659 a writer deletes a declaration of a draft template and its variable goes with it');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$DELETE FROM value_declarations WHERE id = pg_temp.u('f4', 1);
    DO $check$ BEGIN
        IF EXISTS (SELECT 1 FROM model_property_declarations WHERE id = pg_temp.u('f4', 1))
            OR EXISTS (SELECT 1 FROM declaration_choices WHERE id = pg_temp.u('f4', 2)) THEN
            RAISE EXCEPTION 'the property or its choice outlived its declaration';
        END IF;
    END $check$; SET CONSTRAINTS ALL IMMEDIATE$$,
    'T659 a writer deletes a declaration of a model and its property and choices go with it');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$DELETE FROM value_declarations WHERE id = pg_temp.u('b1', 1)$$, '23514',
    'procedure template cb000000-0000-7000-8000-000000000001 is not a draft, so its definition cannot change',
    'T659 refuses deleting a declaration of a published template');
SELECT throws_ok($$DELETE FROM procedure_template_variables WHERE id = pg_temp.u('b1', 31)$$, '42501',
    'permission denied for table procedure_template_variables', 'T659 a client deletes no variable row');
SELECT throws_ok($$DELETE FROM model_property_declarations WHERE id = 'a2000000-0000-7000-8000-000000000008'$$, '42501',
    'permission denied for table model_property_declarations', 'T659 a client deletes no property row');
SELECT throws_ok($$DELETE FROM declaration_choices WHERE id = 'a3000000-0000-7000-8000-000000000003'$$, '42501',
    'permission denied for table declaration_choices', 'T659 a client deletes no choice row');
RESET ROLE;

-- The walk of publication, each case changing one draft, publishing it and rolling both back.
SET CONSTRAINTS ALL DEFERRED;
-- Applies `change`, publishes `template` and raises `published`, so no case keeps what it wrote.
CREATE FUNCTION pg_temp.publication(change TEXT, template UUID) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  EXECUTE change;
  PERFORM pg_temp.publish(template);
  RAISE EXCEPTION 'published' USING ERRCODE = 'P0001';
END
$$;
CREATE FUNCTION pg_temp.reads(rule INTEGER, read_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_template_rule_reads SET name = read_name WHERE rule_id = pg_temp.u('c2', rule);
$$;
CREATE FUNCTION pg_temp.defaulted(variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.value_declarations SET default_float = 0 WHERE id = pg_temp.u('c1', variable);
$$;
CREATE FUNCTION pg_temp.nullable(variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.value_declarations SET nullable = true WHERE id = pg_temp.u('c1', variable);
$$;
CREATE FUNCTION pg_temp.mass(variable INTEGER, template UUID, variable_name TEXT, direction TEXT, may_be_null BOOLEAN DEFAULT false) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(pg_temp.u('c1', variable), template, variable_name, direction, jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float',
    'quantity_kind_id', 'mass', 'unit', 'mg', 'minimum_float', 0, 'maximum_float', 'Infinity', 'nullable', may_be_null));
$$;
CREATE FUNCTION pg_temp.samples(variable INTEGER, template UUID, variable_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(pg_temp.u('c1', variable), template, variable_name, 'input', '{"value_kind_id": "asset_collection", "storage_id": "asset_collection",
    "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001", "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input",
    "minimum_count": 1, "maximum_count": 8, "shortfall_fails": false}');
$$;
CREATE FUNCTION pg_temp.sample(variable INTEGER, template UUID, variable_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(pg_temp.u('c1', variable), template, variable_name, 'input', '{"value_kind_id": "asset", "storage_id": "asset",
    "asset_model_namespace_id": "30000000-0000-7000-8000-000000000001", "asset_model_id": "a1000000-0000-7000-8000-000000000001", "role_id": "input",
    "requires_asset": false}');
$$;
CREATE FUNCTION pg_temp.iterates(step INTEGER, variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_template_steps SET for_each_variable_namespace_id = namespace_id, for_each_variable_id = pg_temp.u('c1', variable)
    WHERE id = pg_temp.u('c3', step);
$$;
CREATE FUNCTION pg_temp.binds(step INTEGER, child UUID, child_variable UUID, variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.call_binding(gen_random_uuid(), pg_temp.u('c3', step), child, child_variable, pg_temp.u('c1', variable));
$$;
-- Computes `variable` by `function_id` over `arguments`, in order.
CREATE FUNCTION pg_temp.derives(variable INTEGER, template UUID, function_id TEXT, arguments INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_derived_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id,
      organization_id, catalog_function_id, result_kind_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('c1', variable), '30000000-0000-7000-8000-000000000001', template,
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', function_id, (SELECT result_kind_id FROM public.catalog_functions WHERE id = function_id));
  INSERT INTO public.procedure_template_derived_arguments (namespace_id, id, derived_variable_namespace_id, derived_variable_id, catalog_function_id, position, resource_namespace_id,
      resource_id, organization_namespace_id, organization_id, argument_variable_namespace_id, argument_variable_id)
    SELECT '30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('c1', variable), function_id, position,
      '30000000-0000-7000-8000-000000000001', template, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c1', argument)
    FROM unnest(arguments) WITH ORDINALITY AS listed (argument, position);
$$;
-- States the failure of `covered_step`, or of every step, by running `statement_step`, or by nothing.
CREATE FUNCTION pg_temp.failure(template UUID, covered_step INTEGER DEFAULT NULL, statement_step INTEGER DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_statements (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, step_namespace_id, step_id, case_id, action_id, statement_step_namespace_id, statement_step_id)
    VALUES ('30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', template, CASE WHEN covered_step IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END,
      pg_temp.u('c3', covered_step), 'failure', CASE WHEN statement_step IS NULL THEN 'nothing' ELSE 'step' END,
      CASE WHEN statement_step IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, pg_temp.u('c3', statement_step));
$$;
INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description, result_unit_rule_id, owner_namespace_id, owner_id) VALUES
  ('walk_mean', 'number', 'derived', 'Mean', 'Mean of the values of a loop.', 'any', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', pg_temp.u('c5', 1)),
  ('walk_sum', 'number', 'derived', 'Sum', 'Sum of two values.', 'any', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', pg_temp.u('c5', 2));
SELECT pg_temp.declare(jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', pg_temp.u('c5', parameter),
    'owner_namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'owner_id', pg_temp.u('c5', function), 'table_name_id', 'catalog_function_parameters',
    'value_kind_id', 'number', 'storage_id', 'float', 'minimum_float', '-Infinity', 'maximum_float', 'Infinity'))
  FROM (VALUES (11, 1), (21, 2), (22, 2)) declared (parameter, function);
INSERT INTO catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position, name, label, description, value_kind_id,
    unit_rule_id, ratio_scale, over_for_each)
  SELECT 'bc3cf2e2-768c-4af9-bf86-65f23378a212', pg_temp.u('c5', function), 'bc3cf2e2-768c-4af9-bf86-65f23378a212', pg_temp.u('c5', parameter), function_id, position,
    'value', 'Value', 'A value taken.', 'number', 'any', false, over_for_each
  FROM (VALUES (11, 1, 'walk_mean', 1, true), (21, 2, 'walk_sum', 1, false), (22, 2, 'walk_sum', 2, false))
    listed (parameter, function, function_id, position, over_for_each);

SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('c7', number), template_name)
  FROM (VALUES (1, 'walk'), (2, 'weigh loosely')) template (number, template_name);
RESET ROLE;
SELECT pg_temp.mass(20, pg_temp.u('c7', 2), 'mass', 'output', true);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.publish(pg_temp.u('c7', 2));
SET ROLE authenticated;
SELECT pg_temp.new_step(pg_temp.u('c3', number), pg_temp.u('c7', 1), CASE step_name WHEN 'loose' THEN pg_temp.u('c7', 2) ELSE pg_temp.u('cb', 1) END, step_name, number - 1)
  FROM (VALUES (1, 'weigh'), (2, 'branch'), (3, 'each'), (4, 'maybe'), (5, 'aside'), (6, 'dry'), (7, 'loose'), (8, 'read'), (9, 'report'), (10, 'repair'))
    step (number, step_name);
SELECT pg_temp.new_alternative(pg_temp.u('c3', 2), pg_temp.u('cb', 2), 1);
SELECT pg_temp.new_edge(pg_temp.u('c3', number), pg_temp.u('c3', number + 1)) FROM generate_series(1, 8) number;
RESET ROLE;
SELECT pg_temp.samples(1, pg_temp.u('c7', 1), 'samples'), pg_temp.samples(2, pg_temp.u('c7', 1), 'others');
SELECT pg_temp.mass(number, pg_temp.u('c7', 1), variable_name, direction)
  FROM (VALUES (3, 'mass', 'local'), (4, 'branch_value', 'local'), (5, 'each_value', 'local'), (6, 'maybe_value', 'local'), (7, 'aside_value', 'local'),
    (8, 'repair_value', 'local'), (9, 'dry_mass', 'local'), (10, 'mean_value', 'local'), (11, 'second_mass', 'input'), (12, 'total_mass', 'local'),
    (13, 'late_total', 'local'), (14, 'loose_value', 'local'), (15, 'recorded', 'output'), (16, 'nested_total', 'local')) variable (number, variable_name, direction);
SELECT pg_temp.derives(10, pg_temp.u('c7', 1), 'walk_mean', ARRAY[5]), pg_temp.derives(12, pg_temp.u('c7', 1), 'walk_sum', ARRAY[3, 11]),
  pg_temp.derives(13, pg_temp.u('c7', 1), 'walk_sum', ARRAY[3, 6]), pg_temp.derives(16, pg_temp.u('c7', 1), 'walk_sum', ARRAY[3, 12]);
UPDATE procedure_template_steps SET optional = id = pg_temp.u('c3', 4), blocking = id <> pg_temp.u('c3', 5), repeated = id = pg_temp.u('c3', 6)
  WHERE parent_template_id = pg_temp.u('c7', 1);
SELECT pg_temp.iterates(number, CASE number WHEN 9 THEN 2 ELSE 1 END) FROM unnest(ARRAY[2, 3, 6, 8, 9, 10]) number;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.binds(number, pg_temp.u('cb', 1), pg_temp.u('b1', 1), CASE number WHEN 9 THEN 2 ELSE 1 END) FROM unnest(ARRAY[2, 3, 6, 8, 9, 10]) number;
SELECT pg_temp.binds(2, pg_temp.u('cb', 2), pg_temp.u('b1', 11), 1);
SELECT pg_temp.binds(step, pg_temp.u('cb', 1), pg_temp.u('b1', 2), variable)
  FROM (VALUES (1, 3), (2, 4), (3, 5), (4, 6), (5, 7), (10, 8), (6, 9)) written (step, variable);
SELECT pg_temp.binds(7, pg_temp.u('c7', 2), pg_temp.u('c1', 20), 14);
SELECT pg_temp.rule(pg_temp.u('c2', number), pg_temp.u('c7', 1), read_name || ' > 1', ARRAY[read_name])
  FROM (VALUES (1, 'mass'), (2, 'mass'), (3, 'dry_mass'), (4, 'mass')) rule (number, read_name);
UPDATE procedure_template_steps SET failure_rule_namespace_id = namespace_id, failure_rule_id = pg_temp.u('c2', CASE id WHEN pg_temp.u('c3', 8) THEN 1 ELSE 2 END)
  WHERE id IN (pg_temp.u('c3', 8), pg_temp.u('c3', 9));
UPDATE procedure_template_steps SET decision_rule_namespace_id = namespace_id, decision_rule_id = pg_temp.u('c2', 3) WHERE id = pg_temp.u('c3', 6);
SELECT pg_temp.alternative_rule(pg_temp.u('c3', 2), 0, pg_temp.u('c2', 4));
SELECT pg_temp.failure(pg_temp.u('c7', 1)), pg_temp.failure(pg_temp.u('c7', 1), 3, 10);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok(format('DELETE FROM procedure_template_call_bindings WHERE child_variable_id = %1$L AND step_id = %2$L;
    SELECT pg_temp.call_binding(gen_random_uuid(), %2$L, %3$L, %1$L, %4$L, true)', child_variable, pg_temp.u('c3', step), child, pg_temp.u('c1', variable)), '23514',
    'binding misstates whether its output may end without a value', description)
  FROM (VALUES (pg_temp.u('c1', 20), 7, pg_temp.u('c7', 2), 14, 'V1h refuses a binding silent on a nullable output of a callee'),
    (pg_temp.u('b1', 2), 1, pg_temp.u('cb', 1), 3, 'V1h refuses a binding calling an output that always has a value empty'))
    misstated (child_variable, step, child, variable, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 1)), 'P0001', 'published', description)
  FROM (VALUES
    ('SELECT 1', 'T88 T93 T434 T643 publishes rules reading what required steps write, and derived values no rule reads'),
    ('SELECT pg_temp.reads(1, ''maybe_value''), pg_temp.defaulted(6)', 'T77 T81 a default covers a skipped optional step'),
    ('SELECT pg_temp.reads(1, ''maybe_value''), pg_temp.nullable(6)', 'T78 T81 a nullable type covers a skipped optional step'),
    ('SELECT pg_temp.reads(1, ''branch_value''), pg_temp.defaulted(4)', 'T79 a default covers a branch that omits the variable'),
    ('SELECT pg_temp.binds(2, pg_temp.u(''cb'', 2), pg_temp.u(''b1'', 12), 4); SELECT pg_temp.reads(1, ''branch_value'')', 'T79 every branch binds the variable'),
    ('SELECT pg_temp.reads(1, ''each_value'')', 'T80 a later step of the same loop reads the value of its own sample'),
    ('SELECT pg_temp.reads(2, ''each_value''), pg_temp.defaulted(5)', 'T80 a default covers an empty loop'),
    ('SELECT pg_temp.reads(1, ''mean_value''), pg_temp.defaulted(10)', 'T644 a defaulted derived value over a loop is read after it'),
    ('SELECT pg_temp.reads(1, ''mean_value''), pg_temp.nullable(10)', 'T644 a nullable derived value over a loop is read after it'),
    ('SELECT pg_temp.reads(1, ''aside_value''), pg_temp.defaulted(7)', 'T432 a default covers a non-blocking step'),
    ('SELECT pg_temp.reads(1, ''repair_value''), pg_temp.nullable(8)', 'T433 a nullable type covers a statement step'),
    ('SELECT pg_temp.reads(1, ''loose_value''), pg_temp.nullable(14)', 'V1h a nullable type covers a nullable output of a callee'),
    ('SELECT pg_temp.reads(1, ''total_mass'')', 'T643 a derived value over written and not nullable arguments is read'),
    ('SELECT pg_temp.reads(1, ''total_mass''), pg_temp.nullable(11), pg_temp.nullable(12)', 'T643 a nullable derived value takes a nullable argument'),
    ('SELECT pg_temp.reads(1, ''total_mass''), pg_temp.nullable(11), pg_temp.defaulted(12)', 'T643 a defaulted derived value takes a nullable argument'),
    ('SELECT pg_temp.reads(1, ''total_mass''), pg_temp.nullable(11), pg_temp.defaulted(11)', 'T643 a default gives a nullable argument its value'),
    ('UPDATE procedure_template_steps SET optional = true, blocking = false WHERE id = pg_temp.u(''c3'', 6)',
      'a decision rule reads what its own optional step wrote'),
    ('SELECT pg_temp.mass(17, pg_temp.u(''c7'', 1), ''result'', ''output''), pg_temp.defaulted(17); SELECT pg_temp.derives(17, pg_temp.u(''c7'', 1), ''walk_mean'', ARRAY[5])',
      'T82 T644 a default covers a derived output over a loop')) accepted (change, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 1)), '23514',
    CASE WHEN rule IS NULL THEN 'procedure template walk leaves output ' || read_name || ' unwritten on the path ' || path || '. Give ' || read_name
        || ' a default or a nullable type' || CASE WHEN derived THEN '.' ELSE ', or bind it on that path.' END
      ELSE rule || ' of procedure template walk reads ' || read_name || ', which no step writes on the path ' || path || '. Give ' || read_name
        || ' a default or a nullable type, ' || CASE WHEN derived THEN '' ELSE 'bind it on that path, ' END || 'or move the rule.' END, description)
  FROM (VALUES
    ('SELECT pg_temp.reads(1, ''branch_value'')', 'Failure rule of step read', 'branch_value', false, 'that takes branch 1 of step branch',
      'T77 T78 T79 refuses a read a branch leaves unwritten'),
    ('SELECT pg_temp.reads(2, ''each_value'')', 'Failure rule of step report', 'each_value', false, 'where the for each of step each is empty',
      'T80 refuses a read outside the loop of the value of a sample'),
    ('SELECT pg_temp.reads(1, ''mean_value''), pg_temp.defaulted(5)', 'Failure rule of step read', 'mean_value', true, 'where the for each of step each is empty',
      'T644 refuses a read of a derived value over a loop though its argument holds a default'),
    ('SELECT pg_temp.reads(1, ''maybe_value'')', 'Failure rule of step read', 'maybe_value', false, 'that skips optional step maybe',
      'T81 refuses a read of what an optional step writes'),
    ('SELECT pg_temp.reads(1, ''aside_value'')', 'Failure rule of step read', 'aside_value', false, 'that leaves non-blocking step aside open',
      'T432 refuses a read of what a non-blocking step writes'),
    ('SELECT pg_temp.reads(1, ''repair_value'')', 'Failure rule of step read', 'repair_value', false, 'that never meets the case of statement step repair',
      'T433 refuses a read of what a statement step writes'),
    ('SELECT pg_temp.reads(1, ''loose_value'')', 'Failure rule of step read', 'loose_value', false, 'where output mass of step loose has no value',
      'V1h refuses a read of a nullable output of a callee'),
    ('SELECT pg_temp.reads(1, ''recorded'')', 'Failure rule of step read', 'recorded', false, 'from the start of the template',
      'T77 refuses a read of an output the run records'),
    ('DELETE FROM procedure_template_step_edges WHERE predecessor_step_id = pg_temp.u(''c3'', 7)', 'Failure rule of step read', 'mass', false,
      'that reaches the rule before step weigh', 'T93 refuses a read no edge orders after its write'),
    ('SELECT pg_temp.reads(4, ''maybe_value'')', 'Condition of branch 0 of step branch', 'maybe_value', false, 'that reaches the rule before step maybe',
      'T93 refuses a condition reading what a later step writes'),
    ('SELECT pg_temp.reads(3, ''maybe_value'')', 'Decision rule of step dry', 'maybe_value', false, 'that skips optional step maybe',
      'T81 refuses a decision rule reading what an optional step writes'),
    ('SELECT pg_temp.reads(1, ''total_mass''), pg_temp.nullable(11)', 'Failure rule of step read', 'total_mass', true,
      'where its argument second_mass has no value', 'T643 refuses a read of a derived value over a nullable argument'),
    ('SELECT pg_temp.reads(1, ''nested_total''), pg_temp.nullable(11)', 'Failure rule of step read', 'nested_total', true,
      'where its argument second_mass has no value', 'T643 refuses a nullable argument below another derived value'),
    ('SELECT pg_temp.reads(1, ''late_total'')', 'Failure rule of step read', 'late_total', true, 'that skips optional step maybe',
      'T643 refuses a read of a derived value over an unwritten argument'),
    ('SELECT pg_temp.mass(17, pg_temp.u(''c7'', 1), ''result'', ''output''); UPDATE procedure_template_call_bindings SET parent_variable_id = pg_temp.u(''c1'', 17) WHERE parent_variable_id = pg_temp.u(''c1'', 6)',
      NULL, 'result', false, 'that skips optional step maybe', 'T82 refuses an output an optional step writes'),
    ('SELECT pg_temp.mass(17, pg_temp.u(''c7'', 1), ''result'', ''output''); UPDATE procedure_template_call_bindings SET parent_variable_id = pg_temp.u(''c1'', 17) WHERE parent_variable_id = pg_temp.u(''c1'', 5)',
      NULL, 'result', false, 'where the for each of step each is empty', 'T82 refuses an output a loop writes'),
    ('SELECT pg_temp.mass(17, pg_temp.u(''c7'', 1), ''result'', ''output''); SELECT pg_temp.derives(17, pg_temp.u(''c7'', 1), ''walk_sum'', ARRAY[3, 11]), pg_temp.nullable(11)',
      NULL, 'result', true, 'where its argument second_mass has no value', 'T643 refuses a derived output over a nullable argument'))
    refused (change, rule, read_name, derived, path, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 1)), '23514',
    'procedure template walk leaves the failure case of step ' || step_name || ' unstated', description)
  FROM (VALUES ('DELETE FROM procedure_template_statements WHERE procedure_template_id = pg_temp.u(''c7'', 1)', 'branch',
      'T88 refuses a step over a collection without a failure statement'),
    ('DELETE FROM procedure_template_statements WHERE procedure_template_id = pg_temp.u(''c7'', 1) AND step_id IS NULL; SELECT pg_temp.failure(pg_temp.u(''c7'', 1), number) FROM unnest(ARRAY[2, 6, 8, 9]) number',
      'repair', 'T88 refuses a statement step without a failure statement')) unstated (change, step_name, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', 'DELETE FROM procedure_template_statements WHERE procedure_template_id = pg_temp.u(''c7'', 1) AND step_id IS NULL;
    SELECT pg_temp.failure(pg_temp.u(''c7'', 1), number) FROM unnest(ARRAY[2, 6, 8, 9, 10]) number', pg_temp.u('c7', 1)), 'P0001', 'published',
  'T88 a statement of each step stands for the statement of the template');

-- A tube is split into pieces and each piece weighed, in one call and through a load.
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('c7', number), template_name)
  FROM (VALUES (10, 'weigh replicates'), (11, 'tubes'), (12, 'weigh batch'), (13, 'batches'), (14, 'weigh pieces'), (15, 'pieces of tubes')) template (number, template_name);
RESET ROLE;
SELECT pg_temp.samples(variable, pg_temp.u('c7', template), variable_name)
  FROM (VALUES (101, 10, 'pieces'), (110, 11, 'tubes'), (120, 12, 'batch'), (130, 13, 'tubes'), (141, 14, 'pieces'), (150, 15, 'tubes')) held (variable, template, variable_name);
SELECT pg_temp.sample(100, pg_temp.u('c7', 10), 'tube'), pg_temp.sample(140, pg_temp.u('c7', 14), 'tube');
SELECT pg_temp.mass(variable, pg_temp.u('c7', template), variable_name, direction, true)
  FROM (VALUES (102, 10, 'masses', 'output'), (103, 10, 'mean', 'output'), (111, 11, 'tube_mass', 'local'), (121, 12, 'masses', 'output'), (131, 13, 'tube_mass', 'local'),
    (142, 14, 'masses', 'output'), (151, 15, 'tube_mass', 'local')) held (variable, template, variable_name, direction);
SELECT pg_temp.derives(103, pg_temp.u('c7', 10), 'walk_mean', ARRAY[102]);
SELECT pg_temp.failure(pg_temp.u('c7', number)) FROM unnest(ARRAY[10, 11, 12, 13, 15]) number;
-- A step of `template` calling `child`, over the collection `collection` when named.
CREATE FUNCTION pg_temp.call(step INTEGER, template INTEGER, child UUID, step_name TEXT, collection INTEGER) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.new_step(pg_temp.u('c3', step), pg_temp.u('c7', template), child, step_name, 0);
  RESET ROLE;
  IF collection IS NOT NULL THEN PERFORM pg_temp.iterates(step, collection); END IF;
END
$$;
SELECT pg_temp.call(20, 10, pg_temp.u('cb', 1), 'weigh each piece', 101), pg_temp.call(22, 12, pg_temp.u('cb', 1), 'weigh each', 120);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.binds(20, pg_temp.u('cb', 1), pg_temp.u('b1', 1), 101), pg_temp.binds(20, pg_temp.u('cb', 1), pg_temp.u('b1', 2), 102),
  pg_temp.binds(22, pg_temp.u('cb', 1), pg_temp.u('b1', 1), 120), pg_temp.binds(22, pg_temp.u('cb', 1), pg_temp.u('b1', 2), 121);
SELECT pg_temp.publish(pg_temp.u('c7', 10)), pg_temp.publish(pg_temp.u('c7', 12));
SELECT pg_temp.call(24, 14, pg_temp.u('c7', 12), 'weigh the pieces', NULL);
SELECT pg_temp.binds(24, pg_temp.u('c7', 12), pg_temp.u('c1', 120), 141), pg_temp.binds(24, pg_temp.u('c7', 12), pg_temp.u('c1', 121), 142);
SELECT pg_temp.publish(pg_temp.u('c7', 14));
SELECT pg_temp.call(21, 11, pg_temp.u('c7', 10), 'weigh each tube', 110), pg_temp.call(23, 13, pg_temp.u('c7', 12), 'weigh a batch', 130),
  pg_temp.call(25, 15, pg_temp.u('c7', 14), 'weigh each tube', 150);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.binds(21, pg_temp.u('c7', 10), pg_temp.u('c1', 100), 110), pg_temp.binds(23, pg_temp.u('c7', 12), pg_temp.u('c1', 120), 130),
  pg_temp.binds(25, pg_temp.u('c7', 14), pg_temp.u('c1', 140), 150);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', format('SELECT pg_temp.binds(%s, pg_temp.u(''c7'', %s), pg_temp.u(''c1'', %s), %s)', step, child, output, variable),
    pg_temp.u('c7', template)), CASE message WHEN 'published' THEN 'P0001' ELSE '23514' END, message, description)
  FROM (VALUES
    (21, 10, 103, 111, 11, 'published', 'T653 the mean of the pieces of a tube leaves its run'),
    (23, 12, 121, 131, 13, 'published', 'T653 a load binds one mass per sample'),
    (21, 10, 102, 111, 11, 'procedure template tubes binds output masses of a callee of step weigh each tube, which holds one value per element of an inner for each',
      'T653 refuses one mass per piece of a tube'),
    (25, 14, 142, 151, 15, 'procedure template pieces of tubes binds output masses of a callee of step weigh each tube, which holds one value per element of an inner for each',
      'T653 refuses one mass per piece through a call below')) bound (step, child, output, variable, template, message, description);

-- A tube is cut in one call and its pieces are weighed by the next step.
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('c7', number), template_name) FROM (VALUES (16, 'cut'), (17, 'cut and weigh')) template (number, template_name);
RESET ROLE;
SELECT pg_temp.sample(160, pg_temp.u('c7', 16), 'tube'), pg_temp.sample(170, pg_temp.u('c7', 17), 'tube');
SELECT pg_temp.samples(161, pg_temp.u('c7', 16), 'pieces'), pg_temp.samples(171, pg_temp.u('c7', 17), 'pieces');
UPDATE procedure_template_variables SET direction_id = CASE id WHEN pg_temp.u('c1', 161) THEN 'output' ELSE 'local' END
  WHERE id IN (pg_temp.u('c1', 161), pg_temp.u('c1', 171));
SELECT pg_temp.failure(pg_temp.u('c7', 17)), pg_temp.publish(pg_temp.u('c7', 16));
SELECT pg_temp.call(26, 17, pg_temp.u('c7', 16), 'cut the tube', NULL), pg_temp.call(27, 17, pg_temp.u('cb', 1), 'weigh each piece', 171);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.binds(26, pg_temp.u('c7', 16), pg_temp.u('c1', 160), 170), pg_temp.binds(27, pg_temp.u('cb', 1), pg_temp.u('b1', 1), 171);
SELECT throws_ok($$SELECT pg_temp.publication('', pg_temp.u('c7', 17))$$, 'P0001', 'published', 'T685 a step iterates a collection its own run records');
SELECT throws_ok($$SELECT pg_temp.publication('SELECT pg_temp.binds(26, pg_temp.u(''c7'', 16), pg_temp.u(''c1'', 161), 171)', pg_temp.u('c7', 17))$$, '23514',
  'Step weigh each piece of procedure template cut and weigh iterates pieces, which an output of step cut the tube fills, so no run of the template records it',
  'T685 refuses iterating a collection that a callee fills');

-- Each template calls the one before it, the first calling a leaf.
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('c7', 20 + number), 'chain ' || number) FROM generate_series(1, 5) number;
RESET ROLE;
DO $$ BEGIN
  FOR number IN 1..5 LOOP
    PERFORM pg_temp.call(30 + number, 20 + number, CASE number WHEN 1 THEN pg_temp.u('cb', 1) ELSE pg_temp.u('c7', 19 + number) END, 'call', NULL);
    IF number < 5 THEN PERFORM pg_temp.publish(pg_temp.u('c7', 20 + number)); END IF;
  END LOOP;
END $$;
SELECT is((SELECT state_id FROM procedure_templates WHERE id = pg_temp.u('c7', 24)), 'published', 'T657 a chain of four calls is published');
SELECT throws_ok($$SELECT pg_temp.publish(pg_temp.u('c7', 25))$$, '23514',
  'Step call of procedure template chain 5 starts a chain of five calls, and a template calls at most four deep', 'T657 refuses a chain of five calls');

-- The origin of what a step passes on, judged at publication. The templates below weigh, treat and require, and each case drafts a parent calling them.
SET ROLE authenticated;
SELECT pg_temp.new_model(pg_temp.u('a1', 40), 'beaker', NULL);
SELECT pg_temp.new_asset(pg_temp.u('a5', 1), 'first flask', 'a1000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_asset(pg_temp.u('a5', 2), 'second flask', 'a1000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_template(pg_temp.u('c7', number), template_name)
  FROM (VALUES (30, 'weigh animal'), (33, 'weigh elsewhere'), (34, 'dose'), (35, 'dose by weight'), (36, 'weigh through a call'), (37, 'irradiate'), (38, 'dissect'),
    (39, 'store irradiated'), (40, 'harvest'), (44, 'trace'), (45, 'assay'), (46, 'incise'), (47, 'weigh perhaps'), (48, 'dose perhaps'), (49, 'keep'), (50, 'origin study')) template (number, template_name);
SELECT pg_temp.parameter(pg_temp.u('7c', number), pg_temp.u('c7', number)) FROM unnest(ARRAY[30, 33, 34, 37, 38, 39, 40, 44, 45, 46, 47, 48, 49]) number;
RESET ROLE;
-- An asset variable of the flask model, or of the model `model`.
CREATE FUNCTION pg_temp.flask(variable INTEGER, template INTEGER, variable_name TEXT, direction TEXT, role TEXT, model UUID DEFAULT 'a1000000-0000-7000-8000-000000000001')
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(pg_temp.u('c1', variable), pg_temp.u('c7', template), variable_name, direction, jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset',
    'asset_model_namespace_id', '30000000-0000-7000-8000-000000000001', 'asset_model_id', model, 'role_id', role, 'requires_asset', false));
$$;
-- Writes `template`, the version after the template numbered before it, whose output is named `output_name`.
CREATE FUNCTION pg_temp.next_weighing(template INTEGER, template_version INTEGER, output_name TEXT) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.create_ownable(pg_temp.u('c7', template));
  RESET ROLE;
  INSERT INTO public.procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name,
      version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('c7', template), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'weigh animal', template_version,
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', template - 1), template_version - 1, '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', 30),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', template));
  PERFORM pg_temp.parameter(pg_temp.u('7c', template), pg_temp.u('c7', template));
  PERFORM pg_temp.flask(10 * template, template, 'animal', 'input', 'input');
  PERFORM pg_temp.mass(10 * template + 2, pg_temp.u('c7', template), output_name, 'output');
  PERFORM pg_temp.publish(pg_temp.u('c7', template));
END
$$;
-- A step of `template` calling `callee` and binding each pair of a callee variable and a variable of the template, after the step before it when it `follows`.
CREATE FUNCTION pg_temp.runs(step INTEGER, template INTEGER, callee INTEGER, step_name TEXT, bound INTEGER[], follows BOOLEAN DEFAULT true) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  SET LOCAL ROLE authenticated;
  PERFORM pg_temp.new_step(pg_temp.u('c3', step), pg_temp.u('c7', template), pg_temp.u('c7', callee), step_name, step % 10);
  IF follows AND step % 10 > 0 THEN PERFORM pg_temp.new_edge(pg_temp.u('c3', step - 1), pg_temp.u('c3', step)); END IF;
  RESET ROLE;
  FOR pair IN 1..coalesce(array_length(bound, 1), 0) LOOP
    PERFORM pg_temp.iterates(step, bound[pair][2]) FROM public.value_declarations
      WHERE id = pg_temp.u('c1', bound[pair][2]) AND value_kind_id = 'asset_collection';
    PERFORM pg_temp.binds(step, pg_temp.u('c7', callee), pg_temp.u('c1', bound[pair][1]), bound[pair][2]);
  END LOOP;
END
$$;
-- Gives the first branch of `step` a condition, so another may follow it.
CREATE FUNCTION pg_temp.branches(step INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.new_rule(pg_temp.u('c2', step), pg_temp.u('c7', 50), 'iteration > 1');
  SELECT pg_temp.alternative_rule(pg_temp.u('c3', step), 0, pg_temp.u('c2', step));
$$;
-- Stores the fixed value `payload` of the declaration `declared` for a row of `owner_table` of `template`.
CREATE FUNCTION pg_temp.fixes(identifier UUID, template INTEGER, owner_table TEXT, declared UUID, payload JSONB) RETURNS VOID LANGUAGE sql AS $$
  SET CONSTRAINTS public.values_owner_row DEFERRED;
  INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id, table_name_id,
      declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, value_kind_id, storage_id, role_id, float_value, bound_asset_namespace_id, bound_asset_id, bound_asset_model_namespace_id, bound_asset_model_id)
    SELECT '30000000-0000-7000-8000-000000000001', identifier, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', template), owner_table::public.table_kind, declaration.owner_namespace_id, declaration.owner_id,
      declaration.namespace_id, declaration.id, declaration.value_kind_id, declaration.storage_id, declaration.role_id,
      (payload ->> 'number')::double precision, CASE WHEN payload ? 'asset' THEN '30000000-0000-7000-8000-000000000001'::uuid END, (payload ->> 'asset')::uuid,
      CASE WHEN payload ? 'model' THEN '30000000-0000-7000-8000-000000000001'::uuid END, (payload ->> 'model')::uuid
    FROM public.value_declarations declaration WHERE declaration.id = declared;
$$;
-- Passes the fixed value `payload` to the input `variable` of the callee of `step` of the study.
CREATE FUNCTION pg_temp.passes(step INTEGER, callee INTEGER, variable INTEGER, payload JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.fixes(pg_temp.u('ce', 1000 * step + variable), 50, 'procedure_template_argument_values', pg_temp.u('c1', variable), payload);
  INSERT INTO public.procedure_template_argument_values (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id,
      parent_template_id, step_namespace_id, step_id, child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('ce', 1000 * step + variable), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', 50), '30000000-0000-7000-8000-000000000001', pg_temp.u('c3', step),
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', callee), '30000000-0000-7000-8000-000000000001', pg_temp.u('c1', variable));
$$;
-- Narrows the requirement of `template` by `function_id` over the variable `origin` of the origin run and `requiring` or the fixed value `payload`, then publishes it.
CREATE FUNCTION pg_temp.narrowed(template INTEGER, function_id TEXT, origin INTEGER, requiring INTEGER, payload JSONB DEFAULT NULL) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO public.procedure_template_origin_conditions (namespace_id, id, organization_namespace_id, organization_id, requirement_namespace_id,
      requirement_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, catalog_function_id)
    SELECT namespace_id, pg_temp.u('c9', template), organization_namespace_id, organization_id, namespace_id, id, procedure_template_namespace_id, procedure_template_id,
      required_template_namespace_id, required_template_id, required_template_organization_namespace_id, required_template_organization_id, function_id
    FROM public.procedure_template_origin_requirements WHERE procedure_template_id = pg_temp.u('c7', template);
  INSERT INTO public.procedure_template_origin_condition_arguments (namespace_id, id, condition_namespace_id, condition_id, position, organization_namespace_id,
      organization_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
      required_template_organization_namespace_id, required_template_organization_id, origin_variable_namespace_id, origin_variable_id,
      requiring_variable_namespace_id, requiring_variable_id, fixed)
    SELECT namespace_id, gen_random_uuid(), namespace_id, id, argument.position, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, required_template_namespace_id, required_template_id, required_template_organization_namespace_id, required_template_organization_id,
      CASE WHEN argument.position = 1 THEN namespace_id END, CASE WHEN argument.position = 1 THEN pg_temp.u('c1', origin) END,
      CASE WHEN argument.position = 2 AND requiring IS NOT NULL THEN namespace_id END, CASE WHEN argument.position = 2 THEN pg_temp.u('c1', requiring) END,
      argument.position = 2 AND requiring IS NULL
    FROM public.procedure_template_origin_conditions, generate_series(1, 2) argument (position) WHERE id = pg_temp.u('c9', template);
  IF payload IS NOT NULL THEN
    PERFORM pg_temp.fixes(pg_temp.u('ce', template), template, 'procedure_template_origin_condition_values', parameter.id, payload)
      FROM public.catalog_function_parameters parameter WHERE (parameter.catalog_function_id, parameter.position) = (function_id, 2);
    INSERT INTO public.procedure_template_origin_condition_values (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
        procedure_template_id, condition_namespace_id, condition_id, catalog_function_id, position, declaration_owner_namespace_id, declaration_owner_id,
        declaration_namespace_id, declaration_id)
      SELECT stored.namespace_id, stored.id, stored.organization_namespace_id, stored.organization_id, stored.resource_namespace_id, stored.resource_id,
        stored.namespace_id, pg_temp.u('c9', template), function_id, 2, stored.declaration_owner_namespace_id, stored.declaration_owner_id,
        stored.declaration_namespace_id, stored.declaration_id
      FROM public.values stored WHERE stored.id = pg_temp.u('ce', template);
  END IF;
  PERFORM pg_temp.publish(pg_temp.u('c7', template));
END
$$;

-- The functions a template calls, each case changing the draft 60 and publishing it. Template 61 requires the reading of template 62.
SAVEPOINT function_calls;
INSERT INTO quantity_kinds (id, unit_symbol, ucum_code) VALUES ('dose_rate', '1/s', '/s');
SET ROLE authenticated;
SELECT pg_temp.new_template(pg_temp.u('c7', number), template_name) FROM (VALUES (60, 'compute'), (61, 'require reading'), (62, 'read temperature')) template (number, template_name);
SELECT pg_temp.parameter(pg_temp.u('7c', number), pg_temp.u('c7', number)) FROM unnest(ARRAY[60, 61, 62]) number;
RESET ROLE;
-- A nullable number of template 60, or of `template`, in `unit` and of the named kind `quantity`.
CREATE FUNCTION pg_temp.quantity(variable INTEGER, unit TEXT, quantity TEXT DEFAULT NULL, direction TEXT DEFAULT 'local', template INTEGER DEFAULT 60) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.variable(pg_temp.u('c1', variable), pg_temp.u('c7', template), 'quantity ' || variable, direction, jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float',
    'quantity_kind_id', quantity, 'unit', unit, 'minimum_float', '-Infinity', 'maximum_float', 'Infinity', 'nullable', true));
$$;
-- Holds template 60 to `function_id` over `arguments`, in order, a `NULL` among them being a fixed value.
CREATE FUNCTION pg_temp.constrains(function_id TEXT, arguments INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_constraints (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, catalog_function_id)
    VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 60), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', 60), function_id);
  INSERT INTO public.procedure_template_constraint_arguments (namespace_id, id, constraint_namespace_id, constraint_id, position, organization_namespace_id,
      organization_id, procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id, fixed)
    SELECT '30000000-0000-7000-8000-000000000001', gen_random_uuid(), '30000000-0000-7000-8000-000000000001', pg_temp.u('b9', 60), position, '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', pg_temp.u('c7', 60),
      CASE WHEN argument IS NOT NULL THEN '30000000-0000-7000-8000-000000000001'::uuid END, pg_temp.u('c1', argument), argument IS NULL
    FROM unnest(arguments) WITH ORDINALITY AS listed (argument, position);
$$;
CREATE FUNCTION pg_temp.computes(variable INTEGER, function_id TEXT, arguments INTEGER[]) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.derives(variable, pg_temp.u('c7', 60), function_id, arguments);
$$;
SELECT pg_temp.samples(600, pg_temp.u('c7', 60), 'tubes'), pg_temp.mass(601, pg_temp.u('c7', 60), 'tube mass', 'local', true), pg_temp.quantity(602, 'mg', 'mass'),
  pg_temp.quantity(603, 'g', 'mass'), pg_temp.quantity(604, 'Cel', 'temperature'), pg_temp.quantity(605, 'K', 'temperature'), pg_temp.quantity(606, 'mL', 'volume'),
  pg_temp.quantity(607, 'uL', 'volume'), pg_temp.quantity(608, '[degF]'), pg_temp.quantity(609, '[pH]'), pg_temp.quantity(610, '1'), pg_temp.quantity(611, 'cm', 'length'),
  pg_temp.quantity(612, 'mm', 'length'), pg_temp.quantity(613, 'cm2'), pg_temp.quantity(614, '/s', 'frequency'), pg_temp.quantity(615, '/s', 'dose_rate'),
  pg_temp.quantity(616, '/min', 'dose_rate'), pg_temp.quantity(617, 'g', 'mass'), pg_temp.quantity(618, 'mL', 'volume'), pg_temp.quantity(619, '/s', 'dose_rate'),
  pg_temp.quantity(620, 'K', 'temperature'), pg_temp.quantity(621, 'mg', 'mass', 'input'), pg_temp.sample(622, pg_temp.u('c7', 60), 'flask'),
  pg_temp.sample(623, pg_temp.u('c7', 60), 'other flask'),
  pg_temp.variable(pg_temp.u('c1', 624), pg_temp.u('c7', 60), 'is dry', 'local', '{"value_kind_id": "boolean", "storage_id": "boolean", "nullable": true}');
SELECT pg_temp.failure(pg_temp.u('c7', 60)), pg_temp.call(600, 60, pg_temp.u('cb', 1), 'weigh each', 600);
SELECT pg_temp.quantity(630, 'Cel', 'temperature', 'output', 62), pg_temp.quantity(631, 'K', 'temperature', 'input', 61), pg_temp.quantity(632, 'g', 'mass', 'input', 61);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.binds(600, pg_temp.u('cb', 1), pg_temp.u('b1', 1), 600), pg_temp.binds(600, pg_temp.u('cb', 1), pg_temp.u('b1', 2), 601);
SELECT pg_temp.publish(pg_temp.u('c7', 62));
SELECT pg_temp.requirement(pg_temp.u('b7', 61), pg_temp.u('c7', 61), pg_temp.u('c1', 631), pg_temp.u('c7', 62), pg_temp.u('c1', 630), 'required', '{"maximum_age": 86400}');
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 60)), 'P0001', 'published', description)
  FROM (VALUES
    ('SELECT pg_temp.constrains(''same_asset'', ARRAY[622, 623])', 'T325 T329 a constraint calls a boolean function over arguments of its kinds'),
    ('SELECT pg_temp.computes(617, ''mean_of'', ARRAY[601])', 'T326 T327 T330 T620 a local in g holds the mean of masses in mg a for each binds'),
    ('SELECT pg_temp.computes(617, ''sum'', ARRAY[603, 602])', 'T328 T472 a sum takes a mass in g and one in mg'),
    ('SELECT pg_temp.computes(613, ''product'', ARRAY[611, 612])', 'T472 the product of two lengths is an area'),
    ('SELECT pg_temp.constrains(''at_least'', ARRAY[604, 605])', 'T618 the bound of at_least in K beside a value in Cel'),
    ('SELECT pg_temp.constrains(''at_most'', ARRAY[604, 605])', 'T618 the bound of at_most in K beside a value in Cel'),
    ('SELECT pg_temp.constrains(''equals'', ARRAY[604, 605])', 'T618 the bound of equals in K beside a value in Cel'),
    ('SELECT pg_temp.constrains(''within_capacity'', ARRAY[606, 622])', 'T619 a capacity check takes a volume in mL'),
    ('SELECT pg_temp.computes(617, ''product'', ARRAY[603, 610])', 'T621 the product of a mass and a bare count is a mass'),
    ('SELECT pg_temp.computes(619, ''sum'', ARRAY[615, 616])', 'T622 a sum of two dose rates of one named kind'),
    ('SELECT pg_temp.computes(618, ''sum'', ARRAY[606, 607])', 'T640 a sum of a volume in mL and one in uL')) accepted (change, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 60)), '23514', message, description)
  FROM (VALUES
    ('SELECT pg_temp.constrains(''mean_of'', ARRAY[601])', 'function has incompatible result or use', 'T325 refuses a derived function as a constraint'),
    ('SELECT pg_temp.computes(624, ''at_least'', ARRAY[603, 602])', 'function has incompatible result or use', 'T326 refuses a constraint function as a derived value'),
    ('SELECT pg_temp.computes(624, ''sum'', ARRAY[603, 602])', 'function has incompatible result or use', 'T326 refuses a number computed into a boolean variable'),
    ('SELECT pg_temp.computes(621, ''sum'', ARRAY[603, 602])', 'derived variable cannot be an input', 'T327 refuses a derived input'),
    ('SELECT pg_temp.constrains(''same_asset'', ARRAY[622, 602])', 'function argument is incompatible', 'T329 refuses a number in place of an asset'),
    ('SELECT pg_temp.computes(617, ''sum'', ARRAY[603, 624])', 'function argument is incompatible', 'T329 refuses a boolean in place of a number'),
    ('SELECT pg_temp.computes(617, ''sum'', ARRAY[603])', 'function argument is incompatible', 'T328 refuses a call that leaves a parameter without an argument'),
    ('SELECT pg_temp.constrains(''same_asset'', ARRAY[622, 623, 622])', 'function argument is incompatible', 'T328 refuses a constraint with an argument its function does not declare'),
    ('SELECT pg_temp.computes(617, ''mean_of'', ARRAY[603])', 'aggregate argument is not a for each output', 'T330 refuses the mean of a variable no for each binds')) refused (change, message, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 60)), '23514', 'function argument units are incompatible', description)
  FROM (VALUES
    ('SELECT pg_temp.computes(617, ''sum'', ARRAY[603, 606])', 'T472 refuses the sum of a mass and a volume'),
    ('SELECT pg_temp.computes(618, ''sum'', ARRAY[603, 602])', 'T472 refuses a sum of masses declared as a volume'),
    ('SELECT pg_temp.constrains(''at_least'', ARRAY[604, 603])', 'T618 refuses a bound of at_least in g beside a value in Cel'),
    ('SELECT pg_temp.constrains(''at_most'', ARRAY[604, 603])', 'T618 refuses a bound of at_most in g beside a value in Cel'),
    ('SELECT pg_temp.constrains(''equals'', ARRAY[604, 603])', 'T618 refuses a bound of equals in g beside a value in Cel'),
    ('SELECT pg_temp.constrains(''within_capacity'', ARRAY[603, 622])', 'T619 refuses a mass as the volume of a capacity check'),
    ('SELECT pg_temp.computes(618, ''mean_of'', ARRAY[601])', 'T620 refuses a mean of masses declared in mL'),
    ('SELECT pg_temp.computes(617, ''product'', ARRAY[603, 604])', 'T621 refuses a product over a temperature in Cel'),
    ('SELECT pg_temp.computes(617, ''product'', ARRAY[603, 609])', 'T621 refuses a product over a pH'),
    ('SELECT pg_temp.computes(617, ''product'', ARRAY[611, 612])', 'T621 refuses a result in a unit that is not the product'),
    ('SELECT pg_temp.computes(619, ''sum'', ARRAY[615, 614])', 'T622 refuses the sum of a dose rate and a frequency'),
    ('SELECT pg_temp.computes(620, ''sum'', ARRAY[604, 605])', 'T640 refuses the sum of a temperature in Cel and a difference in K'),
    ('SELECT pg_temp.computes(620, ''sum'', ARRAY[605, 604])', 'T640 refuses the sum of a difference in K and a temperature in Cel'),
    ('SELECT pg_temp.computes(620, ''sum'', ARRAY[608, 608])', 'T640 refuses the sum of temperatures in degrees Fahrenheit'),
    ('SELECT pg_temp.computes(620, ''sum'', ARRAY[609, 609])', 'T640 refuses the sum of two pH values')) refused (change, description);
SELECT throws_ok($$SELECT pg_temp.computes(617, 'sum', ARRAY[603, 602, 602]); SET CONSTRAINTS ALL IMMEDIATE$$, '23503',
  'insert or update on table "procedure_template_derived_arguments" violates foreign key constraint "procedure_template_derived_arguments_position_fkey"',
  'T328 refuses an argument at a position its function does not declare');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.publication('SELECT pg_temp.narrowed(61, ''at_least'', 630, 632)', pg_temp.u('c7', 61))$$, '23514',
  'function argument units are incompatible', 'T623 refuses an origin condition comparing a temperature in Cel with a mass in g');
SELECT lives_ok($$SELECT pg_temp.narrowed(61, 'at_least', 630, 631)$$, 'T623 an origin condition compares a temperature in Cel with one in K');
ROLLBACK TO function_calls;
SELECT pg_temp.flask(variable, template, variable_name, direction, role)
  FROM (VALUES (300, 30, 'animal', 'input', 'input'), (301, 30, 'balance', 'input', 'instrument'), (331, 33, 'animal', 'input', 'input'), (341, 34, 'animal', 'input', 'input'), (370, 37, 'irradiated', 'input', 'input'),
    (371, 37, 'source', 'input', 'instrument'), (380, 38, 'sample', 'input', 'input'), (390, 39, 'sample', 'input', 'input'), (400, 40, 'tissue', 'output', 'produced'), (440, 44, 'sample', 'input', 'input'), (490, 49, 'sample', 'input', 'input'),
    (451, 45, 'balance', 'input', 'instrument'), (460, 46, 'sample', 'input', 'input'), (461, 46, 'source', 'input', 'instrument'),
    (501, 50, 'sample', 'input', 'input'), (502, 50, 'tissue', 'local', 'produced'), (503, 50, 'source', 'input', 'instrument'), (504, 50, 'other_source', 'input', 'instrument'))
    held (variable, template, variable_name, direction, role);
SELECT pg_temp.flask(505, 50, 'tall_source', 'input', 'instrument', 'a1000000-0000-7000-8000-000000000002');
SELECT pg_temp.samples(506, pg_temp.u('c7', 50), 'samples');
SELECT pg_temp.mass(variable, pg_temp.u('c7', template), variable_name, direction)
  FROM (VALUES (302, 30, 'mass', 'output'), (330, 33, 'mass', 'output'), (340, 34, 'weight', 'input'), (350, 35, 'animal_weight', 'input'), (360, 36, 'passed_mass', 'output'),
    (450, 45, 'weight', 'input'), (480, 48, 'weight', 'input'), (510, 50, 'mass', 'local'), (511, 50, 'given_mass', 'input'), (512, 50, 'double_mass', 'local'), (513, 50, 'typed_mass', 'local'))
    held (variable, template, variable_name, direction);
SELECT pg_temp.mass(470, pg_temp.u('c7', 47), 'mass', 'output', true);
SELECT pg_temp.derives(512, pg_temp.u('c7', 50), 'walk_sum', ARRAY[510, 511]);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.requirement(pg_temp.u('c8', template), pg_temp.u('c7', template), pg_temp.u('c1', input), pg_temp.u('c7', required_template), pg_temp.u('c1', required), presence, details)
  FROM (VALUES (34, 340, 30, 302, 'required', '{}'::jsonb), (45, 450, 30, 302, 'required', '{}'), (48, 480, 47, 470, 'required', '{}'), (38, 380, 37, 370, 'forbidden', '{}'),
    (39, 390, 37, 370, 'required', '{}'), (49, 490, 37, 370, 'required', '{}'), (44, 440, 37, 370, 'required', '{"through_sources": true}'), (46, 460, 37, 370, 'forbidden', '{}'))
    asked (template, input, required_template, required, presence, details);
SELECT pg_temp.publish(pg_temp.u('c7', number)) FROM unnest(ARRAY[30, 33, 34, 37, 38, 39, 40, 44, 47, 48]) number;
SELECT pg_temp.runs(70, 35, 34, 'dose', ARRAY[[340, 350]]), pg_temp.runs(80, 36, 30, 'weigh', ARRAY[[302, 360]]);
SELECT pg_temp.publish(pg_temp.u('c7', number)) FROM unnest(ARRAY[35, 36]) number;
SELECT pg_temp.next_weighing(31, 2, 'mass');
SELECT pg_temp.next_weighing(32, 3, 'animal mass');
SELECT pg_temp.failure(pg_temp.u('c7', 50));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 50)), 'P0001', 'published', description)
  FROM (VALUES
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]])', 'T353 T355 T356 T375 the required output reaches the input'),
    ('SELECT pg_temp.runs(60, 50, 31, ''weigh'', ARRAY[[312, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]])', 'T351 the same output of a new version meets the requirement'),
    ('SELECT pg_temp.runs(60, 50, 36, ''weigh'', ARRAY[[360, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]])', 'T353 the required output reaches the input through a call'),
    ('SELECT pg_temp.runs(60, 50, 36, ''weigh'', ARRAY[[360, 510]]), pg_temp.runs(61, 50, 35, ''dose'', ARRAY[[350, 510]])', 'T352 an inherited requirement is met through calls on both sides'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[300, 506], [302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[341, 506], [340, 510]]); SELECT pg_temp.branches(60), pg_temp.new_alternative(pg_temp.u(''c3'', 60), pg_temp.u(''c7'', 31), 1), pg_temp.binds(60, pg_temp.u(''c7'', 31), pg_temp.u(''c1'', 310), 506), pg_temp.binds(60, pg_temp.u(''c7'', 31), pg_temp.u(''c1'', 312), 510)',
      'T354 every branch supplies the required output'),
    ('SELECT pg_temp.runs(60, 50, 34, ''dose'', ARRAY[[340, 511]])', 'T352 an input of the parent takes the requirement on'),
    ('SELECT pg_temp.runs(60, 50, 34, ''dose'', ARRAY[[340, 513]])', 'Q10 a value the run records is judged on the run'),
    ('SELECT pg_temp.runs(60, 50, 40, ''harvest'', ARRAY[[400, 502]]), pg_temp.runs(61, 50, 38, ''dissect'', ARRAY[[380, 502]])', 'T369 a new asset has no forbidden treatment'),
    ('SELECT pg_temp.runs(60, 50, 38, ''dissect'', ARRAY[[380, 501]]), pg_temp.runs(61, 50, 37, ''irradiate'', ARRAY[[370, 501]])', 'T369 a treatment after the requiring step is no history'),
    ('SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501]]), pg_temp.runs(61, 50, 38, ''dissect'', ARRAY[[380, 501]], false)', 'T369 a treatment no edge orders is judged on the run'),
    ('SELECT pg_temp.runs(60, 50, 40, ''harvest'', ARRAY[[400, 502]]), pg_temp.runs(61, 50, 37, ''irradiate'', ARRAY[[370, 502]]), pg_temp.runs(62, 50, 39, ''store'', ARRAY[[390, 502]])',
      'T353 an asset a step held in the required variable meets the requirement'),
    ('SELECT pg_temp.runs(60, 50, 39, ''store'', ARRAY[[390, 501]])', 'T352 an asset entering through the parent is judged on the run'),
    ('SELECT pg_temp.runs(60, 50, 39, ''store'', NULL); SELECT pg_temp.passes(60, 39, 390, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}'')',
      'T355 a fixed asset is judged on its history'),
    ('SELECT pg_temp.narrowed(49, ''is_asset'', 371, NULL, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 37, ''first'', ARRAY[[370, 501]]), pg_temp.runs(61, 50, 37, ''second'', ARRAY[[370, 501]]), pg_temp.runs(62, 50, 49, ''keep'', ARRAY[[490, 501]]); SELECT pg_temp.passes(60, 37, 371, ''{"asset": "a5000000-0000-7000-8000-000000000002", "model": "a1000000-0000-7000-8000-000000000001"}''), pg_temp.passes(61, 37, 371, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}'')',
      'T360 the last step that held an asset meets the condition an earlier one does not'),
    ('SELECT pg_temp.runs(60, 50, 40, ''harvest'', ARRAY[[400, 502]]), pg_temp.runs(61, 50, 44, ''trace'', ARRAY[[440, 502]])', 'T353 a requirement reading the sources of a new asset is judged on the run'),
    ('SELECT pg_temp.narrowed(46, ''same_asset'', 371, 461); SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501], [371, 503]]), pg_temp.runs(61, 50, 46, ''incise'', ARRAY[[460, 501], [461, 504]])',
      'T358 Q10 two asset variables may name one asset, which the run judges'),
    ('SELECT pg_temp.narrowed(46, ''descends_from'', 371, NULL, ''{"model": "a1000000-0000-7000-8000-000000000002"}''); SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501], [371, 503]]), pg_temp.runs(61, 50, 46, ''incise'', ARRAY[[460, 501]])',
      'T359 a model above the fixed one is judged on the run'),
    ('SELECT pg_temp.narrowed(45, ''descends_from'', 301, NULL, ''{"model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510], [301, 505]]), pg_temp.runs(61, 50, 45, ''assay'', ARRAY[[450, 510]])',
      'T359 a model below the fixed one meets the condition'),
    ('SELECT pg_temp.narrowed(45, ''is_asset'', 301, NULL, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 45, ''assay'', ARRAY[[450, 510]]); SELECT pg_temp.passes(60, 30, 301, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}'')',
      'T360 the fixed instrument meets the condition'),
    ('SELECT pg_temp.narrowed(45, ''is_asset'', 301, NULL, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510], [301, 503]]), pg_temp.runs(61, 50, 45, ''assay'', ARRAY[[450, 510]])',
      'T360 an instrument chosen on the run is judged there')) accepted (change, description);
SELECT throws_ok(format('SELECT pg_temp.publication(%L, %L)', change, pg_temp.u('c7', 50)), '23514',
    'Step ' || step_name || ' of procedure template origin study cannot meet the origin requirement of input ' || input_name || ', since ' || cause, description)
  FROM (VALUES
    ('SELECT pg_temp.runs(60, 50, 32, ''weigh'', ARRAY[[322, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]])', 'dose', 'weight',
      'output animal mass of step weigh writes it', 'T351 refuses the output a later version renamed'),
    ('SELECT pg_temp.runs(60, 50, 33, ''weigh'', ARRAY[[330, 510]]), pg_temp.runs(61, 50, 35, ''dose'', ARRAY[[350, 510]])', 'dose', 'animal_weight',
      'output mass of step weigh writes it', 'T352 refuses another producer for an inherited requirement'),
    ('SELECT pg_temp.runs(60, 50, 33, ''weigh'', ARRAY[[330, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]])', 'dose', 'weight',
      'output mass of step weigh writes it', 'T353 refuses a known different producer'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[300, 506], [302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[341, 506], [340, 510]]); SELECT pg_temp.branches(60), pg_temp.new_alternative(pg_temp.u(''c3'', 60), pg_temp.u(''c7'', 33), 1), pg_temp.binds(60, pg_temp.u(''c7'', 33), pg_temp.u(''c1'', 331), 506), pg_temp.binds(60, pg_temp.u(''c7'', 33), pg_temp.u(''c1'', 330), 510)',
      'dose', 'weight', 'output mass of step weigh writes it', 'T354 refuses a branch with another producer'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]]); SELECT pg_temp.defaulted(510); UPDATE procedure_template_steps SET optional = true WHERE id = pg_temp.u(''c3'', 60)',
      'dose', 'weight', 'mass takes its default on the path that skips optional step weigh', 'T354 refuses the default of a skipped step'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]]); SELECT pg_temp.defaulted(510); UPDATE procedure_template_steps SET blocking = false WHERE id = pg_temp.u(''c3'', 60)',
      'dose', 'weight', 'mass takes its default on the path that leaves non-blocking step weigh open', 'T354 refuses the default beside an open step'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]], false); SELECT pg_temp.defaulted(510)',
      'dose', 'weight', 'mass takes its default on the path that reaches the step before step weigh', 'T354 refuses the default of a step no edge orders before'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[300, 506], [302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[341, 506], [340, 510]]); SELECT pg_temp.defaulted(510), pg_temp.branches(60), pg_temp.new_alternative(pg_temp.u(''c3'', 60), pg_temp.u(''c7'', 37), 1), pg_temp.binds(60, pg_temp.u(''c7'', 37), pg_temp.u(''c1'', 370), 506)',
      'dose', 'weight', 'mass takes its default on the path that takes branch 1 of step weigh', 'T354 refuses the default of a branch leaving the variable unbound'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[300, 506], [302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]]); SELECT pg_temp.defaulted(510)',
      'dose', 'weight', 'mass takes its default on the path where the for each of step weigh is empty', 'T354 refuses the default of an empty loop'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 510]], false); SELECT pg_temp.defaulted(510), pg_temp.failure(pg_temp.u(''c7'', 50), 61, 60)',
      'dose', 'weight', 'mass takes its default on the path that never meets the case of statement step weigh', 'T354 refuses the default where no statement step runs'),
    ('SELECT pg_temp.runs(60, 50, 47, ''weigh'', ARRAY[[470, 510]]), pg_temp.runs(61, 50, 48, ''dose'', ARRAY[[480, 510]]); SELECT pg_temp.defaulted(510)',
      'dose', 'weight', 'mass takes its default on the path where output mass of step weigh has no value', 'T354 refuses the default of an empty output'),
    ('SELECT pg_temp.narrowed(49, ''is_asset'', 371, NULL, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 37, ''first'', ARRAY[[370, 501]]), pg_temp.runs(61, 50, 37, ''second'', ARRAY[[370, 501]]), pg_temp.runs(62, 50, 49, ''keep'', ARRAY[[490, 501]]); SELECT pg_temp.passes(60, 37, 371, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''), pg_temp.passes(61, 37, 371, ''{"asset": "a5000000-0000-7000-8000-000000000002", "model": "a1000000-0000-7000-8000-000000000001"}'')',
      'keep', 'sample', 'condition is_asset cannot hold', 'T360 judges an asset on the last step that held it'),
    ('SELECT pg_temp.runs(60, 50, 34, ''dose'', NULL); SELECT pg_temp.passes(60, 34, 340, ''{"number": 5}'')', 'dose', 'weight', 'the step passes a fixed value',
      'T355 refuses a constant'),
    ('SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 34, ''dose'', ARRAY[[340, 512]])', 'dose', 'weight', 'double_mass is derived',
      'T356 refuses a derived value'),
    ('SELECT pg_temp.runs(60, 50, 40, ''harvest'', ARRAY[[400, 502]]), pg_temp.runs(61, 50, 39, ''store'', ARRAY[[390, 502]])', 'store', 'sample',
      'output tissue of step harvest writes it', 'T353 refuses a new asset no step held in the required variable'),
    ('SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501]]), pg_temp.runs(61, 50, 38, ''dissect'', ARRAY[[380, 501]])', 'dissect', 'sample',
      'step irradiate holds the asset in irradiated', 'T369 refuses a forbidden treatment'),
    ('SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501]]), pg_temp.runs(61, 50, 30, ''weigh'', NULL), pg_temp.runs(62, 50, 38, ''dissect'', ARRAY[[380, 501]]); UPDATE procedure_template_steps SET optional = true WHERE id = pg_temp.u(''c3'', 60)',
      'dissect', 'sample', 'step irradiate holds the asset in irradiated', 'T369 refuses an optional forbidden treatment further back'),
    ('SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 506]]), pg_temp.runs(61, 50, 38, ''dissect'', ARRAY[[380, 506]])', 'dissect', 'sample',
      'step irradiate holds the asset in irradiated', 'T369 refuses a forbidden treatment of each sample of a collection'),
    ('SELECT pg_temp.narrowed(46, ''same_asset'', 371, 461); SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501], [371, 503]]), pg_temp.runs(61, 50, 46, ''incise'', ARRAY[[460, 501], [461, 503]])',
      'incise', 'sample', 'step irradiate holds the asset in irradiated', 'T358 one asset variable of the parent fixes the same asset'),
    ('SELECT pg_temp.narrowed(46, ''same_asset'', 370, 460); SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 506]]), pg_temp.runs(61, 50, 46, ''incise'', ARRAY[[460, 506]])',
      'incise', 'sample', 'step irradiate holds the asset in irradiated', 'T358 one collection iterated by both steps fixes the same asset'),
    ('SELECT pg_temp.narrowed(46, ''descends_from'', 371, NULL, ''{"model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 37, ''irradiate'', ARRAY[[370, 501], [371, 505]]), pg_temp.runs(61, 50, 46, ''incise'', ARRAY[[460, 501]])',
      'incise', 'sample', 'step irradiate holds the asset in irradiated', 'T359 a model below the fixed one is known to descend from it'),
    ('SELECT pg_temp.narrowed(45, ''descends_from'', 301, NULL, ''{"model": "a1000000-0000-7000-8000-000000000040"}''); SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510], [301, 503]]), pg_temp.runs(61, 50, 45, ''assay'', ARRAY[[450, 510]])',
      'assay', 'weight', 'condition descends_from cannot hold', 'T359 refuses a disjoint model'),
    ('SELECT pg_temp.narrowed(45, ''is_asset'', 301, NULL, ''{"asset": "a5000000-0000-7000-8000-000000000001", "model": "a1000000-0000-7000-8000-000000000001"}''); SELECT pg_temp.runs(60, 50, 30, ''weigh'', ARRAY[[302, 510]]), pg_temp.runs(61, 50, 45, ''assay'', ARRAY[[450, 510]]); SELECT pg_temp.passes(60, 30, 301, ''{"asset": "a5000000-0000-7000-8000-000000000002", "model": "a1000000-0000-7000-8000-000000000001"}'')',
      'assay', 'weight', 'condition is_asset cannot hold', 'T360 refuses another fixed instrument')) refused (change, step_name, input_name, cause, description);

-- Every part of a published definition stays as published, for a client that may write its drafts.
SET ROLE authenticated;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT throws_ok(format('DELETE FROM %I WHERE %I = pg_temp.u(''cb'', 10)', relation, owner), '23514',
    'procedure template cb000000-0000-7000-8000-000000000010 is not a draft, so its definition cannot change', 'T90 T612 refuses deleting from ' || relation || ' once published')
  FROM (VALUES ('value_declarations', 'owner_id'), ('procedure_template_step_alternatives', 'parent_template_id'), ('procedure_template_call_bindings', 'parent_template_id'),
    ('procedure_template_rules', 'procedure_template_id'), ('procedure_template_rule_reads', 'procedure_template_id'),
    ('procedure_template_rule_number_pairs', 'procedure_template_id'), ('procedure_template_statements', 'procedure_template_id'),
    ('procedure_template_derived_variables', 'resource_id'), ('procedure_template_derived_arguments', 'resource_id'),
    ('procedure_template_property_variables', 'resource_id'), ('procedure_template_constraints', 'procedure_template_id'),
    ('procedure_template_constraint_arguments', 'procedure_template_id'), ('values', 'resource_id'))
    frozen (relation, owner);
SELECT throws_ok($$UPDATE procedure_template_variables SET name = 'renamed' WHERE id = pg_temp.u('b1', 34)$$, '23514',
  'procedure template cb000000-0000-7000-8000-000000000010 is not a draft, so its definition cannot change', 'T90 refuses renaming a variable once published');
RESET ROLE;
SELECT throws_ok(change, '23514', 'procedure template cb000000-0000-7000-8000-000000000010 is not a draft, so its definition cannot change', 'T90 refuses adding ' || added || ' once published')
  FROM (VALUES ('SELECT pg_temp.new_rule(pg_temp.u(''c2'', 90), pg_temp.u(''cb'', 10), ''iteration > 1'')', 'a rule'),
    ('SELECT pg_temp.mass(90, pg_temp.u(''cb'', 10), ''added'', ''local'')', 'a variable'),
    ('SELECT pg_temp.requirement(pg_temp.u(''c8'', 90), pg_temp.u(''cb'', 10), pg_temp.u(''b1'', 37), pg_temp.u(''cb'', 20), pg_temp.u(''b1'', 52), ''required'', ''{}'')', 'an origin requirement'),
    ('INSERT INTO declaration_choices (namespace_id, id, declaration_namespace_id, declaration_id, resource_namespace_id, resource_id, choice, position,
        organization_namespace_id, organization_id) VALUES (''30000000-0000-7000-8000-000000000001'', pg_temp.u(''c9'', 90), ''30000000-0000-7000-8000-000000000001'',
        pg_temp.u(''b1'', 34), ''30000000-0000-7000-8000-000000000001'', pg_temp.u(''cb'', 10), ''red'', 1, ''30000000-0000-7000-8000-000000000001'',
        ''20000000-0000-7000-8000-000000000001'')', 'a choice')) addition (change, added);

SELECT * FROM finish();
ROLLBACK;
