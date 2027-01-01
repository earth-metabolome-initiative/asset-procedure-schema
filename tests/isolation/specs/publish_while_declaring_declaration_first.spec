# T91, T558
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
  SELECT '30000000-0000-7000-8000-000000000001'::uuid, id::uuid, '30000000-0000-7000-8000-000000000001'::uuid, '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001'::uuid, '50000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000001', 'ownable', 'project'
  FROM (VALUES ('a0000000-0000-7000-8000-000000000001'), ('c0000000-0000-7000-8000-000000000001')) ownable (id);
  INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'sample');
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'weigh', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001');
  INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count)
  VALUES ('30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'weighed', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'input', 1, 1);
  COMMIT;
}

session first
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step first_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step first_write { INSERT INTO value_declarations (namespace_id, id, organization_namespace_id, organization_id, owner_namespace_id, owner_id, table_name_id, value_kind_id, storage_id) VALUES ('30000000-0000-7000-8000-000000000001', 'b1000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'procedure_template_variables', 'boolean', 'boolean'); INSERT INTO procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, direction_id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', 'b1000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'weighed twice', 'input', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'); }
step first_finish { COMMIT; }

session second
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step second_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step second_write { UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE; }
step second_finish { COMMIT; }

session observer
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE authenticated; }
step invariant { SELECT template.state_id, (SELECT count(*) FROM procedure_template_variables variable WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template.namespace_id, template.id)) AS variables FROM procedure_templates template WHERE (template.namespace_id, template.id) = ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001'); }

permutation first_begin first_write second_begin second_write first_finish second_finish invariant
