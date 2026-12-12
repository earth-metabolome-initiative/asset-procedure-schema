\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
RESET ROLE;
-- Stable identities for the decision source fixture.
CREATE FUNCTION pg_temp.source_id(number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE STRICT AS $$
  SELECT format('ab000000-0000-7000-8000-%s', lpad(number::text, 12, '0'))::uuid
$$;
-- Declares a column reading from the weighing step.
CREATE FUNCTION pg_temp.column_variable(number INTEGER, column_name TEXT, kind TEXT, asset_slot INTEGER DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_decision_variables (namespace_id, id, organization_namespace_id, organization_id,
    step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, name, value_kind_id,
    source_step_namespace_id, source_step_id, source_template_namespace_id, source_template_id, source_template_organization_namespace_id, source_template_organization_id,
    reading_column_name, source_slot_namespace_id, source_slot_id, asset_column_name)
  SELECT step.namespace_id, pg_temp.source_id(number), step.organization_namespace_id, step.organization_id,
    step.namespace_id, step.id, step.parent_template_namespace_id, step.parent_template_id, format('reading_%s', number), kind,
    step.namespace_id, pg_temp.source_id(31), step.namespace_id, pg_temp.source_id(11), step.organization_namespace_id, step.organization_id,
    CASE WHEN asset_slot IS NULL THEN column_name END,
    CASE WHEN asset_slot IS NOT NULL THEN step.namespace_id END, pg_temp.source_id(asset_slot),
    CASE WHEN asset_slot IS NOT NULL THEN column_name END
  FROM public.procedure_template_steps step WHERE step.id = pg_temp.source_id(32);
$$;
-- Records a choice input with its declared kind.
CREATE FUNCTION pg_temp.source_choice_input(variable INTEGER, number_read DOUBLE PRECISION, text_read TEXT, boolean_read BOOLEAN) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_asset_choice_inputs (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id,
    step_namespace_id, step_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id,
    value_kind_id, number_value, text_value, boolean_value)
  SELECT run.namespace_id, run.id, run.namespace_id, pg_temp.source_id(61), run.step_namespace_id, run.step_id,
    declared.namespace_id, declared.id, run.organization_namespace_id, run.organization_id,
    declared.value_kind_id, number_read, text_read, boolean_read
  FROM public.procedures run CROSS JOIN public.procedure_template_decision_variables declared
  WHERE run.id = pg_temp.source_id(53) AND declared.id = pg_temp.source_id(variable);
$$;
-- Records an outcome input with its declared kind.
CREATE FUNCTION pg_temp.source_outcome_input(variable INTEGER, number_read DOUBLE PRECISION, text_read TEXT, boolean_read BOOLEAN) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_asset_outcome_inputs (parent_procedure_namespace_id, parent_procedure_id,
    step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration,
    variable_namespace_id, variable_id, organization_namespace_id, organization_id, value_kind_id, number_value, text_value, boolean_value)
  SELECT declared.namespace_id, pg_temp.source_id(51), declared.step_namespace_id, declared.step_id,
    declared.namespace_id, pg_temp.source_id(61), 1, declared.namespace_id, declared.id,
    declared.organization_namespace_id, declared.organization_id, declared.value_kind_id, number_read, text_read, boolean_read
  FROM public.procedure_template_decision_variables declared WHERE declared.id = pg_temp.source_id(variable);
$$;
GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA pg_temp TO authenticated;
SET ROLE authenticated;
SELECT no_plan();
SELECT pg_temp.new_model(pg_temp.source_id(1), 'sample', NULL, 'physical_asset_models');
SELECT pg_temp.new_model(pg_temp.source_id(2), 'balance', NULL, 'weighing_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
  SELECT namespace_id, id, organization_namespace_id, organization_id FROM asset_models WHERE id IN (pg_temp.source_id(1), pg_temp.source_id(2));
INSERT INTO weighing_device_models (namespace_id, id, organization_namespace_id, organization_id)
  SELECT namespace_id, id, organization_namespace_id, organization_id FROM asset_models WHERE id = pg_temp.source_id(2);
SELECT pg_temp.new_asset(pg_temp.source_id(3), 'sample label', pg_temp.source_id(1), 'physical_assets');
SELECT pg_temp.new_asset(pg_temp.source_id(4), 'balance', pg_temp.source_id(2), 'weighing_devices');
INSERT INTO physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id)
  SELECT namespace_id, id, organization_namespace_id, organization_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id FROM assets WHERE id IN (pg_temp.source_id(3), pg_temp.source_id(4));
INSERT INTO weighing_devices (namespace_id, id, organization_namespace_id, organization_id, weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id)
  SELECT namespace_id, id, organization_namespace_id, organization_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id FROM assets WHERE id = pg_temp.source_id(4);
SELECT pg_temp.new_template(pg_temp.source_id(11), 'weigh', 'weighing_procedure_templates');
SELECT pg_temp.new_template(pg_temp.source_id(12), 'decide');
SELECT pg_temp.new_template(pg_temp.source_id(13), 'fallback');
SELECT pg_temp.new_template(pg_temp.source_id(14), 'parent');
SELECT pg_temp.new_slot(pg_temp.source_id(21), pg_temp.source_id(11), 'sample', pg_temp.source_id(1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(22), pg_temp.source_id(11), 'balance', pg_temp.source_id(2), 'instrument', 1, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(27), pg_temp.source_id(11), 'optional_sample', pg_temp.source_id(1), 'input', 0, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(23), pg_temp.source_id(12), 'sample', pg_temp.source_id(1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(24), pg_temp.source_id(13), 'sample', pg_temp.source_id(1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(25), pg_temp.source_id(14), 'sample', pg_temp.source_id(1), 'input', 1, 1);
SELECT pg_temp.new_slot(pg_temp.source_id(26), pg_temp.source_id(14), 'balance', pg_temp.source_id(2), 'instrument', 1, 1);
INSERT INTO weighing_procedure_templates (namespace_id, id, organization_namespace_id, organization_id,
  weighed_asset_slot_namespace_id, weighed_asset_slot_id, weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_model_organization_namespace_id, weighed_asset_model_organization_id,
  weighed_with_slot_namespace_id, weighed_with_slot_id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_model_organization_namespace_id, weighed_with_model_organization_id)
  SELECT namespace_id, id, organization_namespace_id, organization_id,
    namespace_id, pg_temp.source_id(21), namespace_id, pg_temp.source_id(1), organization_namespace_id, organization_id,
    namespace_id, pg_temp.source_id(22), namespace_id, pg_temp.source_id(2), organization_namespace_id, organization_id
  FROM procedure_templates WHERE id = pg_temp.source_id(11);
UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.source_id(11), pg_temp.source_id(12), pg_temp.source_id(13));
SELECT pg_temp.new_step(pg_temp.source_id(31), pg_temp.source_id(14), pg_temp.source_id(11), 'weigh', 0);
SELECT pg_temp.new_step(pg_temp.source_id(32), pg_temp.source_id(14), pg_temp.source_id(12), 'decide', 1);
SELECT pg_temp.new_alternative(pg_temp.source_id(32), pg_temp.source_id(13), 1);
UPDATE procedure_template_step_alternatives SET expression = 'reading_41 > 1' WHERE step_id = pg_temp.source_id(32) AND position = 0;
UPDATE procedure_template_steps SET flow_slot_namespace_id = namespace_id, flow_slot_id = pg_temp.source_id(25) WHERE id IN (pg_temp.source_id(31), pg_temp.source_id(32));
UPDATE procedure_template_steps SET repeated = TRUE, decision_expression = 'reading_41 > 1' WHERE id = pg_temp.source_id(32);
SELECT pg_temp.new_edge(pg_temp.source_id(31), pg_temp.source_id(32));
SELECT pg_temp.new_binding(pg_temp.source_id(31), pg_temp.source_id(21), pg_temp.source_id(25));
SELECT pg_temp.new_binding(pg_temp.source_id(31), pg_temp.source_id(22), pg_temp.source_id(26));
SELECT pg_temp.new_binding(pg_temp.source_id(31), pg_temp.source_id(27), pg_temp.source_id(25));
SELECT pg_temp.new_binding(pg_temp.source_id(32), pg_temp.source_id(23), pg_temp.source_id(25));
SELECT pg_temp.new_binding(pg_temp.source_id(32), pg_temp.source_id(24), pg_temp.source_id(25));
SELECT pg_temp.column_variable(41, 'mass_kg', 'number');
SELECT pg_temp.column_variable(42, 'name', 'text', 21);
SELECT pg_temp.column_variable(43, 'archived', 'boolean', 21);
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'missing_column', 'number'); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514', NULL, 'publication rejects a missing typed column');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'mass_kg', 'text'); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514', NULL, 'publication rejects a typed column kind mismatch');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'note', 'text'); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514', NULL, 'publication rejects a nullable reading');
SELECT throws_ok($$DELETE FROM procedure_template_decision_variables WHERE id IN (pg_temp.source_id(42), pg_temp.source_id(43)); DELETE FROM procedure_template_step_edges WHERE predecessor_step_id = pg_temp.source_id(31); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514',
  'procedure template ab000000-0000-7000-8000-000000000014 has a decision variable read from a step that does not precede the decision', 'publication requires typed readings to precede the decision');
SELECT throws_ok($$DELETE FROM procedure_template_decision_variables WHERE id = pg_temp.source_id(41); DELETE FROM procedure_template_step_edges WHERE predecessor_step_id = pg_temp.source_id(31); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514',
  'procedure template ab000000-0000-7000-8000-000000000014 has a decision variable read from a step that does not precede the decision', 'publication requires asset properties to precede the decision');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'name', 'text', 27); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514',
  'procedure template ab000000-0000-7000-8000-000000000014 has a decision column that is absent, optional or of another value kind', 'publication rejects an optional asset property source');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'name', 'number', 21); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514', NULL, 'publication rejects an asset property kind mismatch');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'missing_property', 'text', 21); UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14)$$, '23514', NULL, 'publication rejects a missing asset property');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, NULL, 'text')$$, '23514', NULL, 'a variable needs exactly one source');
