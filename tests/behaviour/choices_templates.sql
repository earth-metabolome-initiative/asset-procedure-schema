\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
RESET ROLE;
-- Names a row of this file by its kind prefix and number.
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
CREATE FUNCTION pg_temp.publish(template UUID) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_templates SET state_id = 'published' WHERE id = template;
$$;
CREATE FUNCTION pg_temp.new_parameter(parameter UUID, template UUID, parameter_name TEXT, required BOOLEAN) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, name, value_kind_id, quantity_kind_id, required)
    VALUES ((SELECT authz.caller_namespace()), parameter, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      pg_temp.ns(template), template, parameter_name, 'number', 'ratio', required);
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.publish(UUID), pg_temp.new_parameter(UUID, UUID, TEXT, BOOLEAN)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(13);

SELECT pg_temp.new_model(pg_temp.u('aa', 1), 'sample', NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- Leaf templates: drying and weighing one or more samples, and minting one sample.
SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'dry');
SELECT pg_temp.new_slot(pg_temp.u('da', 1), pg_temp.u('ca', 1), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 1), pg_temp.u('ca', 1), 'moisture', TRUE);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 2), pg_temp.u('ca', 1), 'colour', FALSE);
SELECT pg_temp.new_template(pg_temp.u('ca', 2), 'dry longer');
SELECT pg_temp.new_slot(pg_temp.u('da', 2), pg_temp.u('ca', 2), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 3), 'weigh');
SELECT pg_temp.new_slot(pg_temp.u('da', 3), pg_temp.u('ca', 3), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 4), 'collect one');
SELECT pg_temp.new_slot(pg_temp.u('da', 4), pg_temp.u('ca', 4), 'sample', pg_temp.u('aa', 1), 'produced', 1, 1);
SELECT pg_temp.publish(pg_temp.u('ca', n)) FROM generate_series(1, 4) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- A drying step with two alternatives, the second lacking the binding the first has.
SELECT pg_temp.new_template(pg_temp.u('ca', 10), 'unbound alternative');
SELECT pg_temp.new_slot(pg_temp.u('da', 10), pg_temp.u('ca', 10), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 10), pg_temp.u('ca', 10), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_alternative(pg_temp.u('ea', 10), pg_temp.u('ca', 2), 1);
UPDATE procedure_template_step_alternatives SET expression = 'true' WHERE step_id = pg_temp.u('ea', 10) AND position = 0;
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 10)), flow_slot_id = pg_temp.u('da', 10) WHERE id = pg_temp.u('ea', 10);
SELECT pg_temp.new_binding(pg_temp.u('ea', 10), pg_temp.u('da', 1), pg_temp.u('da', 10));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 10)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000010 has an alternative that does not bind every slot its step binds',
  'every alternative binds the slots its step binds');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_binding(pg_temp.u('ea', 10), pg_temp.u('da', 2), pg_temp.u('da', 10));
  SELECT pg_temp.publish(pg_temp.u('ca', 10)); SET CONSTRAINTS ALL IMMEDIATE$statement$, 'an alternative step publishes once every alternative binds its slots');
SET CONSTRAINTS ALL DEFERRED;

-- The last alternative is the one taken when no expression holds, so it has none.
SELECT pg_temp.new_template(pg_temp.u('ca', 11), 'guarded fallback');
SELECT pg_temp.new_slot(pg_temp.u('da', 11), pg_temp.u('ca', 11), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 11), pg_temp.u('ca', 11), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_alternative(pg_temp.u('ea', 11), pg_temp.u('ca', 2), 1);
UPDATE procedure_template_step_alternatives SET expression = 'true' WHERE step_id = pg_temp.u('ea', 11);
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 11)), flow_slot_id = pg_temp.u('da', 11) WHERE id = pg_temp.u('ea', 11);
SELECT pg_temp.new_binding(pg_temp.u('ea', 11), pg_temp.u('da', 1), pg_temp.u('da', 11));
SELECT pg_temp.new_binding(pg_temp.u('ea', 11), pg_temp.u('da', 2), pg_temp.u('da', 11));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 11)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000011 has a step whose last alternative carries an expression',
  'the last alternative carries no expression');
SET CONSTRAINTS ALL DEFERRED;

-- Alternatives and repetition decide per asset, so they flow the assets of a parent slot.
SELECT pg_temp.new_template(pg_temp.u('ca', 12), 'alternatives without flow');
SELECT pg_temp.new_slot(pg_temp.u('da', 12), pg_temp.u('ca', 12), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 12), pg_temp.u('ca', 12), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_alternative(pg_temp.u('ea', 12), pg_temp.u('ca', 2), 1);
UPDATE procedure_template_step_alternatives SET expression = 'true' WHERE step_id = pg_temp.u('ea', 12) AND position = 0;
SELECT pg_temp.new_binding(pg_temp.u('ea', 12), pg_temp.u('da', 1), pg_temp.u('da', 12));
SELECT pg_temp.new_binding(pg_temp.u('ea', 12), pg_temp.u('da', 2), pg_temp.u('da', 12));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 12)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000012 has an alternative or repeated step without a flow slot',
  'an alternative step needs a flow slot');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_template(pg_temp.u('ca', 13), 'repetition without flow');
