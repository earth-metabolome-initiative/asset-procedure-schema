\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(28);
RESET ROLE;
-- The SQLSTATE a statement fails with, or `accepted`.
CREATE FUNCTION pg_temp.refusal(statement TEXT) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  EXECUTE statement;
  RETURN 'accepted';
EXCEPTION WHEN OTHERS THEN
  RETURN SQLSTATE;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.refusal(TEXT) TO authenticated, bot_installation, delegated;
-- A text variable of `template`, keyed in the caller's namespace and owned by the template's organization.
CREATE FUNCTION pg_temp.text_variable(variable UUID, template UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.value_declarations (namespace_id, id, organization_namespace_id, organization_id, owner_namespace_id, owner_id,
      table_name_id, value_kind_id, storage_id, maximum_length)
    VALUES ((SELECT authz.caller_namespace()), variable, pg_temp.organization_ns(template), pg_temp.organization(template), pg_temp.ns(template),
      template, 'procedure_template_variables', 'text', 'text', 64);
  INSERT INTO public.procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, direction_id,
      organization_namespace_id, organization_id)
    VALUES ((SELECT authz.caller_namespace()), variable, pg_temp.ns(template), template, 'label', 'input', pg_temp.organization_ns(template),
      pg_temp.organization(template));
$$;
GRANT EXECUTE ON FUNCTION pg_temp.text_variable(UUID, UUID) TO authenticated;
SET ROLE authenticated;

-- Rows of a second organization the founder of the first cannot read.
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
SELECT '30000000-0000-7000-8000-000000000002', identifier, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project' FROM unnest(ARRAY['0e000000-0000-7000-8000-000000000001'::uuid, '0e000000-0000-7000-8000-000000000002'::uuid, '0e000000-0000-7000-8000-000000000003'::uuid]) identifier;
INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'physical_asset_models', 'hidden model');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'hidden template', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002');
INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000006', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', 'input', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'input', 0, 1);
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, value_kind_id)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000005', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', 'note', 'text');
SELECT pg_temp.text_variable('0e000000-0000-7000-8000-000000000009', '0e000000-0000-7000-8000-000000000002');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = '0e000000-0000-7000-8000-000000000002';
-- A hidden parent template whose only step runs the hidden template.
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'hidden parent template', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003');
INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', 'hidden step', 0);
INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 0);

-- A published template of the second organization with a variable, which the founder of the first reads and calls.
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'shared callee', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000007');
SELECT pg_temp.text_variable('0e000000-0000-7000-8000-000000000008', '0e000000-0000-7000-8000-000000000007');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = '0e000000-0000-7000-8000-000000000007';
RESET ROLE;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000007', 'ownable', '10000000-0000-7000-8000-000000000001', 'reader');
SET ROLE authenticated;

