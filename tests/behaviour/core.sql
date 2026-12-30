\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(62);


SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000001', 'tube', NULL);
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000002', 'eppendorf', 'a0000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000003', 'balance', NULL);
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000004', 'sample', NULL);
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000005', 'extract', NULL);
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000001', 'tube one', 'a0000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000002', 'tube two', 'a0000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000003', 'balance one', 'a0000000-0000-7000-8000-000000000003');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000004', 'sample one', 'a0000000-0000-7000-8000-000000000004');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000005', 'extract one', 'a0000000-0000-7000-8000-000000000005');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000006', 'extract two', 'a0000000-0000-7000-8000-000000000005');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT results_eq($$SELECT ancestor_model_id FROM asset_model_ancestors WHERE descendant_model_namespace_id = '30000000-0000-7000-8000-000000000001' AND descendant_model_id = 'a0000000-0000-7000-8000-000000000001' ORDER BY ancestor_model_id$$,
    $$VALUES ('a0000000-0000-7000-8000-000000000001'::uuid)$$, 'inserting a root model fills its reflexive closure');
SELECT results_eq($$SELECT ancestor_model_id FROM asset_model_ancestors WHERE descendant_model_namespace_id = '30000000-0000-7000-8000-000000000001' AND descendant_model_id = 'a0000000-0000-7000-8000-000000000002' ORDER BY ancestor_model_id$$,
    $$VALUES ('a0000000-0000-7000-8000-000000000001'::uuid), ('a0000000-0000-7000-8000-000000000002'::uuid)$$, 'inserting a child model inherits its parent closure');
SELECT throws_ok($$INSERT INTO asset_model_ancestors SELECT * FROM asset_model_ancestors WHERE descendant_model_id = 'a0000000-0000-7000-8000-000000000001'$$,
    '42501', 'permission denied for table asset_model_ancestors', 'authenticated cannot insert model closure rows');
SELECT throws_ok($statement$UPDATE asset_models SET parent_model_namespace_id = NULL, parent_model_id = NULL WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '42501', 'permission denied for table asset_models', 'parent model cannot change');
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'model with assets cannot be deleted');


SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000001', 'weigh');
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'weighed',
  'a0000000-0000-7000-8000-000000000001', 'input', 1, 1);
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000001', 'balance',
  'a0000000-0000-7000-8000-000000000003', 'instrument', 1, 1);
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000002', 'centrifuge');
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000003', 'c0000000-0000-7000-8000-000000000002', 'tube',
  'a0000000-0000-7000-8000-000000000001', 'input', 1, NULL);
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000004', 'extraction');
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000006', 'c0000000-0000-7000-8000-000000000004', 'sample',
  'a0000000-0000-7000-8000-000000000004', 'consumed', 1, 1);
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000007', 'c0000000-0000-7000-8000-000000000004', 'extract',
  'a0000000-0000-7000-8000-000000000005', 'produced', 1, 1);
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000003', 'protocol');
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000004', 'c0000000-0000-7000-8000-000000000003', 'tube',
  'a0000000-0000-7000-8000-000000000002', 'input', 1, 1);
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000005', 'c0000000-0000-7000-8000-000000000003', 'balance',
  'a0000000-0000-7000-8000-000000000003', 'instrument', 1, 1);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($statement$SELECT pg_temp.create_ownable('c0000000-0000-7000-8000-000000000009');
    INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, state_id, first_version_namespace_id, first_version_id, live_namespace_id, live_id) VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'eager', 'published', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000009'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure template c0000000-0000-7000-8000-000000000009 must be inserted as draft', 'template inserted as published is rejected');
SELECT throws_ok($statement$SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000003',
      'c0000000-0000-7000-8000-000000000001', 'weigh early', 0)$statement$, '23503', 'insert or update on table "procedure_template_step_alternatives" violates foreign key constraint "procedure_template_step_alternatives_child_published_fkey"', 'step running a draft template is rejected immediately');

UPDATE procedure_templates SET state_id = 'published'
  WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id IN ('c0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000004');

