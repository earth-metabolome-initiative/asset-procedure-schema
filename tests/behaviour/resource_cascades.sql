\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT no_plan();

INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000004', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
SELECT pg_temp.new_model('ac000000-0000-7000-8000-000000000001', 'item', NULL, 'physical_asset_models');
SELECT pg_temp.new_model('ac000000-0000-7000-8000-000000000002', 'box', NULL, 'container_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
  ('30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.create_ownable('8c000000-0000-7000-8000-000000000001');
INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, quantity) VALUES ('30000000-0000-7000-8000-000000000001', '8c000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1);
SELECT pg_temp.new_template('cc000000-0000-7000-8000-000000000001', 'placement');
SELECT pg_temp.new_slot('dc000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000001', 'item', 'ac000000-0000-7000-8000-000000000001', 'input', 1, 1);
SELECT pg_temp.new_slot('dc000000-0000-7000-8000-000000000002', 'cc000000-0000-7000-8000-000000000001', 'box', 'ac000000-0000-7000-8000-000000000002', 'input', 1, 1);
UPDATE procedure_template_slots SET placed_into_slot_namespace_id = '30000000-0000-7000-8000-000000000001', placed_into_slot_id = 'dc000000-0000-7000-8000-000000000002' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'dc000000-0000-7000-8000-000000000001';
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001';
SELECT pg_temp.new_asset('bc000000-0000-7000-8000-000000000001', 'item', 'ac000000-0000-7000-8000-000000000001', 'physical_assets');
SELECT pg_temp.new_asset('bc000000-0000-7000-8000-000000000002', 'box', 'ac000000-0000-7000-8000-000000000002', 'containers');
INSERT INTO physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'bc000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
  ('30000000-0000-7000-8000-000000000001', 'bc000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO containers (namespace_id, id, organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'bc000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_procedure('fc000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000001', 'in_progress', NULL, NULL);
UPDATE procedures SET started_at = now() - interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001';
SELECT pg_temp.bind('9c000000-0000-7000-8000-000000000001', 'fc000000-0000-7000-8000-000000000001', 'dc000000-0000-7000-8000-000000000001', 'bc000000-0000-7000-8000-000000000001');
SELECT pg_temp.bind('9c000000-0000-7000-8000-000000000002', 'fc000000-0000-7000-8000-000000000001', 'dc000000-0000-7000-8000-000000000002', 'bc000000-0000-7000-8000-000000000002');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT ok((SELECT in_use FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001'), 'placement freezes the compatibility rule');

SELECT throws_ok($$UPDATE procedures SET organization_namespace_id = organization_namespace_id, organization_id = organization_id WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'$$, '42501', NULL, 'authenticated cannot update organization metadata');
SELECT throws_ok($$UPDATE procedures SET project_namespace_id = project_namespace_id, project_id = project_id WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'$$, '42501', NULL, 'authenticated cannot update project metadata');
SELECT throws_ok($$UPDATE procedure_templates SET archived = TRUE WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001'$$, '42501', NULL, 'authenticated cannot update archive metadata');
SELECT throws_ok($$UPDATE container_compatibility_rules SET contained_asset_model_archived = TRUE WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001'$$, '42501', NULL, 'authenticated cannot update reference archive metadata');
SELECT throws_ok($$UPDATE procedure_templates SET kind = DEFAULT WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001'$$, '42501', NULL, 'authenticated cannot update resource kind metadata');

SAVEPOINT archive_project;
SELECT lives_ok($$UPDATE resources SET archived_at = now() WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '50000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$$, 'project archival cascades through frozen business rows');
SELECT is((SELECT archived FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'), TRUE, 'completed procedure inherits project archival');
SELECT is((SELECT archived FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001'), TRUE, 'published template inherits project archival');
SELECT results_eq($$SELECT archived FROM procedure_template_slots WHERE procedure_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_template_id = 'cc000000-0000-7000-8000-000000000001' ORDER BY id$$, $$VALUES (TRUE), (TRUE)$$, 'published slots inherit project archival');
SELECT is((SELECT archived FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001'), TRUE, 'used compatibility rule inherits project archival');
SELECT is_empty($$UPDATE procedures SET started_at = started_at - interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001' RETURNING id$$, 'archived completed procedure refuses business updates');
SELECT is_empty($$UPDATE procedure_templates SET name = 'changed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001' RETURNING id$$, 'archived published template refuses business updates');
SELECT is_empty($$UPDATE procedure_template_slots SET name = 'changed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'dc000000-0000-7000-8000-000000000001' RETURNING id$$, 'archived published slot refuses business updates');
SELECT is_empty($$UPDATE container_compatibility_rules SET quantity = 2 WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001' RETURNING id$$, 'archived used rule refuses business updates');
ROLLBACK TO archive_project;

SELECT lives_ok($$UPDATE resource_moves SET parent_namespace_id = '30000000-0000-7000-8000-000000000001', parent_id = '50000000-0000-7000-8000-000000000004'
WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id IN ('ac000000-0000-7000-8000-000000000002', '8c000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000001', 'fc000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE$$, 'moving frozen resources cascades their project metadata');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($$SELECT project_namespace_id, project_id FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'
UNION ALL SELECT project_namespace_id, project_id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001'
UNION ALL SELECT project_namespace_id, project_id FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001'$$,
$$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, '50000000-0000-7000-8000-000000000004'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, '50000000-0000-7000-8000-000000000004'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, '50000000-0000-7000-8000-000000000004'::uuid)$$, 'frozen rows retain the destination project');
SELECT throws_ok($$UPDATE procedures SET started_at = started_at - interval '1 hour' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'moved completed procedure keeps its business fields frozen');
SELECT throws_ok($$UPDATE procedure_templates SET name = 'changed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'moved published template stays frozen');
SELECT throws_ok($$UPDATE procedure_template_slots SET name = 'changed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'dc000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'moved published template keeps its slots frozen');
SELECT throws_ok($$UPDATE container_compatibility_rules SET quantity = 2 WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '8c000000-0000-7000-8000-000000000001'$$, '23514', NULL, 'moved used rule stays frozen');
SELECT lives_ok($$UPDATE procedures SET note = 'completion note' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'$$, 'moved completed procedure permits its note update');
SELECT is((SELECT note FROM procedures WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'fc000000-0000-7000-8000-000000000001'), 'completion note', 'completed procedure stores its note after moving');

SELECT pg_temp.new_model('ac000000-0000-7000-8000-000000000003', 'deletable box', NULL, 'container_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$DELETE FROM container_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'$$, '42501', NULL, 'authenticated cannot delete a leaf subtype directly');
SELECT throws_ok($$DELETE FROM physical_asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'$$, '42501', NULL, 'authenticated cannot delete an intermediate subtype directly');
SELECT throws_ok($$DELETE FROM asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'$$, '42501', NULL, 'authenticated cannot delete a base subtype directly');
SELECT lives_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'; SET CONSTRAINTS ALL IMMEDIATE$$, 'resource admin deletes the complete model chain');
RESET ROLE;
SELECT is_empty($$
  SELECT id FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'
  UNION ALL SELECT id FROM asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'
  UNION ALL SELECT id FROM physical_asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'
  UNION ALL SELECT id FROM container_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ac000000-0000-7000-8000-000000000003'
$$, 'resource deletion leaves no model subtype rows');
SET ROLE authenticated;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_template('cc000000-0000-7000-8000-000000000020', 'cascade child');
SELECT pg_temp.new_slot('dc000000-0000-7000-8000-000000000020', 'cc000000-0000-7000-8000-000000000020', 'item', 'ac000000-0000-7000-8000-000000000001', 'input', 1, 1);
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, value_kind_id, quantity_kind_id, required)
VALUES ('30000000-0000-7000-8000-000000000001', '7c000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000020', 'target mass', 'number', 'mass', FALSE);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000020';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_template('cc000000-0000-7000-8000-000000000021', 'cascade parent');
SELECT pg_temp.new_slot('dc000000-0000-7000-8000-000000000021', 'cc000000-0000-7000-8000-000000000021', 'item', 'ac000000-0000-7000-8000-000000000001', 'input', 1, 1);
SELECT pg_temp.new_step('ec000000-0000-7000-8000-000000000020', 'cc000000-0000-7000-8000-000000000021', 'cc000000-0000-7000-8000-000000000020', 'first', 0);
SELECT pg_temp.new_step('ec000000-0000-7000-8000-000000000021', 'cc000000-0000-7000-8000-000000000021', 'cc000000-0000-7000-8000-000000000020', 'second', 1);
SELECT pg_temp.new_edge('ec000000-0000-7000-8000-000000000020', 'ec000000-0000-7000-8000-000000000021');
SELECT pg_temp.new_binding('ec000000-0000-7000-8000-000000000020', 'dc000000-0000-7000-8000-000000000020', 'dc000000-0000-7000-8000-000000000021');
INSERT INTO procedure_template_step_parameters (step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, value_kind_id, organization_namespace_id, organization_id, number_value)
VALUES ('30000000-0000-7000-8000-000000000001', 'ec000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '7c000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'number', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 0.5);
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000021', 'ownable', '10000000-0000-7000-8000-000000000002', 'writer');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SAVEPOINT writer_step_deletion;
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT is_empty($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000021' RETURNING id$$, 'template writer cannot delete its resource');
SELECT results_eq($$DELETE FROM procedure_template_steps WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'ec000000-0000-7000-8000-000000000021' RETURNING id$$, $$VALUES ('ec000000-0000-7000-8000-000000000021'::uuid)$$, 'writer can delete a draft step before deferred checks');
SELECT throws_ok($$SET CONSTRAINTS ALL IMMEDIATE$$, '23503', NULL, 'step deletion with an edge fails the deferred check');
SELECT results_eq($$DELETE FROM procedure_template_step_edges WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021' RETURNING successor_step_id$$, $$VALUES ('ec000000-0000-7000-8000-000000000021'::uuid)$$, 'writer explicitly deletes the dependent edge');
SELECT results_eq($$DELETE FROM procedure_template_step_alternatives WHERE step_namespace_id = '30000000-0000-7000-8000-000000000001' AND step_id = 'ec000000-0000-7000-8000-000000000021' RETURNING step_id$$, $$VALUES ('ec000000-0000-7000-8000-000000000021'::uuid)$$, 'writer explicitly deletes the alternative of the step');
SELECT lives_ok($$SET CONSTRAINTS ALL IMMEDIATE$$, 'step deletion passes deferred checks after edge deletion');
ROLLBACK TO writer_step_deletion;
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
SET CONSTRAINTS ALL DEFERRED;

SELECT is((SELECT count(*) FROM procedure_template_step_edges WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'), 1::bigint, 'template owns an edge before deletion');
SELECT is((SELECT count(*) FROM procedure_template_slot_bindings WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'), 1::bigint, 'template owns a binding before deletion');
SELECT is((SELECT count(*) FROM procedure_template_step_parameters WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'), 1::bigint, 'template owns a step parameter before deletion');
SELECT lives_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000021'; SET CONSTRAINTS ALL IMMEDIATE$$, 'resource admin deletes a template with dependent members');
RESET ROLE;
SELECT is_empty($$SELECT id FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000021'$$, 'template resource is deleted');
SELECT is_empty($$SELECT id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000021'$$, 'template subtype is deleted');
SELECT is_empty($$SELECT id FROM procedure_template_steps WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'$$, 'template deletion removes its steps');
SELECT is_empty($$SELECT id FROM procedure_template_slots WHERE procedure_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_template_id = 'cc000000-0000-7000-8000-000000000021'$$, 'template deletion removes its slots');
SELECT is_empty($$SELECT predecessor_step_id FROM procedure_template_step_edges WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'$$, 'template deletion removes its edges');
SELECT is_empty($$SELECT step_id FROM procedure_template_slot_bindings WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'$$, 'template deletion removes its slot bindings');
SELECT is_empty($$SELECT step_id FROM procedure_template_step_parameters WHERE parent_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND parent_template_id = 'cc000000-0000-7000-8000-000000000021'$$, 'template deletion removes its step parameters');
SELECT results_eq($$SELECT id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000020'$$, $$VALUES ('cc000000-0000-7000-8000-000000000020'::uuid)$$, 'template deletion preserves its child template');
SELECT results_eq($$SELECT id FROM procedure_template_parameters WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '7c000000-0000-7000-8000-000000000020'$$, $$VALUES ('7c000000-0000-7000-8000-000000000020'::uuid)$$, 'template deletion preserves the child parameter definition');
SET ROLE authenticated;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_template('cc000000-0000-7000-8000-000000000022', 'disposal cascade', 'disposal_procedure_templates');
SELECT pg_temp.new_slot('dc000000-0000-7000-8000-000000000022', 'cc000000-0000-7000-8000-000000000022', 'disposed item', 'ac000000-0000-7000-8000-000000000001', 'consumed', 1, 1);
INSERT INTO disposal_procedure_templates (namespace_id, id, organization_namespace_id, organization_id, disposed_asset_slot_namespace_id, disposed_asset_slot_id, disposed_asset_model_namespace_id, disposed_asset_model_id, disposed_asset_model_organization_namespace_id, disposed_asset_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'dc000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000022', 'ownable', '10000000-0000-7000-8000-000000000002', 'writer');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
-- The key is read as the owner, since the policy refuses a row of an organization its writer holds no role in.
RESET ROLE;
SELECT throws_ok($$
  INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count)
  VALUES ('30000000-0000-7000-8000-000000000001', 'dc000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000001', 'cc000000-0000-7000-8000-000000000022', 'wrong organization', '30000000-0000-7000-8000-000000000001', 'ac000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'input', 1, 1)
$$, '23503', NULL, 'slot organization must match its template before deferred checks');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT throws_ok($$
  DELETE FROM procedure_template_slots WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'dc000000-0000-7000-8000-000000000022';
  SET CONSTRAINTS ALL IMMEDIATE
$$, '23503', NULL, 'writer cannot leave a typed template without its named slot');
RESET ROLE;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
SELECT lives_ok($$
  DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000022';
  SET CONSTRAINTS ALL IMMEDIATE
$$, 'resource deletion removes a typed template and its named slot');
RESET ROLE;
SELECT is_empty($$
  SELECT id FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000022'
  UNION ALL SELECT id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000022'
  UNION ALL SELECT id FROM disposal_procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'cc000000-0000-7000-8000-000000000022'
  UNION ALL SELECT id FROM procedure_template_slots WHERE procedure_template_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_template_id = 'cc000000-0000-7000-8000-000000000022'
$$, 'typed template deletion leaves no resource, subtype or slot');
SET ROLE authenticated;
SELECT * FROM finish();
ROLLBACK;
