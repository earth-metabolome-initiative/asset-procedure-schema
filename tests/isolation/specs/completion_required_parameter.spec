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
  FROM (VALUES ('a0000000-0000-7000-8000-000000000001'),
    ('c0000000-0000-7000-8000-000000000001'), ('f0000000-0000-7000-8000-000000000001')) ownable (id);
  INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'asset_models', 'sample');
  INSERT INTO asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id, parent_model_namespace_id, parent_model_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', NULL, NULL);
  INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates', 'weigh');
  INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, role_id, minimum_count, maximum_count)
  VALUES ('30000000-0000-7000-8000-000000000001', 'd0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'weighed', '30000000-0000-7000-8000-000000000001', 'a0000000-0000-7000-8000-000000000001', 'input', 0, 1);
  INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, value_kind_id, quantity_kind_id, required)
  VALUES ('30000000-0000-7000-8000-000000000001', '71000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'mass', 'number', 'mass', TRUE);
  UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c0000000-0000-7000-8000-000000000001';
  INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, started_at, performed_by_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures',
    '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'in_progress', '30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '2026-01-01 10:00+00', '10000000-0000-7000-8000-000000000001');
  INSERT INTO procedure_parameter_values (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value)
  VALUES ('30000000-0000-7000-8000-000000000001', 'f0000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '71000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c0000000-0000-7000-8000-000000000001', 'number',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 0.5);
  COMMIT;
}

session first
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE app; }
step first_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step first_unrecord { DELETE FROM procedure_parameter_values WHERE procedure_namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure_id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE; }
step first_finish { COMMIT; }

session second
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE app; }
step second_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step second_complete { UPDATE procedures SET status_id = 'completed', ended_at = '2026-01-01 11:00+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f0000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE; }
step second_finish { COMMIT; }

session observer
setup { SET statement_timeout = '20s'; SET app.user_id = '10000000-0000-7000-8000-000000000001'; SET ROLE app; }
step invariant { SELECT procedure.status_id, (SELECT count(*) FROM procedure_parameter_values recorded WHERE recorded.procedure_namespace_id = '30000000-0000-7000-8000-000000000001' AND (recorded.procedure_namespace_id, recorded.procedure_id) = (procedure.namespace_id, procedure.id)) AS values FROM procedures procedure WHERE procedure.namespace_id = '30000000-0000-7000-8000-000000000001' AND procedure.id = 'f0000000-0000-7000-8000-000000000001'; }

permutation first_begin first_unrecord second_begin second_complete first_finish second_finish invariant
