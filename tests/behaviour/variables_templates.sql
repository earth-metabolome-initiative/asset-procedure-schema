\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(34);

SELECT set_eq($$SELECT id, storage_id::text FROM value_kinds$$,
  $$VALUES ('number', 'float'), ('integer', 'integer'), ('boolean', 'boolean'), ('text', 'text'), ('choice', 'text'), ('molecular_formula', 'text'),
    ('json', 'text'), ('instant', 'instant'), ('point', 'point'), ('uuid', 'uuid'), ('asset', 'asset'), ('asset_model', 'asset_model'),
    ('asset_collection', 'asset_collection')$$,
  'each kind names its storage');
SELECT is(enum_range(NULL::value_storage)::text[],
  ARRAY['float', 'integer', 'boolean', 'text', 'instant', 'point', 'uuid', 'asset', 'asset_model', 'asset_collection'],
  'the storages are the closed set, with no storage for `json`');
SELECT set_eq($$SELECT id FROM variable_directions$$, ARRAY['input', 'output', 'local'], 'a variable is an input, an output or local');
SELECT set_eq($$SELECT id FROM decision_kinds$$, ARRAY['branch', 'loop', 'failure', 'skip'], 'a decision is a branch, a loop, a failure or a skip');
SELECT set_eq($$SELECT id FROM step_cases$$, ARRAY['pause', 'failure', 'resume'], 'a statement answers a pause, a failure or a resume');
SELECT set_eq($$SELECT id FROM statement_actions$$, ARRAY['nothing', 'instruction', 'step', 'lost'], 'a statement does nothing, instructs, runs a step or declares the sample lost');
SELECT set_eq($$SELECT id FROM stop_kinds$$, ARRAY['paused', 'ended'], 'a run is paused or ended');
SELECT set_eq($$SELECT id FROM origin_presences$$, ARRAY['required', 'forbidden', 'hidden'], 'an origin is required, forbidden or hidden');
SELECT set_eq($$SELECT id FROM unit_rules$$, ARRAY['any', 'unit', 'parameter', 'product'], 'a unit rule is one of the four forms');
SELECT set_eq($$SELECT id FROM catalog_function_uses$$, ARRAY['constraint', 'derived', 'recipe_condition', 'containment_condition'],
  'a catalog function is used as a constraint, a derived value, a recipe condition or a containment condition');

-- A flask model and a tall flask below it, whose properties the declarations below describe.
SELECT pg_temp.new_model('a1000000-0000-7000-8000-000000000001', 'flask', NULL);
SELECT pg_temp.new_model('a1000000-0000-7000-8000-000000000002', 'tall flask', 'a1000000-0000-7000-8000-000000000001');

-- Catalog functions are written by migrations, and the declarations have no grant until their rules arrive, so the
-- rows from here on are written by the owner of the schema.
RESET ROLE;
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description) VALUES
    ('example_constraint', 'boolean', 'constraint', 'Example constraint', 'Holds when its arguments meet the example.')$$,
  'a function used as a constraint holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description) VALUES
    ('example_derived', 'number', 'derived', 'Example derived value', 'Computes the example from its arguments.')$$,
  'a function used as a derived value holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description) VALUES
    ('example_recipe_condition', 'boolean', 'recipe_condition', 'Minimum share of a family of ingredients', 'Holds when the family makes up at least the share.')$$,
  'a function used as a recipe condition holds its label and description');
SELECT lives_ok($$INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description) VALUES
    ('example_containment_condition', 'boolean', 'containment_condition', 'Holds at most', 'Holds when the container holds at most the amount.')$$,
  'a function used as a containment condition holds its label and description');

-- One declaration with the limits of its storage, keyed in the founder's namespace and owned by its model.
CREATE FUNCTION pg_temp.declare(declaration JSONB) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.value_declarations (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id,
      table_name_id, value_kind_id, storage_id, quantity_kind_id, unit, minimum_float, maximum_float, tolerance_percentage,
      range_enforcement_id, default_float, minimum_integer, maximum_integer, default_integer, default_boolean, maximum_length,
      default_text, clock_checked)
    SELECT declared.namespace_id, declared.id, declared.organization_namespace_id, declared.organization_id, declared.resource_namespace_id,
      declared.resource_id, declared.table_name_id, declared.value_kind_id, declared.storage_id, declared.quantity_kind_id, declared.unit,
      declared.minimum_float, declared.maximum_float, declared.tolerance_percentage, declared.range_enforcement_id, declared.default_float,
      declared.minimum_integer, declared.maximum_integer, declared.default_integer, declared.default_boolean, declared.maximum_length,
      declared.default_text, declared.clock_checked
    FROM jsonb_populate_record(NULL::public.value_declarations, declaration) declared;