-- The founder's own rows, each probe naming one hidden row where it names a visible one here.
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
SELECT pg_temp.new_model('0e000000-0000-7000-8000-000000000010', 'physical model', NULL, 'physical_asset_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('0e000000-0000-7000-8000-000000000011', 'digital model', NULL, 'digital_asset_models');
INSERT INTO digital_asset_models (namespace_id, id, organization_namespace_id, organization_id, mime_type) VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000011', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'image/png');
SELECT pg_temp.new_asset('0e000000-0000-7000-8000-000000000020', 'physical asset', '0e000000-0000-7000-8000-000000000010', 'physical_assets');
SELECT pg_temp.new_asset('0e000000-0000-7000-8000-000000000021', 'digital asset', '0e000000-0000-7000-8000-000000000011', 'digital_assets');
SELECT pg_temp.new_template('0e000000-0000-7000-8000-000000000030', 'child template');
SELECT pg_temp.new_slot('0e000000-0000-7000-8000-000000000031', '0e000000-0000-7000-8000-000000000030', 'input', '0e000000-0000-7000-8000-000000000010', 'input', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '0e000000-0000-7000-8000-000000000030';
SELECT pg_temp.new_template('0e000000-0000-7000-8000-000000000032', 'parent template');
SELECT pg_temp.new_slot('0e000000-0000-7000-8000-000000000033', '0e000000-0000-7000-8000-000000000032', 'input', '0e000000-0000-7000-8000-000000000010', 'input', 0, 1);
SELECT pg_temp.new_step('0e000000-0000-7000-8000-000000000034', '0e000000-0000-7000-8000-000000000032', '0e000000-0000-7000-8000-000000000030', 'only', 0);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '0e000000-0000-7000-8000-000000000032';
SELECT pg_temp.new_procedure('0e000000-0000-7000-8000-000000000040', '0e000000-0000-7000-8000-000000000032', 'planned', NULL, NULL);
SELECT pg_temp.create_ownable('0e000000-0000-7000-8000-000000000041');
SELECT pg_temp.create_ownable('0e000000-0000-7000-8000-000000000042');
SELECT pg_temp.create_ownable('0e000000-0000-7000-8000-000000000050');
INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000050', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'physical_asset_models', 'specialised model', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');

SELECT is(pg_temp.refusal($$INSERT INTO physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002')$$),
  '42501', 'G15 a physical asset cannot name a physical model its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id, digital_asset_model_organization_namespace_id, digital_asset_model_organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002')$$),
  '42501', 'G15 a digital asset cannot name a digital model its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_parameter_values
  (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', 'number', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1)$$),
  '42501', 'G15 a parameter value cannot name a template its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_step_parameters
  (step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, value_kind_id, organization_namespace_id, organization_id, number_value)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000034', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'number', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1)$$),
  '42501', 'G15 a step parameter cannot name a child template its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_slot_bindings
  (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id, child_role_id, parent_role_id, child_minimum_count, child_maximum_count, organization_namespace_id, organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000034', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000031', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000033', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'input', 'input', 1, NULL, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$),
  '42501', 'G15 a slot binding cannot name a child template its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_slot_bindings
  (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id, child_role_id, parent_role_id, child_minimum_count, child_maximum_count, organization_namespace_id, organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000034', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000031', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000030', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000033', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', 'input', 'input', 1, NULL, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$),
  '42501', 'G15 a slot binding cannot name a parent slot model its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_assets (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000060', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000033', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', 'input', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001')$$),
  '42501', 'G15 a procedure asset cannot name a template its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_assets (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, parent_procedure_asset_namespace_id, parent_procedure_asset_id, parent_procedure_namespace_id, parent_procedure_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000061', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000033', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', 'input', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000010', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000098', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000097')$$),
  '23503', 'G15 a procedure asset naming a parent procedure asset no row of its organization holds fails on the key');
SELECT is(pg_temp.refusal($$INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000030', 'planned', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000034', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000040')$$),
  '42501', 'G15 a step run cannot name a parent template its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position)
  VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', 'probe step', 1)$$),
  '42501', 'G15 a step cannot name a parent template its writer cannot read, where a hidden step holds its key');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position)
  VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', 'probe step', 1)$$),
  '42501', 'G15 a step cannot name a parent template its writer cannot read, where no step holds its key');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_derived_variables (variable_namespace_id, variable_id, resource_namespace_id, resource_id,
      organization_namespace_id, organization_id, catalog_function_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'sample_minimum')$$),
  '42501', 'a derived variable cannot be keyed under a template its writer cannot read, before its key meets a hidden row');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position)
  VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1)$$),
  '42501', 'G15 an alternative cannot name a parent template its writer cannot read, where a hidden alternative holds its key');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position)
  VALUES ('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1)$$),
  '42501', 'G15 an alternative cannot name a parent template its writer cannot read, where no alternative holds its key');
SELECT is(pg_temp.refusal($$INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, started_at, performed_by_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000042', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', 'in_progress', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000042', now(), '10000000-0000-7000-8000-000000000002')$$),
  '42501', 'G15 a procedure cannot name a performer its writer cannot read');
SELECT is(pg_temp.refusal($$INSERT INTO asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id, parent_model_namespace_id, parent_model_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000050', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000001')$$),
  '42501', 'authenticated cannot write model closure rows');