SELECT throws_ok($statement$SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000003',
      'c0000000-0000-7000-8000-000000000003', 'recurse', 0); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedure_template_step_alternatives" violates check constraint "procedure_template_step_alternatives_check"', 'template cannot run itself as a step');


SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003',
  'c0000000-0000-7000-8000-000000000001', 'weigh before', 0);
SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000003',
  'c0000000-0000-7000-8000-000000000002', 'spin', 1);
SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000003', 'c0000000-0000-7000-8000-000000000003',
  'c0000000-0000-7000-8000-000000000001', 'weigh after', 2);
SELECT pg_temp.new_edge('e0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_edge('e0000000-0000-7000-8000-000000000002', 'e0000000-0000-7000-8000-000000000003');
SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000004');
SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000002', 'd0000000-0000-7000-8000-000000000003', 'd0000000-0000-7000-8000-000000000004');
SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000003', 'd0000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000004');
SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000002', 'd0000000-0000-7000-8000-000000000005');
SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000003', 'd0000000-0000-7000-8000-000000000002', 'd0000000-0000-7000-8000-000000000005');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT count(*) FROM procedure_template_step_alternatives WHERE child_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND child_template_id = 'c0000000-0000-7000-8000-000000000001'$query$, $expected$VALUES (2::bigint)$expected$, 'one template runs in two steps that share slot names');
SELECT throws_ok($statement$SELECT pg_temp.new_edge('e0000000-0000-7000-8000-000000000003', 'e0000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedure_template_step_edges" violates check constraint "procedure_template_step_edges_position_order"', 'edge against step positions is rejected');
SELECT throws_ok($statement$UPDATE procedure_template_steps SET position = 5 WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'e0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedure_template_step_edges" violates check constraint "procedure_template_step_edges_position_order"', 'moving a step behind its successor is rejected');
SELECT throws_ok($statement$SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000003', 'any tube',
      'a0000000-0000-7000-8000-000000000001', 'input', 1, 1);
    DELETE FROM procedure_template_slot_bindings WHERE step_namespace_id = '30000000-0000-7000-8000-000000000001' AND step_id = 'e0000000-0000-7000-8000-000000000002';
    SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000002', 'd0000000-0000-7000-8000-000000000003', 'd0000000-0000-7000-8000-000000000009');
    UPDATE procedure_template_slots SET asset_model_namespace_id = '30000000-0000-7000-8000-000000000001', asset_model_id = 'a0000000-0000-7000-8000-000000000002' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'd0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'update or delete on table "procedure_template_slots" violates foreign key constraint "procedure_template_slot_bindi_child_slot_namespace_id_chil_fkey" on table "procedure_template_slot_bindings"', 'parent slot widening the child slot model is rejected');
SELECT throws_ok($statement$INSERT INTO procedure_template_slot_bindings (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id, child_role_id, parent_role_id, child_minimum_count, child_maximum_count, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'input', 'input', 1, 1, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedure_template_slot_bindings" violates foreign key constraint "procedure_template_slot_bindi_child_slot_namespace_id_chil_fkey"', 'binding from a slot of another template is rejected');
RESET ROLE;
SELECT throws_ok($statement$UPDATE procedure_template_slot_bindings SET child_minimum_count = 2 WHERE step_id = 'e0000000-0000-7000-8000-000000000002' AND child_slot_id = 'd0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedure_template_slot_bindings" violates foreign key constraint "procedure_template_slot_bindings_child_limits_fkey"', 'a slot binding holds the minimum of its child slot');
SELECT throws_ok($statement$UPDATE procedure_template_slot_bindings SET child_maximum_count = NULL WHERE step_id = 'e0000000-0000-7000-8000-000000000001' AND child_slot_id = 'd0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedure_template_slot_bindings" violates foreign key constraint "procedure_template_slot_bindings_child_limits_fkey"', 'a slot binding cannot leave unbounded a child slot with a maximum');
SELECT throws_ok($statement$UPDATE procedure_template_slot_bindings SET child_maximum_count = 2 WHERE step_id = 'e0000000-0000-7000-8000-000000000001' AND child_slot_id = 'd0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedure_template_slot_bindings" violates foreign key constraint "procedure_template_slot_bindings_child_maximum_fkey"', 'a slot binding holds the maximum of its child slot');
SET ROLE authenticated;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000003', 'planned', NULL, NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000009 cannot execute template c0000000-0000-7000-8000-000000000003 in its state', 'procedure of a draft template is rejected');

UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000003';

SELECT throws_ok($statement$SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000003', 'late',
      'a0000000-0000-7000-8000-000000000001', 'input', 0, NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure template c0000000-0000-7000-8000-000000000003 is not a draft, so its definition cannot change', 'published template cannot gain a slot');
SELECT throws_ok($statement$UPDATE procedure_templates SET name = 'renamed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure template c0000000-0000-7000-8000-000000000003 is published, so it cannot change', 'published template cannot be renamed');
SELECT throws_ok($statement$DELETE FROM procedure_template_steps WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'e0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure template c0000000-0000-7000-8000-000000000003 is not a draft, so its definition cannot change', 'published template cannot lose a step');
SELECT throws_ok($statement$UPDATE procedure_templates SET state_id = 'draft' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure template c0000000-0000-7000-8000-000000000003 cannot go from published to draft', 'published template cannot return to draft');
SELECT pg_temp.create_ownable('c0000000-0000-7000-8000-000000000009');
    INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id) VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'protocol', 2, '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', 1, '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000009');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT state_id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000009'$query$, $expected$VALUES ('draft'::text)$expected$, 'new version follows the published one');
SELECT throws_ok($statement$SELECT pg_temp.create_ownable('c0000000-0000-7000-8000-000000000008');
    INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id) VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'protocol', 3, '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', 1, '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000008'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedure_templates" violates check constraint "procedure_templates_check3"', 'version that skips a number is rejected');

SELECT throws_ok($statement$SELECT pg_temp.create_ownable('f0000000-0000-7000-8000-000000000009');
INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, root_procedure_namespace_id, root_procedure_id, status_id, started_at, ended_at, performed_by_id) VALUES ('30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000009', 'completed', now(), now(), authz.caller_id());
SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000009 must be inserted as planned or in_progress', 'procedure inserted as completed is rejected');


SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000003', 'planned', NULL, NULL);
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000001', 'planned',
  'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'in_progress', started_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 starts while its parent is not in progress', 'child started under a planned parent is rejected');
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000003', 'c0000000-0000-7000-8000-000000000002', 'in_progress',
      'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000003 cannot be in_progress under a parent that is planned', 'in-progress child under a planned parent is rejected');
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000002', 'planned',
      'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000003'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '42501', 'new row violates row-level security policy for table "procedures"', 'procedure whose template differs from its step child is rejected');

