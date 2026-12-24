setup
{
  INSERT INTO users (id, owned_namespace_id) VALUES ('10000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001');
  SET app.user_id = '10000000-0000-7000-8000-000000000001';
  BEGIN;
  INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000001');
  INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
  INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000001', 'active');
  COMMIT;
  BEGIN;
  INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
  COMMIT;
  BEGIN;
  INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  SELECT '30000000-0000-7000-8000-000000000001'::uuid, id::uuid, '30000000-0000-7000-8000-000000000001'::uuid, '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001'::uuid, '50000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000001', 'ownable', 'project' FROM (VALUES ('a0000000-0000-7000-8000-000000000001'), ('c0000000-0000-7000-8000-000000000001'), ('c0000000-0000-7000-8000-000000000002'), ('f0000000-0000-7000-8000-000000000001'), ('f0000000-0000-7000-8000-000000000002')) ownable (id);
  INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'sample');
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id) VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'parent', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001');
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id) VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'child', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002');
  INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count) VALUES ('30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', 'sample', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'input', 0, NULL);
  UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000002';
  INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position, optional) VALUES ('30000000-0000-7000-8000-000000000001', '90000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'first step', 1, FALSE);
  INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position) VALUES ('30000000-0000-7000-8000-000000000001', '90000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 0);
  UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000001';
  INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, started_at, performed_by_id) VALUES ('30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'in_progress', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', NULL, NULL, NULL, NULL, NULL, NULL, '2026-01-01 10:00+00', '10000000-0000-7000-8000-000000000001');
  INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, started_at, performed_by_id) VALUES ('30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000002', 'in_progress', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '90000000-0000-7000-8000-000000000001', '2026-01-01 10:00+00', '10000000-0000-7000-8000-000000000001');
  SET LOCAL ROLE authenticated;
  UPDATE procedures SET status_id = 'completed', ended_at = '2026-01-01 10:30+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002';
  COMMIT;
}

session first
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step first_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step first_write { DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE; }
step first_finish { COMMIT; }

session second
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step second_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step second_write { UPDATE procedures SET status_id = 'completed', ended_at = '2026-01-01 11:00+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE; }
step second_finish { COMMIT; }

session observer
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step invariant { SELECT parent.status_id, count(child.id) AS required_runs FROM procedures parent LEFT JOIN procedures child ON (child.parent_procedure_namespace_id, child.parent_procedure_id) = (parent.namespace_id, parent.id) WHERE parent.namespace_id = '30000000-0000-7000-8000-000000000001' AND parent.id = 'f0000000-0000-7000-8000-000000000001' GROUP BY parent.status_id; }

permutation first_begin first_write second_begin second_write first_finish second_finish invariant