SELECT lives_ok($$INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, started_at, performed_by_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000042', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedures', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000032', 'in_progress', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000042', now(), authz.caller_id())$$, 'G15 a procedure still names its writer as performer');

-- A parent template of the founder whose step calls the shared callee, and the binding of the callee's variable.
SELECT pg_temp.new_template('0e000000-0000-7000-8000-000000000070', 'caller of the shared callee');
SELECT pg_temp.text_variable('0e000000-0000-7000-8000-000000000071', '0e000000-0000-7000-8000-000000000070');
SELECT pg_temp.new_step('0e000000-0000-7000-8000-000000000072', '0e000000-0000-7000-8000-000000000070', '0e000000-0000-7000-8000-000000000007', 'call', 0);
CREATE FUNCTION pg_temp.bind_shared_callee() RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_call_bindings (namespace_id, id, organization_namespace_id, organization_id,
      step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id,
      child_template_organization_namespace_id, child_template_organization_id, child_variable_namespace_id, child_variable_id, child_direction_id,
      child_has_asset_model, child_has_role, parent_variable_namespace_id, parent_variable_id, child_value_kind_id, parent_value_kind_id)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000073', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000072',
      '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000070', '30000000-0000-7000-8000-000000000002',
      '0e000000-0000-7000-8000-000000000007', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002',
      '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000008', 'input', FALSE, FALSE, '30000000-0000-7000-8000-000000000001',
      '0e000000-0000-7000-8000-000000000071', 'text', 'text');
$$;
GRANT EXECUTE ON FUNCTION pg_temp.bind_shared_callee() TO authenticated;
SAVEPOINT shared_callee;
SELECT lives_ok('SELECT pg_temp.bind_shared_callee()',
  'T661 T662 a binding names a callee its writer reads, of an organization that does not block its writer');
ROLLBACK TO shared_callee;
RESET ROLE;
DELETE FROM user_grants WHERE resource_id = '0e000000-0000-7000-8000-000000000007' AND user_id = '10000000-0000-7000-8000-000000000001';
SET ROLE authenticated;
SELECT throws_ok('SELECT pg_temp.bind_shared_callee()', '42501',
  'new row violates row-level security policy for table "procedure_template_call_bindings"', 'T661 a binding cannot name a callee its writer cannot read');
ROLLBACK TO shared_callee;
RESET ROLE;
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000002', '10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
SELECT throws_ok('SELECT pg_temp.bind_shared_callee()', '42501',
  'new row violates row-level security policy for table "procedure_template_call_bindings"', 'T662 a binding cannot name a callee of an organization blocking its writer');
ROLLBACK TO shared_callee;

-- Probes naming the variable of the hidden template, or a variable no row holds.
CREATE FUNCTION pg_temp.require_origin(variable UUID) RETURNS TEXT LANGUAGE sql AS $$
  SELECT format($statement$INSERT INTO procedure_template_origin_requirements (namespace_id, id, organization_namespace_id, organization_id,
      procedure_template_namespace_id, procedure_template_id, input_variable_namespace_id, input_variable_id, required_template_namespace_id, required_template_id,
      required_variable_namespace_id, required_variable_id, presence_id, range_enforcement_id)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000075', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000070',
      '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000071', '30000000-0000-7000-8000-000000000002',
      '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002', %L, 'required', 'strict'); SET CONSTRAINTS ALL IMMEDIATE$statement$, variable)
$$;
GRANT EXECUTE ON FUNCTION pg_temp.require_origin(UUID) TO authenticated;
CREATE FUNCTION pg_temp.value_of(declaration UUID) RETURNS TEXT LANGUAGE sql AS $$
  SELECT format($statement$INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id,
      table_name_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, value_kind_id, storage_id, text_value)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000076', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000070',
      'procedure_template_argument_values', '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002',
      '30000000-0000-7000-8000-000000000002', %L, 'text', 'text', 'probe'); SET CONSTRAINTS ALL IMMEDIATE$statement$, declaration)