SELECT pg_temp.new_slot(pg_temp.u('da', 13), pg_temp.u('ca', 13), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 13), pg_temp.u('ca', 13), pg_temp.u('ca', 1), 'dry', 0);
UPDATE procedure_template_steps SET repeated = TRUE WHERE id = pg_temp.u('ea', 13);
SELECT pg_temp.new_binding(pg_temp.u('ea', 13), pg_temp.u('da', 1), pg_temp.u('da', 13));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 13)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000013 has an alternative or repeated step without a flow slot',
  'a repeated step needs a flow slot');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($statement$UPDATE procedure_template_steps SET decision_expression = 'moisture > 10' WHERE id = pg_temp.u('ea', 12); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'only a repeated step carries a decision expression');
SET CONSTRAINTS ALL DEFERRED;

-- A repeated drying step deciding on its own iteration's moisture, then weighing.
SELECT pg_temp.new_template(pg_temp.u('ca', 14), 'dry until dry');
SELECT pg_temp.new_slot(pg_temp.u('da', 14), pg_temp.u('ca', 14), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 14), pg_temp.u('ca', 14), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 15), pg_temp.u('ca', 14), pg_temp.u('ca', 3), 'weigh', 1);
SELECT pg_temp.new_edge(pg_temp.u('ea', 14), pg_temp.u('ea', 15));
UPDATE procedure_template_steps SET repeated = TRUE, decision_expression = 'moisture > 10',
    flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 14)), flow_slot_id = pg_temp.u('da', 14) WHERE id = pg_temp.u('ea', 14);
SELECT pg_temp.new_binding(pg_temp.u('ea', 14), pg_temp.u('da', 1), pg_temp.u('da', 14));
SELECT pg_temp.new_binding(pg_temp.u('ea', 15), pg_temp.u('da', 3), pg_temp.u('da', 14));
SELECT pg_temp.new_variable(pg_temp.u('8a', 1), pg_temp.u('ea', 14), 'colour', pg_temp.u('ea', 14), pg_temp.u('7a', 2));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 14)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000014 has a decision variable whose reading is not required',
  'a decision variable reads a required parameter');
SET CONSTRAINTS ALL DEFERRED;
DELETE FROM procedure_template_decision_variables WHERE id = pg_temp.u('8a', 1);
SELECT throws_ok($statement$SELECT pg_temp.new_variable(pg_temp.u('8a', 2), pg_temp.u('ea', 14), 'moisture', pg_temp.u('ea', 15), pg_temp.u('7a', 1));
  SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL,
  'a decision variable reads a parameter of its source step''s template');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_variable(pg_temp.u('8a', 3), pg_temp.u('ea', 14), 'moisture', pg_temp.u('ea', 14), pg_temp.u('7a', 1));
  SELECT pg_temp.publish(pg_temp.u('ca', 14)); SET CONSTRAINTS ALL IMMEDIATE$statement$, 'a repeated step reading its own iteration publishes');
SET CONSTRAINTS ALL DEFERRED;

-- Weighing decides on a reading of a step that does not precede it.
SELECT pg_temp.new_template(pg_temp.u('ca', 15), 'decides before reading');
SELECT pg_temp.new_slot(pg_temp.u('da', 15), pg_temp.u('ca', 15), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 16), pg_temp.u('ca', 15), pg_temp.u('ca', 3), 'weigh', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 17), pg_temp.u('ca', 15), pg_temp.u('ca', 1), 'dry', 1);
UPDATE procedure_template_steps SET repeated = TRUE, decision_expression = 'moisture > 10',
    flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 15)), flow_slot_id = pg_temp.u('da', 15) WHERE id = pg_temp.u('ea', 16);
SELECT pg_temp.new_binding(pg_temp.u('ea', 16), pg_temp.u('da', 3), pg_temp.u('da', 15));
SELECT pg_temp.new_binding(pg_temp.u('ea', 17), pg_temp.u('da', 1), pg_temp.u('da', 15));
SELECT pg_temp.new_variable(pg_temp.u('8a', 4), pg_temp.u('ea', 16), 'moisture', pg_temp.u('ea', 17), pg_temp.u('7a', 1));
SELECT throws_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 15)); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure template ca000000-0000-7000-8000-000000000015 has a decision variable read from a step that does not precede the decision',
  'a decision variable reads a step preceding the decision');
SET CONSTRAINTS ALL DEFERRED;

-- The sample stack: each iteration of the loop produces one sample of the parent's growing slot.
SELECT pg_temp.new_template(pg_temp.u('ca', 16), 'collection event');
SELECT pg_temp.new_slot(pg_temp.u('da', 16), pg_temp.u('ca', 16), 'samples', pg_temp.u('aa', 1), 'produced', 1, NULL);
SELECT pg_temp.new_step(pg_temp.u('ea', 18), pg_temp.u('ca', 16), pg_temp.u('ca', 4), 'collect each', 0);
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 16)), flow_slot_id = pg_temp.u('da', 16) WHERE id = pg_temp.u('ea', 18);
SELECT pg_temp.new_binding(pg_temp.u('ea', 18), pg_temp.u('da', 4), pg_temp.u('da', 16));
SELECT lives_ok($statement$SELECT pg_temp.publish(pg_temp.u('ca', 16)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a step flowing one produced sample per run fills an unbounded stack');
SET CONSTRAINTS ALL DEFERRED;

SELECT is((SELECT (waits_for_batch, blocking, decision_overridable, repeated) FROM procedure_template_steps WHERE id = pg_temp.u('ea', 18)),
  (TRUE, TRUE, TRUE, FALSE), 'a step waits for its batch, blocks its parent and is overridable unless the designer says otherwise');
SELECT is((SELECT shortfall_fails FROM procedure_template_slots WHERE id = pg_temp.u('da', 16)), TRUE,
  'losing assets below a slot''s minimum fails the run unless the designer says otherwise');

SELECT * FROM finish();
ROLLBACK;