SELECT throws_ok($$SELECT pg_temp.column_variable(44, 'name;select', 'text', 21)$$, '23514', NULL, 'column names must be identifiers');
SELECT lives_ok($$UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.source_id(14); SET CONSTRAINTS ALL IMMEDIATE$$, 'typed readings and required asset properties publish');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_procedure(pg_temp.source_id(51), pg_temp.source_id(14), 'in_progress', NULL, NULL);
SELECT pg_temp.bind(pg_temp.source_id(61), pg_temp.source_id(51), pg_temp.source_id(25), pg_temp.source_id(3));
SELECT pg_temp.bind(pg_temp.source_id(62), pg_temp.source_id(51), pg_temp.source_id(26), pg_temp.source_id(4));
SELECT pg_temp.new_procedure(pg_temp.source_id(52), pg_temp.source_id(11), 'in_progress', pg_temp.source_id(51), pg_temp.source_id(31), 1, 'weighing_procedures');
INSERT INTO weighing_procedures (namespace_id, id, organization_namespace_id, organization_id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id, mass_kg)
  SELECT namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, 2.5 FROM procedures WHERE id = pg_temp.source_id(52);
SELECT pg_temp.bind(pg_temp.source_id(63), pg_temp.source_id(52), pg_temp.source_id(21), pg_temp.source_id(3));
SELECT pg_temp.bind(pg_temp.source_id(64), pg_temp.source_id(52), pg_temp.source_id(22), pg_temp.source_id(4));
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = pg_temp.source_id(52);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_procedure(pg_temp.source_id(53), pg_temp.source_id(12), 'in_progress', pg_temp.source_id(51), pg_temp.source_id(32));
SELECT pg_temp.bind(pg_temp.source_id(65), pg_temp.source_id(53), pg_temp.source_id(23), pg_temp.source_id(3));
INSERT INTO procedure_asset_choices (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id,
  step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id,
  flowing_binding_namespace_id, flowing_binding_id, organization_namespace_id, organization_id, proposed_template_namespace_id, proposed_template_id)
  SELECT namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id,
    parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id,
    namespace_id, pg_temp.source_id(61), organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id
  FROM procedures WHERE id = pg_temp.source_id(53);