$$;
GRANT EXECUTE ON FUNCTION pg_temp.value_of(UUID) TO authenticated;
SELECT throws_ok(pg_temp.require_origin('0e000000-0000-7000-8000-000000000009'), '42501', 'new row violates row-level security policy for table "procedure_template_origin_requirements"',
  'T480 T663 an origin requirement cannot name a variable of a template its writer cannot read');
SELECT throws_ok(pg_temp.require_origin('0e000000-0000-7000-8000-000000000099'), '42501', 'new row violates row-level security policy for table "procedure_template_origin_requirements"',
  'T663 an origin requirement naming a variable no row holds fails as one naming a hidden variable');
SELECT throws_ok(pg_temp.value_of('0e000000-0000-7000-8000-000000000009'), '42501', 'new row violates row-level security policy for table "values"',
  'T664 a value cannot name a declaration its writer cannot read');
SELECT throws_ok(pg_temp.value_of('0e000000-0000-7000-8000-000000000099'), '42501', 'new row violates row-level security policy for table "values"',
  'T664 a value naming a declaration no row holds fails as one naming a hidden declaration');
SELECT pg_temp.create_ownable('0e000000-0000-7000-8000-000000000074');
SELECT is(pg_temp.refusal($$INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, name, version, previous_version_namespace_id, previous_version_id, previous_version, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000074', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'procedure_templates',
      'hidden template', 2, '30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', 1, '30000000-0000-7000-8000-000000000002',
      '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000074'); SET CONSTRAINTS ALL IMMEDIATE$$),
  '23503', 'a new version cannot follow a version of another organization, which its key to the previous version refuses');
SET CONSTRAINTS ALL DEFERRED;
RESET ROLE;
-- A fork of the founder's child template, whose template row each probe below writes.
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000077', '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000030',
    '10000000-0000-7000-8000-000000000001', 'fork', 'ownable');
-- A fork of the same template the second user made, which the founder holds no grant on.
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000078', '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000030',
    '10000000-0000-7000-8000-000000000002', 'fork', 'ownable');
-- The SQLSTATE a fork naming `live` in project `project` fails with before its deferred keys run, or `accepted`, undoing the fork either way.
CREATE FUNCTION pg_temp.fork_of(live_namespace UUID, live UUID, project_namespace UUID, project UUID) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO public.procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id, kind)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000077', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', project_namespace, project, 'procedure_templates', 'fork probe',
      '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000077', live_namespace, live, 'fork');
  RAISE EXCEPTION USING ERRCODE = 'P0001';
EXCEPTION WHEN OTHERS THEN
  RETURN CASE SQLSTATE WHEN 'P0001' THEN 'accepted' ELSE SQLSTATE END;
END
$$;
GRANT EXECUTE ON FUNCTION pg_temp.fork_of(UUID, UUID, UUID, UUID) TO authenticated;
SET ROLE authenticated;
SELECT is(pg_temp.fork_of('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002',
  '50000000-0000-7000-8000-000000000002'), '42501',
  'a fork cannot name a live template of another organization in that template''s project, before its deferred key to the live template runs');
SELECT is(pg_temp.fork_of('30000000-0000-7000-8000-000000000002', '0e000000-0000-7000-8000-000000000099', '30000000-0000-7000-8000-000000000002',
  '50000000-0000-7000-8000-000000000002'), '42501',
  'a fork naming a live template no row holds fails as one naming a hidden live template');
SELECT is(pg_temp.fork_of('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000078', '30000000-0000-7000-8000-000000000001',
  '0e000000-0000-7000-8000-000000000030'), '42501',
  'a fork cannot name, as its live template, a hidden fork of its own organization with that fork''s template as project');
SELECT * FROM finish();
ROLLBACK;