$$;
-- A property of `model` named `property_name`, with the kind and the limits `limits` states.
CREATE FUNCTION pg_temp.property(property UUID, model UUID, property_name TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000001', 'id', property,
      'organization_namespace_id', '30000000-0000-7000-8000-000000000001', 'organization_id', '20000000-0000-7000-8000-000000000001',
      'resource_namespace_id', '30000000-0000-7000-8000-000000000001', 'resource_id', model, 'table_name_id', 'model_property_declarations') || limits);
  INSERT INTO public.model_property_declarations (namespace_id, id, model_namespace_id, model_id, name)
    VALUES ('30000000-0000-7000-8000-000000000001', property, '30000000-0000-7000-8000-000000000001', model, property_name);
$$;

SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'volume',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0,
      "maximum_float": "Infinity", "tolerance_percentage": 5, "range_enforcement_id": "guideline", "default_float": 0.0005}')$$,
  'a model property is a declaration holding the limits of a number, its tolerance among them');
SELECT is((SELECT (resource_namespace_id, resource_id)::text FROM value_declarations WHERE id = 'a2000000-0000-7000-8000-000000000001'),
  '(30000000-0000-7000-8000-000000000001,a1000000-0000-7000-8000-000000000001)', 'a property declaration names its model as its owner');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000002', 'a1000000-0000-7000-8000-000000000001', 'storage temperature',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "temperature", "unit": "K", "minimum_float": 193.15,
      "maximum_float": "Infinity"}')$$,
  'a number with a minimum and no maximum is declared');
SELECT is((SELECT maximum_float FROM value_declarations WHERE id = 'a2000000-0000-7000-8000-000000000002'), 'Infinity'::DOUBLE PRECISION,
  'an absent maximum is stored as its infinity');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000003', 'a1000000-0000-7000-8000-000000000001', 'piece count',
    '{"value_kind_id": "integer", "storage_id": "integer", "minimum_integer": -9223372036854775808, "maximum_integer": 9223372036854775807,
      "default_integer": 1}')$$,
  'an integer without bounds holds the BIGINT limits, a default within them and no unit');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000004', 'a1000000-0000-7000-8000-000000000001', 'sterile',
    '{"value_kind_id": "boolean", "storage_id": "boolean", "default_boolean": true}')$$,
  'a boolean declaration carries its default');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000005', 'a1000000-0000-7000-8000-000000000001', 'grade',
    '{"value_kind_id": "text", "storage_id": "text", "maximum_length": 1}')$$,
  'a text of at most one character is declared');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000006', 'a1000000-0000-7000-8000-000000000001', 'notes',
    '{"value_kind_id": "text", "storage_id": "text", "maximum_length": 65536, "default_text": "none"}')$$,
  'a text of at most 65536 characters is declared with a default that fits');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000007', 'a1000000-0000-7000-8000-000000000001', 'calibrated at',
    '{"value_kind_id": "instant", "storage_id": "instant", "clock_checked": false}')$$,
  'an instant declaration carries its clock flag');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000008', 'a1000000-0000-7000-8000-000000000001', 'colour',
    '{"value_kind_id": "choice", "storage_id": "text"}')$$,
  'a choice declaration holds no limit of its own');
