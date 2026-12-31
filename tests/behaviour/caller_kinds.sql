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
FROM app_installations CROSS JOIN (VALUES ('organization'::authz.resource_kind), ('folder'), ('project'), ('ownable')) AS kinds(kind);
INSERT INTO grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, grantee_namespace_id, grantee_id, grantee_kind, role)
VALUES (:'namespace', :'organization', 'organization', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'admin');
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
SELECT throws_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000003', 'a0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'installation model')$$, '42501', NULL, 'installation insert requires catalog read scope');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,asset_models:insert,table_names:read';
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
SET LOCAL app.bot_list = 'resources:read,asset_models:read,asset_models:insert,table_names:read';
SELECT lives_ok($$INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'delegated model')$$, 'delegated read and insert scopes authorize a model');

RESET ROLE;
SELECT set_config('app.installation_namespace_id', '', true), set_config('app.installation_id', '', true);
SET ROLE authenticated;
SELECT pg_temp.new_drawing('a8000000-0000-7000-8000-000000000001', 'caller drawing', '<svg/>');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.installation_namespace_id', :'namespace', true), set_config('app.installation_id', :'installation', true);
SET ROLE bot_installation;
SET LOCAL app.bot_list = 'resources:read,asset_models:read,drawings:read,drawing_views:read,asset_model_drawings:read';
SELECT throws_ok($$INSERT INTO asset_model_drawings (asset_model_namespace_id, asset_model_id, view_id, organization_namespace_id, organization_id, drawing_namespace_id, drawing_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', 'front', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001')$$, '42501', NULL, 'an installation shows a model only with the insert scope');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,drawing_views:read,asset_model_drawings:read,asset_model_drawings:insert';
SELECT throws_ok($$INSERT INTO asset_model_drawings (asset_model_namespace_id, asset_model_id, view_id, organization_namespace_id, organization_id, drawing_namespace_id, drawing_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', 'front', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001')$$, '42501', NULL, 'an installation shows a model only with drawing read scope');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,drawings:read,drawing_views:read,asset_model_drawings:read,asset_model_drawings:insert';
SELECT lives_ok($$INSERT INTO asset_model_drawings (asset_model_namespace_id, asset_model_id, view_id, organization_namespace_id, organization_id, drawing_namespace_id, drawing_id) VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', 'front', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001'); SET CONSTRAINTS ALL IMMEDIATE$$, 'an installation shows a model with every scope it takes');
SET CONSTRAINTS ALL DEFERRED;
WITH removed AS (DELETE FROM asset_model_drawings RETURNING view_id) SELECT is((SELECT count(*) FROM removed), 0::bigint, 'an installation without delete scope removes no view');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,drawings:read,drawing_views:read';
SELECT is((SELECT count(*) FROM asset_model_drawings), 0::bigint, 'an installation without view read scope reads no view');
SET LOCAL app.bot_list = 'resources:read,asset_models:read,drawings:read,drawing_views:read,asset_model_drawings:read,asset_model_drawings:delete';
WITH removed AS (DELETE FROM asset_model_drawings RETURNING view_id) SELECT is((SELECT count(*) FROM removed), 1::bigint, 'an installation with delete scope removes a view');

SELECT set_config('app.installation_namespace_id', '', true), set_config('app.installation_id', '', true);
SET ROLE authenticated;
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000001', 'caller performers');
SELECT pg_temp.new_slot('d0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'optional input', 'a0000000-0000-7000-8000-000000000001', 'input', 0, 1);
RESET ROLE;
SELECT set_config('app.installation_namespace_id', :'namespace', true), set_config('app.installation_id', :'installation', true);
SELECT set_config('app.bot_list', string_agg(tablename || ':read', ',') || ',procedure_templates:update', true)
FROM pg_tables WHERE schemaname = 'public' AND tablename <> 'procedure_template_rules';
SAVEPOINT publication_scope;
SET ROLE bot_installation;
SELECT throws_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c0000000-0000-7000-8000-000000000001'$$,
  '42501', NULL, 'T665 installation publication requires rules read scope');
