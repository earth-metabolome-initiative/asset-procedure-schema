\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(10);

SELECT pg_temp.new_model('a9000000-0000-7000-8000-000000000001', 'shared product', NULL);
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a9000000-0000-7000-8000-000000000001', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'project', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization');
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', 'b9000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
INSERT INTO assets (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id, name)
VALUES ('30000000-0000-7000-8000-000000000002', 'b9000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'assets', '30000000-0000-7000-8000-000000000001', 'a9000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'shared asset');
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'b9000000-0000-7000-8000-000000000001', 'ownable', '10000000-0000-7000-8000-000000000001', 'writer');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
SELECT pg_temp.new_template('c9000000-0000-7000-8000-000000000001', 'produce');
SELECT pg_temp.new_slot('d9000000-0000-7000-8000-000000000001', 'c9000000-0000-7000-8000-000000000001', 'product', 'a9000000-0000-7000-8000-000000000001', 'produced', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c9000000-0000-7000-8000-000000000001';
SELECT pg_temp.new_procedure('f9000000-0000-7000-8000-000000000001', 'c9000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
SELECT pg_temp.new_procedure('f9000000-0000-7000-8000-000000000002', 'c9000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
SELECT pg_temp.bind('99000000-0000-7000-8000-000000000001', 'f9000000-0000-7000-8000-000000000001', 'd9000000-0000-7000-8000-000000000001', 'b9000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.bind('99000000-0000-7000-8000-000000000002', 'f9000000-0000-7000-8000-000000000002', 'd9000000-0000-7000-8000-000000000001', 'b9000000-0000-7000-8000-000000000001')$$, '23505', NULL, 'a second live production fails');
RESET ROLE;
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT isnt_empty($$SELECT 1 FROM assets WHERE id = 'b9000000-0000-7000-8000-000000000001'$$, 'the blocked reader still reads the shared asset');
SELECT results_eq($$SELECT produces FROM asset_lifecycle_facts WHERE asset_namespace_id = '30000000-0000-7000-8000-000000000002' AND asset_id = 'b9000000-0000-7000-8000-000000000001'$$, $$VALUES (true)$$, 'the blocked asset reader sees its production fact');
SELECT is_empty($$SELECT 1 FROM procedures WHERE id = 'f9000000-0000-7000-8000-000000000001'$$, 'the lifecycle fact reveals no producing run');
SELECT is_empty($$SELECT 1 FROM procedure_assets WHERE id = '99000000-0000-7000-8000-000000000001'$$, 'the lifecycle fact reveals no binding');
SELECT throws_ok($$INSERT INTO asset_lifecycle_facts VALUES ('30000000-0000-7000-8000-000000000002', 'b9000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', false)$$, '42501', NULL, 'authenticated cannot insert lifecycle facts');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
UPDATE procedures SET status_id = 'aborted', started_at = now(), ended_at = now() WHERE id = 'f9000000-0000-7000-8000-000000000001';
SELECT is_empty($$SELECT 1 FROM asset_lifecycle_facts WHERE asset_id = 'b9000000-0000-7000-8000-000000000001'$$, 'aborting production releases its lifecycle fact');
SELECT lives_ok($$SELECT pg_temp.bind('99000000-0000-7000-8000-000000000002', 'f9000000-0000-7000-8000-000000000002', 'd9000000-0000-7000-8000-000000000001', 'b9000000-0000-7000-8000-000000000001')$$, 'an aborted production frees the asset for another production');
DELETE FROM procedure_assets WHERE id = '99000000-0000-7000-8000-000000000002';
SELECT is_empty($$SELECT 1 FROM asset_lifecycle_facts WHERE asset_id = 'b9000000-0000-7000-8000-000000000001'$$, 'deleting a production binding removes its lifecycle fact');
SELECT lives_ok($$SELECT pg_temp.bind('99000000-0000-7000-8000-000000000003', 'f9000000-0000-7000-8000-000000000002', 'd9000000-0000-7000-8000-000000000001', 'b9000000-0000-7000-8000-000000000001')$$, 'a deleted production frees the asset');
SET CONSTRAINTS ALL IMMEDIATE;
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