SELECT throws_ok($statement$UPDATE procedures SET status_id = 'in_progress', started_at = now() + interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedures" violates check constraint "procedures_started_at_check"', 'start beyond the clock tolerance ahead is rejected');
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000026', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
UPDATE procedures SET status_id = 'in_progress', started_at = now() + interval '1 minute' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000026';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT started_at FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000026'$query$, $expected$SELECT now() + interval '1 minute'$expected$, 'start within the clock tolerance ahead is accepted');
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000027', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
UPDATE procedures SET status_id = 'in_progress', started_at = now() - interval '3 hours' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000027';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT started_at FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000027'$query$, $expected$SELECT now() - interval '3 hours'$expected$, 'start logged hours later is accepted');
UPDATE procedures SET status_id = 'in_progress', started_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001';
SAVEPOINT slot_model;
SELECT pg_temp.new_model('a0000000-0000-7000-8000-0000000000f1', 'narrow eppendorf', 'a0000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-0000000000f1', 'narrow eppendorf 1', 'a0000000-0000-7000-8000-0000000000f1');
SELECT pg_temp.bind('90000000-0000-7000-8000-0000000000f1', 'f0000000-0000-7000-8000-000000000001',
  'd0000000-0000-7000-8000-000000000004', 'b0000000-0000-7000-8000-0000000000f1');