ROLLBACK TO publication_scope;
SET ROLE delegated;
SELECT throws_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c0000000-0000-7000-8000-000000000001'$$,
  '42501', NULL, 'T665 delegated publication requires rules read scope');
ROLLBACK TO publication_scope;
SELECT set_config('app.bot_list', current_setting('app.bot_list') || ',procedure_template_rules:read', true);
SET ROLE bot_installation;
SELECT lives_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c0000000-0000-7000-8000-000000000001'$$,
  'T665 installation publishes with rules read scope');
SELECT is((SELECT state_id FROM procedure_templates WHERE id = 'c0000000-0000-7000-8000-000000000001'), 'published',
  'installation publication persists');
ROLLBACK TO publication_scope;
SELECT set_config('app.bot_list', current_setting('app.bot_list') || ',procedure_template_rules:read', true);
SET ROLE delegated;
SELECT lives_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c0000000-0000-7000-8000-000000000001'$$,
  'T665 delegated caller publishes with rules read scope');
SELECT is((SELECT state_id FROM procedure_templates WHERE id = 'c0000000-0000-7000-8000-000000000001'), 'published',
  'delegated publication persists');
ROLLBACK TO publication_scope;
RELEASE SAVEPOINT publication_scope;
SELECT set_config('app.installation_namespace_id', '', true), set_config('app.installation_id', '', true);
SET ROLE authenticated;
UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c0000000-0000-7000-8000-000000000001';
SELECT lives_ok($$SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'in_progress', NULL, NULL)$$, 'user starts a procedure as its performer');
SELECT throws_ok($$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-000000000002' WHERE id = 'f0000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'user cannot spoof another performer');
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000004', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
SELECT set_config('app.installation_namespace_id', :'namespace', true), set_config('app.installation_id', :'installation', true);
SET ROLE delegated;
SET LOCAL app.bot_list = 'resources:read,resources:insert,procedures:read,procedures:insert,procedures:update,procedure_templates:read,procedure_template_step_alternatives:read,table_names:read,app_installations:read';
SELECT throws_ok($$UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = authz.user_id() WHERE id = 'f0000000-0000-7000-8000-000000000002'$$, '42501', NULL, 'delegated update requires status catalog read scope');
SET LOCAL app.bot_list = 'resources:read,resources:insert,procedures:read,procedures:insert,procedures:update,procedure_templates:read,procedure_template_step_alternatives:read,procedure_statuses:read,table_names:read,app_installations:read,asset_collection_elements:read';
SELECT lives_ok($$UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = authz.user_id() WHERE id = 'f0000000-0000-7000-8000-000000000002'$$, 'delegated caller starts as the consenting user');
SELECT is((SELECT performed_by_id FROM procedures WHERE id = 'f0000000-0000-7000-8000-000000000002'), :'founder'::uuid, 'delegated performer is the consenting user');
SELECT throws_ok($$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-000000000002' WHERE id = 'f0000000-0000-7000-8000-000000000002'$$, '23514', NULL, 'delegated caller cannot spoof a user performer');
RESET ROLE;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, kind, parent_kind, created_by_installation_namespace_id, created_by_installation_id)
VALUES ('30000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000003', :'namespace', :'organization', :'namespace', '50000000-0000-7000-8000-000000000001', 'ownable', 'project', :'namespace', :'installation');
SET ROLE bot_installation;
SELECT lives_ok($$UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = NULL, performed_by_installation_namespace_id = '30000000-0000-7000-8000-000000000001', performed_by_installation_id = '90000000-0000-7000-8000-000000000001' WHERE id = 'f0000000-0000-7000-8000-000000000004'$$, 'installation starts a planned procedure as its performer');
SELECT is((SELECT status_id FROM procedures WHERE id = 'f0000000-0000-7000-8000-000000000004'), 'in_progress', 'installation start persists');
SELECT throws_ok($$INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, root_procedure_namespace_id, root_procedure_id, status_id, started_at, performed_by_id)
VALUES ('30000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000003', 'in_progress', now(), '10000000-0000-7000-8000-000000000001')$$, '42501', NULL, 'installation cannot insert a user performer from app.user_id');
SELECT lives_ok($$INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, root_procedure_namespace_id, root_procedure_id, status_id, started_at, performed_by_installation_namespace_id, performed_by_installation_id)
VALUES ('30000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000003', 'f0000000-0000-7000-8000-000000000003', 'in_progress', now(), '30000000-0000-7000-8000-000000000001', '90000000-0000-7000-8000-000000000001')$$, 'installation inserts itself as performer');
SELECT is((SELECT performed_by_installation_id FROM procedures WHERE id = 'f0000000-0000-7000-8000-000000000003'), :'installation'::uuid, 'installation performer persists');
SELECT throws_ok($$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-000000000001', performed_by_installation_namespace_id = NULL, performed_by_installation_id = NULL WHERE id = 'f0000000-0000-7000-8000-000000000003'$$, '23514', NULL, 'installation cannot replace itself with a user performer');
SELECT throws_ok($$UPDATE procedures SET performed_by_installation_id = '90000000-0000-7000-8000-000000000099' WHERE id = 'f0000000-0000-7000-8000-000000000003'$$, '23514', NULL, 'installation cannot spoof another installation performer');
SELECT lives_ok($$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = 'f0000000-0000-7000-8000-000000000003'$$, 'installation completes its procedure');
SELECT set_config('app.installation_namespace_id', '', true), set_config('app.installation_id', '', true);
SET ROLE authenticated;
SELECT throws_ok($$UPDATE procedures SET performed_by_id = NULL, performed_by_installation_namespace_id = '30000000-0000-7000-8000-000000000001', performed_by_installation_id = '90000000-0000-7000-8000-000000000001' WHERE id = 'f0000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'user cannot impersonate an installation performer');
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
RESET ROLE;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES (:'namespace', :'organization', :'namespace', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'writer');
SET ROLE authenticated;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SELECT lives_ok($$UPDATE procedures SET note = 'cowriter user note' WHERE id = 'f0000000-0000-7000-8000-000000000001'$$, 'cowriter edits a user performer procedure note');
SELECT is((SELECT note FROM procedures WHERE id = 'f0000000-0000-7000-8000-000000000001'), 'cowriter user note', 'cowriter user procedure note persists');
SELECT lives_ok($$UPDATE procedures SET note = 'cowriter installation note' WHERE id = 'f0000000-0000-7000-8000-000000000004'$$, 'cowriter edits an installation performer procedure note');
SELECT is((SELECT note FROM procedures WHERE id = 'f0000000-0000-7000-8000-000000000004'), 'cowriter installation note', 'cowriter installation procedure note persists');
SELECT throws_ok($$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = 'f0000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'cowriter cannot complete as another user performer');
SELECT throws_ok($$UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = 'f0000000-0000-7000-8000-000000000004'$$, '23514', NULL, 'cowriter cannot complete as an installation performer');
SELECT set_config('app.user_id', :'founder', true);

SELECT pg_temp.new_asset('e0000000-0000-7000-8000-000000000001', 'bound asset', 'a0000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_procedure('f0000000-0000-7000-8000-000000000005', 'c0000000-0000-7000-8000-000000000001', 'planned', NULL, NULL);
SELECT pg_temp.bind('e1000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000005', 'd0000000-0000-7000-8000-000000000001', 'e0000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_template('c0000000-0000-7000-8000-000000000002', 'scoped parent');
SELECT pg_temp.new_step('c1000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', 'c0000000-0000-7000-8000-000000000001', 'scoped step', 0);
RESET ROLE;
DELETE FROM grants WHERE grantee_id = :'installation';
INSERT INTO grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, grantee_namespace_id, grantee_id, grantee_kind, role)
VALUES (:'namespace', 'f0000000-0000-7000-8000-000000000005', 'ownable', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'reader'),
  (:'namespace', 'c0000000-0000-7000-8000-000000000002', 'ownable', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'reader');
SELECT set_config('app.installation_namespace_id', :'namespace', true), set_config('app.installation_id', :'installation', true);
SET ROLE bot_installation;
SET LOCAL app.bot_list = 'resources:read,procedures:read,procedure_templates:read';
SELECT is((SELECT count(*) FROM ledger_assets() WHERE id = 'e0000000-0000-7000-8000-000000000001'), 0::bigint, 'installation without binding read scope reaches no ledger through bindings');
SELECT is((SELECT count(*) FROM readable_templates() WHERE id = 'c0000000-0000-7000-8000-000000000001'), 0::bigint, 'installation without step alternative read scope reaches no template through steps');
SET LOCAL app.bot_list = 'resources:read,procedures:read,procedure_templates:read,procedure_assets:read,procedure_template_step_alternatives:read';
SELECT is((SELECT count(*) FROM ledger_assets() WHERE id = 'e0000000-0000-7000-8000-000000000001'), 1::bigint, 'installation with binding read scope reaches the bound ledger');
SELECT is((SELECT count(*) FROM readable_templates() WHERE id = 'c0000000-0000-7000-8000-000000000001'), 1::bigint, 'installation with step alternative read scope reaches the step template');
RESET ROLE;
INSERT INTO grants (resource_namespace_id, resource_id, resource_kind, organization_namespace_id, organization_id, grantee_namespace_id, grantee_id, grantee_kind, role)
VALUES (:'namespace', 'e0000000-0000-7000-8000-000000000001', 'ownable', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'reader'),
  (:'namespace', 'a0000000-0000-7000-8000-000000000001', 'ownable', :'namespace', :'organization', :'namespace', :'installation', 'installation', 'reader');
SET ROLE bot_installation;
SET LOCAL app.bot_list = 'resources:read';
SELECT is((SELECT count(*) FROM readable_templates()), 0::bigint, 'installation without template read scope reaches no template through its grants');
SELECT is((SELECT count(*) FROM ledger_assets()), 0::bigint, 'installation without asset read scope reaches no ledger through its grants');
SELECT is((SELECT count(*) FROM readable_models()), 0::bigint, 'installation without model read scope reaches no model through its grants');
SET LOCAL app.bot_list = 'resources:read,procedure_templates:read,assets:read,asset_models:read';
SELECT is((SELECT count(*) FROM readable_templates() WHERE id = 'c0000000-0000-7000-8000-000000000002'), 1::bigint, 'installation with template read scope reaches the granted template');
SELECT is((SELECT count(*) FROM ledger_assets() WHERE id = 'e0000000-0000-7000-8000-000000000001'), 1::bigint, 'installation with asset read scope reaches the granted ledger');
SELECT is((SELECT count(*) FROM readable_models() WHERE id = 'a0000000-0000-7000-8000-000000000001'), 1::bigint, 'installation with model read scope reaches the granted model');
SET LOCAL app.bot_list = 'resources:read,procedures:read,procedure_templates:read,procedure_assets:read,procedure_template_step_alternatives:read';
SET ROLE authenticated;

RESET ROLE;
INSERT INTO app_blocks (app_namespace_id, app_id) VALUES (:'namespace', :'application');
SET ROLE bot_installation;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'app block hides installation models');
SET ROLE delegated;
SELECT is((SELECT count(*) FROM asset_models), 0::bigint, 'app block hides delegated models');
RESET ROLE;
SELECT set_config('app.installation_namespace_id', '', true), set_config('app.installation_id', '', true);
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
