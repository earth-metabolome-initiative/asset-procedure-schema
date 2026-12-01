\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(7);
SELECT pg_temp.new_model('a6000000-0000-7000-8000-000000000001', 'review model', NULL);
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'writer');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', false);
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'project', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
SELECT '30000000-0000-7000-8000-000000000002', identifier, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project' FROM unnest(ARRAY['c6000000-0000-7000-8000-000000000001'::uuid, 'c6000000-0000-7000-8000-000000000002'::uuid]) identifier;
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
SELECT namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, 'procedure_templates', id::text FROM resources WHERE organization_namespace_id = '30000000-0000-7000-8000-000000000002' AND organization_id = '20000000-0000-7000-8000-000000000002' AND kind = 'ownable';
INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, role_id, minimum_count, maximum_count)
VALUES ('30000000-0000-7000-8000-000000000002', 'd6000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000001', 'input', '30000000-0000-7000-8000-000000000001', 'a6000000-0000-7000-8000-000000000001', 'input', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = 'c6000000-0000-7000-8000-000000000001';
INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, name, position)
VALUES ('30000000-0000-7000-8000-000000000002', 'e6000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000001', 'first', 0),
('30000000-0000-7000-8000-000000000002', 'e6000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000001', 'second', 1);
SELECT pg_temp.new_edge('e6000000-0000-7000-8000-000000000001', 'e6000000-0000-7000-8000-000000000002');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = 'c6000000-0000-7000-8000-000000000002';
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000001', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000001', 'c6000000-0000-7000-8000-000000000002', 'in_progress', NULL, NULL);
UPDATE procedures SET started_at = now() - interval '3 hours' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000001';
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000001', 'in_progress', 'f6000000-0000-7000-8000-000000000001', 'e6000000-0000-7000-8000-000000000001');
UPDATE procedures SET started_at = now() - interval '2 hours' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000002';
UPDATE procedures SET status_id = 'completed', ended_at = now() - interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000002';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT ordering;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000003', 'c6000000-0000-7000-8000-000000000001', 'in_progress', 'f6000000-0000-7000-8000-000000000001', 'e6000000-0000-7000-8000-000000000002');
UPDATE procedures SET started_at = now() - interval '90 minutes' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f6000000-0000-7000-8000-000000000003 starts before its predecessor run f6000000-0000-7000-8000-000000000002 ended', 'shared template predecessor times are enforced');
ROLLBACK TO ordering;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000003', 'c6000000-0000-7000-8000-000000000001', 'in_progress', 'f6000000-0000-7000-8000-000000000001', 'e6000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$statement$, 'shared template successor starts after predecessor ends');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000040', 'c6000000-0000-7000-8000-000000000002', 'planned', NULL, NULL);
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', false);
SELECT throws_ok($statement$
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind) VALUES ('30000000-0000-7000-8000-000000000002', 'f6000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'f6000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'procedures', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f6000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000002', 'c6000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', 'e6000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', 'f6000000-0000-7000-8000-000000000040'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', 'insert or update on table "procedures" violates foreign key constraint "procedures_parent_procedure_namespace_id_parent_procedure__fkey"', 'child procedure must share parent organization');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000020', 'c6000000-0000-7000-8000-000000000002', 'planned', NULL, NULL);
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000021', 'c6000000-0000-7000-8000-000000000001', 'planned', 'f6000000-0000-7000-8000-000000000020', 'e6000000-0000-7000-8000-000000000001');
SAVEPOINT skip_reason;
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'skipped', ended_at = now(), note = '   ' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000021'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f6000000-0000-7000-8000-000000000021 skips a required step without a reason in its note', 'required skip rejects blank reason');
ROLLBACK TO skip_reason;
SET CONSTRAINTS ALL DEFERRED;
UPDATE procedures SET status_id = 'skipped', ended_at = now(), note = 'equipment unavailable' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000021';
SELECT throws_ok($statement$UPDATE procedures SET note = '   ' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000021'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f6000000-0000-7000-8000-000000000021 skips a required step without a reason in its note', 'required skipped step keeps nonblank reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_template('c6000000-0000-7000-8000-000000000010', 'produce optionally');
SELECT pg_temp.new_slot('d6000000-0000-7000-8000-000000000010', 'c6000000-0000-7000-8000-000000000010', 'product', 'a6000000-0000-7000-8000-000000000001', 'produced', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c6000000-0000-7000-8000-000000000010';
SELECT pg_temp.new_template('c6000000-0000-7000-8000-000000000011', 'composite production');
SELECT pg_temp.new_slot('d6000000-0000-7000-8000-000000000011', 'c6000000-0000-7000-8000-000000000011', 'product', 'a6000000-0000-7000-8000-000000000001', 'produced', 0, 1);
SELECT pg_temp.new_step('e6000000-0000-7000-8000-000000000010', 'c6000000-0000-7000-8000-000000000011', 'c6000000-0000-7000-8000-000000000010', 'produce', 0);
UPDATE procedure_template_steps SET optional = true WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'e6000000-0000-7000-8000-000000000010';
SELECT pg_temp.new_binding('e6000000-0000-7000-8000-000000000010', 'd6000000-0000-7000-8000-000000000010', 'd6000000-0000-7000-8000-000000000011');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c6000000-0000-7000-8000-000000000011';
SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000030', 'c6000000-0000-7000-8000-000000000011', 'in_progress', NULL, NULL);
SELECT pg_temp.bind_model('96000000-0000-7000-8000-000000000030', 'f6000000-0000-7000-8000-000000000030', 'd6000000-0000-7000-8000-000000000011', NULL, 'a6000000-0000-7000-8000-000000000001');
SAVEPOINT completion;
SELECT throws_ok($statement$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000030'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', 'procedure f6000000-0000-7000-8000-000000000030 completes with an unfulfilled asset binding', 'completion requires child fulfillment of each parent effect binding');
ROLLBACK TO completion;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure('f6000000-0000-7000-8000-000000000031', 'c6000000-0000-7000-8000-000000000010', 'in_progress', 'f6000000-0000-7000-8000-000000000030', 'e6000000-0000-7000-8000-000000000010');
SELECT pg_temp.bind_model('96000000-0000-7000-8000-000000000031', 'f6000000-0000-7000-8000-000000000031', 'd6000000-0000-7000-8000-000000000010', NULL, 'a6000000-0000-7000-8000-000000000001');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000031';
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f6000000-0000-7000-8000-000000000030'; SET CONSTRAINTS ALL IMMEDIATE$statement$, 'completed child fulfills model-only parent effect binding');
SELECT * FROM finish();
ROLLBACK;