SELECT is((SELECT properties_frozen FROM asset_models WHERE id = 'a0000000-0000-7000-8000-0000000000f1'), TRUE, 'T381 marks the model of an asset bound to a slot of a run');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-0000000000f2', 'wide eppendorf', 'a0000000-0000-7000-8000-000000000002');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-0000000000f2', 'wide eppendorf 1', 'a0000000-0000-7000-8000-0000000000f2');
UPDATE procedure_assets SET asset_id = 'b0000000-0000-7000-8000-0000000000f2', asset_model_id = 'a0000000-0000-7000-8000-0000000000f2'
  WHERE id = '90000000-0000-7000-8000-0000000000f1';
SELECT is((SELECT properties_frozen FROM asset_models WHERE id = 'a0000000-0000-7000-8000-0000000000f2'), TRUE, 'T381 marks the model that replaces the one of a slot');
ROLLBACK TO slot_model;
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001',
  'd0000000-0000-7000-8000-000000000004', 'b0000000-0000-7000-8000-000000000001');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000002', 'f0000000-0000-7000-8000-000000000001',
  'd0000000-0000-7000-8000-000000000005', 'b0000000-0000-7000-8000-000000000003');

SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000002', 'in_progress', NULL, NULL);
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000009', 'f0000000-0000-7000-8000-000000000009',
      'd0000000-0000-7000-8000-000000000003', 'b0000000-0000-7000-8000-000000000003'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedure_assets" violates foreign key constraint "procedure_assets_asset_model_namespace_id_asset_model_id_s_fkey"', 'asset outside the slot model is rejected');
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000003', 'c0000000-0000-7000-8000-000000000002', 'in_progress',
      'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000003 starts before a predecessor step closed', 'step started before its predecessor completed is rejected');

UPDATE procedures SET status_id = 'in_progress', started_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002';
SELECT throws_ok($statement$SELECT pg_temp.bind('90000000-0000-7000-8000-000000000009', 'f0000000-0000-7000-8000-000000000002',
      'd0000000-0000-7000-8000-000000000001', 'b0000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 must bind the asset its parent binds to slot d0000000-0000-7000-8000-000000000001', 'child binding another asset than its parent slot is rejected');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000002',
  'd0000000-0000-7000-8000-000000000001', 'b0000000-0000-7000-8000-000000000001');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 completes with a slot below its minimum count', 'completion with a slot below its minimum is rejected');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000004', 'f0000000-0000-7000-8000-000000000002',
  'd0000000-0000-7000-8000-000000000002', 'b0000000-0000-7000-8000-000000000003');
SELECT throws_ok($statement$
    INSERT INTO procedure_assets (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', '90000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', 'input', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 binds more assets than slot d0000000-0000-7000-8000-000000000001 admits', 'binding past the slot maximum is rejected');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'completed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedures" violates check constraint "procedures_check6"', 'completion before ended_at is rejected');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'completed', ended_at = now() + interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedures" violates check constraint "procedures_ended_at_check"', 'end beyond the clock tolerance ahead is rejected');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002';

