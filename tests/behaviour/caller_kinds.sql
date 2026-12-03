\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT no_plan();
\set namespace '30000000-0000-7000-8000-000000000001'
\set founder '10000000-0000-7000-8000-000000000001'
\set organization '20000000-0000-7000-8000-000000000001'
\set application '80000000-0000-7000-8000-000000000001'
\set installation '90000000-0000-7000-8000-000000000001'

SET ROLE authenticated;
SELECT lives_ok($$SELECT pg_temp.new_model('a0000000-0000-7000-8000-000000000001', 'caller model', NULL)$$, 'authenticated creates a model');
SELECT is((SELECT count(*) FROM asset_models), 1::bigint, 'authenticated reads the model');
SELECT lives_ok($$UPDATE asset_models SET name = 'renamed'$$, 'authenticated updates the model');
SELECT is((SELECT name FROM asset_models), 'renamed', 'authenticated update persists');
SELECT pg_temp.create_ownable('a0000000-0000-7000-8000-000000000003');
RESET ROLE;
INSERT INTO apps (namespace_id, id, organization_namespace_id, organization_id, name)
VALUES (:'namespace', :'application', :'namespace', :'organization', 'caller tests');
INSERT INTO app_list_versions (app_namespace_id, app_id, organization_namespace_id, organization_id, version)
VALUES (:'namespace', :'application', :'namespace', :'organization', 1);
INSERT INTO app_installations (namespace_id, id, app_namespace_id, app_id, organization_namespace_id, organization_id, accepted_version, owned_namespace_id)
VALUES (:'namespace', :'installation', :'namespace', :'application', :'namespace', :'organization', 1, '30000000-0000-7000-8000-000000000003');
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, kind, parent_kind, created_by_installation_namespace_id, created_by_installation_id)
VALUES ('30000000-0000-7000-8000-000000000003', 'a0000000-0000-7000-8000-000000000002', :'namespace', :'organization', :'namespace', '50000000-0000-7000-8000-000000000001', 'ownable', 'project', :'namespace', :'installation');
INSERT INTO installation_permissions
SELECT namespace_id, id, organization_namespace_id, organization_id, kinds.kind, 'admin'
FROM app_installations CROSS JOIN unnest(enum_range(NULL::authz.resource_kind)) AS kinds(kind);
INSERT INTO grants (resource_namespace_id, resource_id, organization_namespace_id, organization_id, grantee_namespace_id, grantee_id, grantee_kind, role)
VALUES (:'namespace', :'organization', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'admin');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.app_namespace_id', :'namespace', true), set_config('app.app_id', :'application', true),
  set_config('app.installation_namespace_id', :'namespace', true), set_config('app.installation_id', :'installation', true),
  set_config('app.bot_list', '', true);

SET ROLE bot_installation;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'installation without scope reads no models');
SET LOCAL app.bot_list = 'resources:read';
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'resource scope alone does not expose installation models');
SET LOCAL app.bot_list = 'resources:read,asset_models:read';
SELECT is((SELECT count(*) FROM asset_models), 1::bigint, 'installation with model read scope reads the model');
SELECT throws_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000003', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'installation model')$$, '42501', NULL, 'read scope does not authorize an installation insert');
SET LOCAL app.bot_list = 'resources:read,asset_models:insert';
SELECT throws_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000003', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'installation model')$$, '42501', NULL, 'installation insert scope also needs read scope');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,asset_models:insert';
SELECT lives_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000003', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'installation model')$$, 'installation read and insert scopes authorize a model');

SET ROLE delegated;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'delegated caller without consent reads no models');
RESET ROLE;
INSERT INTO agent_consents (user_id, installation_namespace_id, installation_id, organization_namespace_id, organization_id)
VALUES (:'founder', :'namespace', :'installation', :'namespace', :'organization');
SET ROLE delegated;
SET LOCAL app.bot_list = '';
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'delegated caller without scope reads no models');
SET LOCAL app.bot_list = 'resources:read';
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'resource scope alone does not expose delegated models');
SET LOCAL app.bot_list = 'resources:read,asset_models:read';
SELECT is((SELECT count(*) FROM asset_models), 2::bigint, 'consenting delegated caller with read scope reads models');
SELECT throws_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'delegated model')$$, '42501', NULL, 'read scope does not authorize a delegated insert');
SET LOCAL app.bot_list = 'resources:read,asset_models:insert';
SELECT throws_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'delegated model')$$, '42501', NULL, 'delegated insert scope also needs read scope');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,asset_models:insert';
SELECT lives_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'delegated model')$$, 'delegated read and insert scopes authorize a model');

RESET ROLE;
INSERT INTO app_blocks (app_namespace_id, app_id) VALUES (:'namespace', :'application');
SET ROLE bot_installation;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'app block hides installation models');
SET ROLE delegated;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'app block hides delegated models');
SET ROLE authenticated;
SELECT is((SELECT count(*) FROM asset_models), 3::bigint, 'app block does not hide authenticated models');
SET ROLE anon;
SELECT throws_ok('SELECT * FROM asset_models', '42501', NULL, 'anon cannot read APS models');
SET ROLE bot;
SELECT throws_ok('SELECT * FROM asset_models', '42501', NULL, 'bot cannot read APS models');
RESET ROLE;
SET CONSTRAINTS ALL IMMEDIATE;
SELECT * FROM finish();
ROLLBACK;