SELECT throws_ok($$SELECT pg_temp.source_choice_input(41, 9, NULL, NULL)$$, '23514', NULL, 'choice rejects a different typed reading');
SELECT throws_ok($$SELECT pg_temp.source_choice_input(42, NULL, 'wrong label', NULL)$$, '23514', NULL, 'choice rejects a different asset property');
SELECT lives_ok($$SELECT pg_temp.source_choice_input(41, 2.5, NULL, NULL)$$, 'choice accepts the typed reading');
SELECT lives_ok($$SELECT pg_temp.source_choice_input(42, NULL, 'sample label', NULL)$$, 'choice accepts the asset property');
SELECT lives_ok($$SELECT pg_temp.source_choice_input(43, NULL, NULL, FALSE)$$, 'choice accepts a boolean asset property');
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id = pg_temp.source_id(53);
SELECT pg_temp.decide(pg_temp.source_id(51), pg_temp.source_id(32), pg_temp.source_id(61), 1, 'done', pg_temp.source_id(53));
SELECT throws_ok($$SELECT pg_temp.source_outcome_input(41, 9, NULL, NULL)$$, '23514', NULL, 'outcome rejects a different typed reading');
SELECT throws_ok($$SELECT pg_temp.source_outcome_input(42, NULL, 'wrong label', NULL)$$, '23514', NULL, 'outcome rejects a different asset property');
SELECT lives_ok($$SELECT pg_temp.source_outcome_input(41, 2.5, NULL, NULL)$$, 'outcome accepts the typed reading');
SELECT lives_ok($$SELECT pg_temp.source_outcome_input(42, NULL, 'sample label', NULL)$$, 'outcome accepts the asset property');
SELECT lives_ok($$SELECT pg_temp.source_outcome_input(43, NULL, NULL, FALSE)$$, 'outcome accepts a boolean asset property');
SELECT is((SELECT count(*) FROM procedure_outcome_mismatches(pg_temp.ns(pg_temp.source_id(51)), pg_temp.source_id(51))), 0::bigint, 'unchanged readings have no mismatch');
SELECT throws_ok($$UPDATE weighing_procedures SET mass_kg = 3 WHERE id = pg_temp.source_id(52)$$, '23514',
  'procedure ab000000-0000-7000-8000-000000000052 is completed, so it cannot change', 'completed typed readings cannot be corrected');
UPDATE assets SET name = 'corrected label' WHERE id = pg_temp.source_id(3);
SELECT results_eq($$SELECT variable_id FROM procedure_outcome_mismatches(pg_temp.ns(pg_temp.source_id(51)), pg_temp.source_id(51))$$,
  $$SELECT pg_temp.source_id(42)$$, 'a corrected asset property is reported');
SET CONSTRAINTS ALL IMMEDIATE;
SELECT * FROM finish();
ROLLBACK;
