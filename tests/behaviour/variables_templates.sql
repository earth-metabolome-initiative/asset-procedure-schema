\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(14);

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

-- Catalog functions are written by migrations, so the rows of this file are written by the owner of the schema.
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
SELECT * FROM finish();
ROLLBACK;
