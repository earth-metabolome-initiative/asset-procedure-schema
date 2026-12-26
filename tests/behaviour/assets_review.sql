\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(19);
SELECT lives_ok($$SELECT 'SRID=4326;POINT(11 46)'::geography(Point, 4326)$$, 'app casts a geographic point literal');
SELECT ok(NOT has_function_privilege('authenticated', 'st_astext(geography)', 'EXECUTE'), 'unneeded PostGIS functions remain private');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000001', 'Disposable model', NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$DELETE FROM asset_model_ancestors WHERE descendant_model_namespace_id = '30000000-0000-7000-8000-000000000001' AND descendant_model_id = 'a0000000-0000-7000-8000-000000000001'$$, '42501', 'permission denied for table asset_model_ancestors', 'authenticated cannot delete model closure rows');
SELECT lives_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000001'$$, 'model deletion cascades through closure');
SELECT is_empty($$SELECT 1 FROM asset_model_ancestors WHERE descendant_model_namespace_id = '30000000-0000-7000-8000-000000000001' AND descendant_model_id = 'a0000000-0000-7000-8000-000000000001'$$, 'deleted model has no closure rows');
SELECT pg_temp.create_ownable('a0000000-0000-7000-8000-000000000002');
SELECT throws_ok($$INSERT INTO brands (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'assets', 'Wrong brand table')$$, '23514', 'new row for relation "brands" violates check constraint "brands_table_name_id_check"', 'brand fixes its table identity');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000003', 'Container', NULL, 'container_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000004', 'Source family', NULL, 'sample_source_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO sample_source_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000005', 'Other family', NULL, 'sample_source_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000005', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO sample_source_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000005', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000006', 'Parent sample', NULL, 'sample_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000006', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO sample_models (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000006', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000007', 'Child sample', 'a0000000-0000-7000-8000-000000000006', 'sample_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT throws_ok($$INSERT INTO sample_models (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000005', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$$, '23514', 'sample model source family must descend from its parent family', 'child sample refuses unrelated source family');
SAVEPOINT parent_source_family;
SELECT lives_ok($$INSERT INTO sample_models (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$$, 'child sample accepts parent source family');
ROLLBACK TO parent_source_family;
RELEASE SAVEPOINT parent_source_family;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000009', 'Specialised source', 'a0000000-0000-7000-8000-000000000004', 'sample_source_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO sample_source_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT lives_ok($$INSERT INTO sample_models (namespace_id, id, organization_namespace_id, organization_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$$, 'child sample accepts descendant source family');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.create_ownable('a0000000-0000-7000-8000-000000000008');
SELECT throws_ok($$INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'assets', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$, '23514', 'new row for relation "container_compatibility_rules" violates check constraint "container_compatibility_rules_table_name_id_check"', 'compatibility rule fixes its table identity');
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role) VALUES
('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader'),
('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader'),
('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000008', 'ownable', '10000000-0000-7000-8000-000000000002', 'admin');
RESET ROLE;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', 'a0000000-0000-7000-8000-000000000011', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002', 'ownable', 'project');
SET ROLE authenticated;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', 'a0000000-0000-7000-8000-000000000011', 'ownable', '10000000-0000-7000-8000-000000000002', 'admin');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', false);
SELECT throws_ok($$INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000002', 'a0000000-0000-7000-8000-000000000011', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$, '42501', 'new row violates row-level security policy for table "container_compatibility_rules"', 'container reader cannot insert capacity rule');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000008', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', false);
SELECT is_empty($$UPDATE container_compatibility_rules SET quantity = 2 RETURNING id$$, 'container reader cannot update capacity rule');
SAVEPOINT rule_admin_delete;
SELECT isnt_empty($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000008' RETURNING id$$, 'rule admin with container reader access deletes the rule');
SET CONSTRAINTS ALL IMMEDIATE;
ROLLBACK TO rule_admin_delete;
RELEASE SAVEPOINT rule_admin_delete;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
SELECT lives_ok($$UPDATE container_compatibility_rules SET quantity = 2 WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000008'$$, 'container writer updates capacity rule');
SELECT is((SELECT quantity FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000008'), 2::smallint, 'writer capacity update is stored');
SELECT isnt_empty($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'a0000000-0000-7000-8000-000000000008' RETURNING id$$, 'container writer with rule admin deletes rule');
SELECT throws_ok($$SELECT sample_source_id FROM samples$$, '42703', 'column "sample_source_id" does not exist', 'samples have no duplicate concrete source');
SELECT throws_ok($$SELECT source_model_id FROM samples$$, '42703', 'column "source_model_id" does not exist', 'samples have no duplicate concrete source model');
UPDATE user_grants SET role = 'writer' WHERE resource_namespace_id = '30000000-0000-7000-8000-000000000001' AND resource_id = 'a0000000-0000-7000-8000-000000000003'
    AND user_id = '10000000-0000-7000-8000-000000000002';
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', false);
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'project', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', 'a0000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
SELECT throws_ok($$INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'a0000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$$,
'23503', NULL, 'capacity rule belongs to the container model organization');
SET CONSTRAINTS ALL IMMEDIATE;
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
