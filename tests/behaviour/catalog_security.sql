\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(18);

-- An INSERT grant alone does not open a catalog table, whose policies only let `authenticated` read it.
RESET ROLE;
GRANT INSERT ON table_names, slot_roles, slot_role_pairs, drawing_views, drawing_materials, parameter_value_kinds, procedure_template_states, procedure_statuses TO authenticated, bot_installation, delegated;
SET ROLE authenticated;

SELECT isnt_empty($query$SELECT id FROM table_names$query$, 'table_names is readable');
SELECT throws_ok($statement$INSERT INTO table_names (id) VALUES ('assets')$statement$, '42501',
  'new row violates row-level security policy for table "table_names"', 'table_names refuses authenticated inserts');
SELECT throws_ok($statement$SELECT 'forbidden'::public.table_kind$statement$, '22P02',
  'invalid input value for enum table_kind: "forbidden"', 'table_kind rejects unknown labels');
SELECT isnt_empty($query$SELECT id FROM slot_roles$query$, 'slot_roles is readable');
SELECT throws_ok($statement$INSERT INTO slot_roles (id) VALUES ('forbidden')$statement$, '42501',
  'new row violates row-level security policy for table "slot_roles"', 'slot_roles refuses authenticated inserts');
SELECT isnt_empty($query$SELECT child_role_id FROM slot_role_pairs$query$, 'slot_role_pairs is readable');
SELECT throws_ok($statement$INSERT INTO slot_role_pairs (child_role_id, parent_role_id) VALUES ('instrument', 'input')$statement$, '42501',
  'new row violates row-level security policy for table "slot_role_pairs"', 'slot_role_pairs refuses authenticated inserts');
SELECT isnt_empty($query$SELECT id FROM drawing_views$query$, 'drawing_views is readable');
SELECT throws_ok($statement$INSERT INTO drawing_views (id) VALUES ('forbidden')$statement$, '42501',
  'new row violates row-level security policy for table "drawing_views"', 'drawing_views refuses authenticated inserts');
SELECT isnt_empty($query$SELECT id FROM drawing_materials$query$, 'drawing_materials is readable');
SELECT throws_ok($statement$INSERT INTO drawing_materials (id, toughness, smallest, uptake_s) VALUES ('forbidden', 1, 1, 1)$statement$, '42501',
  'new row violates row-level security policy for table "drawing_materials"', 'drawing_materials refuses authenticated inserts');
RESET ROLE;
SELECT throws_ok($statement$INSERT INTO drawing_materials (id, toughness, smallest, uptake_s) VALUES ('weightless', 0, 1, 1)$statement$, '23514', NULL, 'a drawing material takes energy to crack');
SET ROLE authenticated;
SELECT isnt_empty($query$SELECT id FROM parameter_value_kinds$query$, 'parameter_value_kinds is readable');
SELECT throws_ok($statement$INSERT INTO parameter_value_kinds (id) VALUES ('forbidden')$statement$, '42501',
  'new row violates row-level security policy for table "parameter_value_kinds"', 'parameter_value_kinds refuses authenticated inserts');
SELECT isnt_empty($query$SELECT id FROM procedure_template_states$query$, 'procedure_template_states is readable');
SELECT throws_ok($statement$INSERT INTO procedure_template_states (id) VALUES ('forbidden')$statement$, '42501',
  'new row violates row-level security policy for table "procedure_template_states"', 'procedure_template_states refuses authenticated inserts');
SELECT isnt_empty($query$SELECT id FROM procedure_statuses$query$, 'procedure_statuses is readable');
SELECT throws_ok($statement$INSERT INTO procedure_statuses (id) VALUES ('forbidden')$statement$, '42501',
  'new row violates row-level security policy for table "procedure_statuses"', 'procedure_statuses refuses authenticated inserts');

RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