SELECT results_eq($query$SELECT status_id FROM procedure_assets WHERE procedure_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_id = 'f0000000-0000-7000-8000-000000000002' ORDER BY namespace_id, id$query$, $expected$VALUES ('completed'::text), ('completed'::text)$expected$, 'completion copies the status onto bindings');
SELECT throws_ok($statement$UPDATE procedure_assets SET asset_namespace_id = NULL, asset_id = NULL, asset_organization_namespace_id = NULL, asset_organization_id = NULL WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '90000000-0000-7000-8000-000000000004'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 is completed, so its assets cannot change', 'binding on a completed procedure cannot change');
SELECT throws_ok($statement$DELETE FROM procedure_assets WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '90000000-0000-7000-8000-000000000004'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 is completed, so its assets cannot change', 'binding on a completed procedure cannot be removed');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'in_progress', ended_at = NULL WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 is completed, so only its note can change', 'completed procedure cannot reopen');
SELECT throws_ok($statement$UPDATE procedures SET started_at = started_at - interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 is completed, so only its note can change', 'completed procedure cannot change its times');
SELECT throws_ok($statement$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-0000000000ff' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000002 names performer 10000000-0000-7000-8000-0000000000ff, who is not the caller', 'a completed procedure cannot name a missing performer either');
UPDATE procedures SET note = 'balance recalibrated afterwards' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT note FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'$query$, $expected$VALUES ('balance recalibrated afterwards'::text)$expected$, 'completed procedure accepts a note');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000001 completes with a required step neither completed nor skipped', 'parent completion with a required step missing is rejected');

SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000003', 'c0000000-0000-7000-8000-000000000002', 'in_progress',
  'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002');
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000002', 'planned',
      'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23505', 'step e0000000-0000-7000-8000-000000000002 already runs under procedure f0000000-0000-7000-8000-000000000001', 'second run of a step under one parent is rejected');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000005', 'f0000000-0000-7000-8000-000000000003',
  'd0000000-0000-7000-8000-000000000003', 'b0000000-0000-7000-8000-000000000001');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000003';

SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000004', 'c0000000-0000-7000-8000-000000000001', 'in_progress',
  'f0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000003');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000006', 'f0000000-0000-7000-8000-000000000004',
  'd0000000-0000-7000-8000-000000000001', 'b0000000-0000-7000-8000-000000000001');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000007', 'f0000000-0000-7000-8000-000000000004',
  'd0000000-0000-7000-8000-000000000002', 'b0000000-0000-7000-8000-000000000003');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000004';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001';
SELECT throws_ok($statement$
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000010', 'optional parent');
SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000002', 'optional', 0);
UPDATE procedure_template_steps SET optional = true WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'e0000000-0000-7000-8000-000000000010';
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000010';
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000010', 'in_progress', NULL, NULL);
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000010';
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000002', 'planned',
      'f0000000-0000-7000-8000-000000000010', 'e0000000-0000-7000-8000-000000000010'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f0000000-0000-7000-8000-000000000009 cannot be planned under a parent that is completed', 'child under a completed parent is rejected');
SELECT results_eq($query$SELECT count(DISTINCT (procedure_namespace_id, procedure_id)) FROM procedure_assets WHERE asset_namespace_id = '30000000-0000-7000-8000-000000000001' AND asset_id = 'b0000000-0000-7000-8000-000000000001'$query$, $expected$VALUES (4::bigint)$expected$, 'procedures touching an asset come from one table');
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'b0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'asset bound to a procedure cannot be deleted');
DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000009';
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'template with procedures cannot be deleted');
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure f0000000-0000-7000-8000-000000000001 is completed and uses an asset, so it cannot be deleted', 'a completed run that used an asset stays on the ledger');
SET CONSTRAINTS ALL DEFERRED;


SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000005', 'c0000000-0000-7000-8000-000000000004', 'in_progress', NULL, NULL);
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000011', 'f0000000-0000-7000-8000-000000000005',
  'd0000000-0000-7000-8000-000000000006', 'b0000000-0000-7000-8000-000000000004');
SELECT pg_temp.bind('90000000-0000-7000-8000-000000000012', 'f0000000-0000-7000-8000-000000000005',
  'd0000000-0000-7000-8000-000000000007', 'b0000000-0000-7000-8000-000000000005');
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000006', 'c0000000-0000-7000-8000-000000000004', 'in_progress', NULL, NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.bind('90000000-0000-7000-8000-000000000013', 'f0000000-0000-7000-8000-000000000006',
      'd0000000-0000-7000-8000-000000000006', 'b0000000-0000-7000-8000-000000000004'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23505', 'duplicate key value violates unique constraint "asset_lifecycle_facts_pkey"', 'asset consumed by two procedures is rejected');