SELECT lives_ok($$INSERT INTO declaration_choices (namespace_id, id, declaration_namespace_id, declaration_id, resource_namespace_id, resource_id,
    choice, position, is_default) VALUES
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'red', 1, true),
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'green', 2, false),
    ('30000000-0000-7000-8000-000000000001', 'a3000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001',
      'a2000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', 'a1000000-0000-7000-8000-000000000001', 'blue', 3, false)$$,
  'a choice declaration holds distinct choices at distinct positions, one of them its default, under the owner of the declaration');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000009', 'a1000000-0000-7000-8000-000000000001', 'formula',
      '{"value_kind_id": "molecular_formula", "storage_id": "text"}'),
    pg_temp.property('a2000000-0000-7000-8000-000000000010', 'a1000000-0000-7000-8000-000000000001', 'origin',
      '{"value_kind_id": "point", "storage_id": "point"}'),
    pg_temp.property('a2000000-0000-7000-8000-000000000011', 'a1000000-0000-7000-8000-000000000001', 'batch identifier',
      '{"value_kind_id": "uuid", "storage_id": "uuid"}')$$,
  'a formula, a point and an identifier are declared without a default');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000012', 'a1000000-0000-7000-8000-000000000001', 'settings',
    '{"value_kind_id": "json", "storage_id": "text", "maximum_length": 4096}')$$,
  'a json declaration holds the maximum length of a text and no default');
SELECT lives_ok($$SELECT pg_temp.property(('a2000000-0000-7000-8000-0000000001' || to_char(position, 'FM00'))::uuid,
    'a1000000-0000-7000-8000-000000000001', 'measure in ' || unit,
    jsonb_build_object('value_kind_id', 'number', 'storage_id', 'float', 'unit', unit, 'minimum_float', '-Infinity', 'maximum_float', 'Infinity'))
    FROM unnest(ARRAY['uL', 'Cel', 'mg/kg/min', '{rpm}', 'm2', 'm', 'm.s', 's.m']) WITH ORDINALITY AS unit_list (unit, position)$$,
  'a number is declared in a unit of UCUM written in its strict spelling, with an annotation or a product in either order');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000013', 'a1000000-0000-7000-8000-000000000001', 'tare',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "mass", "unit": "mg", "minimum_float": 0, "maximum_float": "Infinity"}')$$,
  'a number declared in milligrams names the kind of mass');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000014', 'a1000000-0000-7000-8000-000000000001', 'fill volume',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "volume", "unit": "mL", "minimum_float": 0.00001,
      "maximum_float": "Infinity", "range_enforcement_id": "strict"}')$$,
  'a strict number holds a finite bound');
SELECT lives_ok($$SELECT pg_temp.property('a2000000-0000-7000-8000-000000000015', 'a1000000-0000-7000-8000-000000000002', 'neck length',
    '{"value_kind_id": "number", "storage_id": "float", "quantity_kind_id": "length", "unit": "mm", "minimum_float": 0, "maximum_float": "Infinity"}')$$,
  'a model below another declares a name its ancestor does not declare');
SELECT is((SELECT count(DISTINCT name) = count(*) FROM model_property_declarations WHERE model_id = 'a1000000-0000-7000-8000-000000000001'),
  true, 'the properties of one model have distinct names');
SELECT lives_ok($$
  INSERT INTO catalog_functions (id, result_kind_id, use_id, label, description) VALUES
    ('at_least', 'boolean', 'constraint', 'At least', 'Holds when the value is at least the bound.');
  SELECT pg_temp.declare(jsonb_build_object('namespace_id', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'id', declared.id,
      'table_name_id', 'catalog_function_parameters', 'value_kind_id', 'number', 'storage_id', 'float',
      'minimum_float', '-Infinity', 'maximum_float', 'Infinity'))
    FROM (VALUES ('a4000000-0000-7000-8000-000000000001'::uuid), ('a4000000-0000-7000-8000-000000000002')) declared (id);
  INSERT INTO catalog_function_parameters (namespace_id, id, catalog_function_id, position, name, label, description, names_property,
      unit_rule_id, unit_position, ratio_scale) VALUES
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000001', 'at_least', 1, 'value', 'Value',
      'The value compared with the bound.', false, 'any', NULL, false),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000002', 'at_least', 2, 'bound', 'Bound',
      'The least admissible value, in the unit of the value.', false, 'parameter', 1, false)$$,
  'a parameter of a catalog function is a declaration holding its kind and both bounds');
SELECT is((SELECT count(*) FROM value_declarations WHERE table_name_id = 'catalog_function_parameters'
    AND organization_id IS NULL AND resource_id IS NULL), 2::BIGINT,
  'a parameter declaration names no owner and belongs to no organization');
SELECT * FROM finish();
ROLLBACK;