SELECT throws_ok($statement$SELECT pg_temp.bind('90000000-0000-7000-8000-000000000013', 'f0000000-0000-7000-8000-000000000006',
      'd0000000-0000-7000-8000-000000000007', 'b0000000-0000-7000-8000-000000000005'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23505', 'duplicate key value violates unique constraint "asset_lifecycle_facts_pkey"', 'asset produced by two procedures is rejected');
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'aborted' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000005'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'new row for relation "procedures" violates check constraint "procedures_check7"', 'abort without ended_at is rejected');
UPDATE procedures SET status_id = 'aborted', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000005';
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000013', 'f0000000-0000-7000-8000-000000000006',
      'd0000000-0000-7000-8000-000000000006', 'b0000000-0000-7000-8000-000000000004');
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000014', 'f0000000-0000-7000-8000-000000000006',
      'd0000000-0000-7000-8000-000000000007', 'b0000000-0000-7000-8000-000000000005');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT count(*) FROM procedure_assets WHERE procedure_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_id = 'f0000000-0000-7000-8000-000000000006'$query$, $expected$VALUES (2::bigint)$expected$, 'aborting a run frees what it consumed and produced');
SELECT pg_temp.new_asset('b0000000-0000-7000-8000-000000000010', 'sample two', 'a0000000-0000-7000-8000-000000000004');
    SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000010', 'preparation');
    SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000010', 'sample',
      'a0000000-0000-7000-8000-000000000004', 'consumed', 1, 1);
    SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000011', 'c0000000-0000-7000-8000-000000000010', 'extract',
      'a0000000-0000-7000-8000-000000000005', 'produced', 1, 1);
    SELECT pg_temp.new_step('e0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000010',
      'c0000000-0000-7000-8000-000000000004', 'extract', 0);
    SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000010', 'd0000000-0000-7000-8000-000000000006', 'd0000000-0000-7000-8000-000000000010');
    SELECT pg_temp.new_binding('e0000000-0000-7000-8000-000000000010', 'd0000000-0000-7000-8000-000000000007', 'd0000000-0000-7000-8000-000000000011');
    UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000010';
    SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000010', 'c0000000-0000-7000-8000-000000000010', 'in_progress', NULL, NULL);
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000020', 'f0000000-0000-7000-8000-000000000010',
      'd0000000-0000-7000-8000-000000000010', 'b0000000-0000-7000-8000-000000000010');
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000021', 'f0000000-0000-7000-8000-000000000010',
      'd0000000-0000-7000-8000-000000000011', 'b0000000-0000-7000-8000-000000000006');
    SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000011', 'c0000000-0000-7000-8000-000000000004', 'in_progress',
      'f0000000-0000-7000-8000-000000000010', 'e0000000-0000-7000-8000-000000000010');
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000022', 'f0000000-0000-7000-8000-000000000011',
      'd0000000-0000-7000-8000-000000000006', 'b0000000-0000-7000-8000-000000000010');
    SELECT pg_temp.bind('90000000-0000-7000-8000-000000000023', 'f0000000-0000-7000-8000-000000000011',
      'd0000000-0000-7000-8000-000000000007', 'b0000000-0000-7000-8000-000000000006');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT count(*) FROM procedure_assets WHERE procedure_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_id = 'f0000000-0000-7000-8000-000000000011'$query$, $expected$VALUES (2::bigint)$expected$, 'extraction run as a step consumes and produces through its parent');

SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT is_empty($query$SELECT namespace_id, id FROM asset_models UNION ALL SELECT namespace_id, id FROM procedure_templates UNION ALL SELECT namespace_id, id FROM procedure_template_slots UNION ALL SELECT namespace_id, id FROM procedures UNION ALL SELECT namespace_id, id FROM procedure_assets$query$, 'stranger sees no APS rows');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', true);
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SELECT throws_ok($statement$INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'reader');
    SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
    SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000009', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$, '42501', 'new row violates row-level security policy for table "resources"', 'reader cannot record a procedure');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'reader');
    SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT count(*) FROM procedure_template_slots$query$, $expected$VALUES (9::bigint)$expected$, 'reader sees slots of templates in the project');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', true);
UPDATE resources SET archived_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '50000000-0000-7000-8000-000000000001';
    UPDATE procedures SET note = 'late' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000006';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT note FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000006'$query$, $expected$VALUES (NULL::text)$expected$, 'archived project refuses new bindings');
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
