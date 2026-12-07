\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- Runs of an alternative step over flowing samples, each recording per sample the alternative the expressions
-- proposed, the reason a performer took another and the readings the evaluation read (O9 of
-- plans/field-collection-build.md).
\ir ../fixture.sql
RESET ROLE;
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
CREATE FUNCTION pg_temp.publish(template UUID) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_templates SET state_id = 'published' WHERE id = template;
$$;
-- Binds sample `number` to `run` through `slot`, inheriting the parent's binding of that sample.
CREATE FUNCTION pg_temp.flow(run UUID, slot UUID, number INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.bind(gen_random_uuid(), run, slot, pg_temp.u('ba', number));
$$;
-- Records that `run` took the parent's binding of sample `number` choosing its own template, with the
-- alternative template the expressions `proposed` and the `override` reason.
CREATE FUNCTION pg_temp.choose(run UUID, number INTEGER, proposed UUID, override TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_asset_choices (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id,
      step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id,
      flowing_binding_namespace_id, flowing_binding_id, organization_namespace_id, organization_id,
      proposed_template_namespace_id, proposed_template_id, override_reason)
    SELECT run_row.namespace_id, run_row.id, run_row.parent_procedure_namespace_id, run_row.parent_procedure_id,
      run_row.step_namespace_id, run_row.step_id, run_row.parent_template_namespace_id, run_row.parent_template_id,
      run_row.procedure_template_namespace_id, run_row.procedure_template_id, flowing.namespace_id, flowing.id,
      run_row.organization_namespace_id, run_row.organization_id, pg_temp.ns(proposed), proposed, override
    FROM public.procedures run_row
    JOIN public.procedure_assets flowing ON (flowing.procedure_namespace_id, flowing.procedure_id) = (run_row.parent_procedure_namespace_id, run_row.parent_procedure_id)
    WHERE run_row.id = run AND flowing.asset_id = pg_temp.u('ba', number);
$$;
-- Records the number the evaluation of `run`'s choice for sample `number` read for `variable`.
CREATE FUNCTION pg_temp.choice_input(run UUID, number INTEGER, variable UUID, read DOUBLE PRECISION) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_asset_choice_inputs (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id,
      step_namespace_id, step_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id, value_kind_id, number_value)
    SELECT run_row.namespace_id, run_row.id, flowing.namespace_id, flowing.id, run_row.step_namespace_id, run_row.step_id,
      pg_temp.ns(variable), variable, run_row.organization_namespace_id, run_row.organization_id, 'number', read
    FROM public.procedures run_row
    JOIN public.procedure_assets flowing ON (flowing.procedure_namespace_id, flowing.procedure_id) = (run_row.parent_procedure_namespace_id, run_row.parent_procedure_id)
    WHERE run_row.id = run AND flowing.asset_id = pg_temp.u('ba', number);
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.publish(UUID), pg_temp.flow(UUID, UUID, INTEGER),
  pg_temp.choose(UUID, INTEGER, UUID, TEXT), pg_temp.choice_input(UUID, INTEGER, UUID, DOUBLE PRECISION)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(11);

SELECT pg_temp.new_model(pg_temp.u('aa', 1), 'sample', NULL);
SELECT pg_temp.new_asset(pg_temp.u('ba', n), 'sample ' || n, pg_temp.u('aa', 1)) FROM generate_series(1, 3) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- Drying records the moisture, and grinding runs fine below 10 % and coarse otherwise.
SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'dry');
SELECT pg_temp.new_slot(pg_temp.u('da', 1), pg_temp.u('ca', 1), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id, required)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('7a', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('ca', 1), 'moisture', 'number', 'ratio', TRUE);
SELECT pg_temp.new_template(pg_temp.u('ca', 2), 'grind fine');
SELECT pg_temp.new_slot(pg_temp.u('da', 2), pg_temp.u('ca', 2), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 3), 'grind coarse');
SELECT pg_temp.new_slot(pg_temp.u('da', 3), pg_temp.u('ca', 3), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.publish(pg_temp.u('ca', n)) FROM generate_series(1, 3) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_template(pg_temp.u('ca', 9), 'process');
SELECT pg_temp.new_slot(pg_temp.u('da', 9), pg_temp.u('ca', 9), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_step(pg_temp.u('ea', 1), pg_temp.u('ca', 9), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 2), pg_temp.u('ca', 9), pg_temp.u('ca', 2), 'grind', 1);
SELECT pg_temp.new_alternative(pg_temp.u('ea', 2), pg_temp.u('ca', 3), 1);
UPDATE procedure_template_step_alternatives SET expression = 'moisture < 10' WHERE step_id = pg_temp.u('ea', 2) AND position = 0;
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 9)), flow_slot_id = pg_temp.u('da', 9)
  WHERE id IN (pg_temp.u('ea', 1), pg_temp.u('ea', 2));
SELECT pg_temp.new_edge(pg_temp.u('ea', 1), pg_temp.u('ea', 2));
SELECT pg_temp.new_binding(pg_temp.u('ea', 1), pg_temp.u('da', 1), pg_temp.u('da', 9));
SELECT pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 2), pg_temp.u('da', 9));
SELECT pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 3), pg_temp.u('da', 9));
SELECT pg_temp.new_variable(pg_temp.u('fa', 1), pg_temp.u('ea', 2), 'moisture', pg_temp.u('ea', 1), pg_temp.u('7a', 1));
SELECT pg_temp.publish(pg_temp.u('ca', 9));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- One event over three samples, each dried, sample 1 to 8 %, the others to 12 %.
SELECT pg_temp.new_procedure(pg_temp.u('f1', 1), pg_temp.u('ca', 9), 'in_progress', NULL, NULL);
SELECT pg_temp.bind(pg_temp.u('ab', n), pg_temp.u('f1', 1), pg_temp.u('da', 9), pg_temp.u('ba', n)) FROM generate_series(1, 3) n;
SELECT pg_temp.new_procedure(pg_temp.u('f2', n), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 1)) FROM generate_series(1, 3) n;
SELECT pg_temp.flow(pg_temp.u('f2', n), pg_temp.u('da', 1), n) FROM generate_series(1, 3) n;
SELECT pg_temp.record_number(pg_temp.u('f2', n), pg_temp.u('7a', 1), CASE n WHEN 1 THEN 8 ELSE 12 END) FROM generate_series(1, 3) n;
UPDATE procedures SET status_id = 'completed', ended_at = now() WHERE id IN (pg_temp.u('f2', 1), pg_temp.u('f2', 2), pg_temp.u('f2', 3));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 1), pg_temp.u('ca', 2), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 1), pg_temp.u('da', 2), 1); SELECT pg_temp.choose(pg_temp.u('f3', 1), 1, pg_temp.u('ca', 2));
  SELECT pg_temp.choice_input(pg_temp.u('f3', 1), 1, pg_temp.u('fa', 1), 8); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a run takes the alternative the expressions proposed for its sample, with the reading they read');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT (proposed_template_id, chosen_template_id, override_reason) FROM procedure_asset_choices WHERE run_id = pg_temp.u('f3', 1)),
  (pg_temp.u('ca', 2), pg_temp.u('ca', 2), NULL::text), 'the choice keeps the proposal and the alternative taken');
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 2), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 2), pg_temp.u('da', 3), 2); SELECT pg_temp.choose(pg_temp.u('f3', 2), 2, pg_temp.u('ca', 2))$$,
  '23514', 'new row for relation "procedure_asset_choices" violates check constraint "procedure_asset_choices_check1"', 'taking another alternative than the proposed one needs a reason');
SELECT lives_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 2), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 2), pg_temp.u('da', 3), 2);
  SELECT pg_temp.choose(pg_temp.u('f3', 2), 2, pg_temp.u('ca', 2), 'the fine mill is broken');
  SELECT pg_temp.choice_input(pg_temp.u('f3', 2), 2, pg_temp.u('fa', 1), 12); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a performer takes another alternative with a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.choice_input(pg_temp.u('f3', 1), 1, pg_temp.u('fa', 1), 9)$$,
  '23505', NULL, 'a choice reads each variable once');
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3); SELECT pg_temp.choose(pg_temp.u('f3', 3), 3, pg_temp.u('ca', 3));
  SELECT pg_temp.choice_input(pg_temp.u('f3', 3), 3, pg_temp.u('fa', 1), 9)$$,
  '23514', 'choice input fa000000-0000-7000-8000-000000000001 of binding ab000000-0000-7000-8000-000000000003 differs from the stored reading', 'a choice input equals the stored reading');
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23514', 'procedure f3000000-0000-7000-8000-000000000003 takes binding ab000000-0000-7000-8000-000000000003 through an alternative step without recording its choice', 'a run of an alternative step records the choice for each sample it takes');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3); SELECT pg_temp.choose(pg_temp.u('f3', 3), 1, pg_temp.u('ca', 3))$$,
  '23514', 'procedure f3000000-0000-7000-8000-000000000003 does not take binding ab000000-0000-7000-8000-000000000001 through step ea000000-0000-7000-8000-000000000002', 'a choice names a sample its run takes');
SELECT throws_ok($$SELECT pg_temp.choose(pg_temp.u('f2', 3), 3, pg_temp.u('ca', 1))$$,
  '23514', 'step ea000000-0000-7000-8000-000000000001 has a single alternative, so its runs choose none', 'a step with one alternative records no choice');
SELECT lives_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'planned', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3);
  UPDATE procedures SET status_id = 'skipped', ended_at = now(), note = 'no mill free' WHERE id = pg_temp.u('f3', 3);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a skipped run of an alternative step takes its sample without a choice');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$UPDATE procedure_asset_choices SET override_reason = 'later' WHERE run_id = pg_temp.u('f3', 1)$$,
  '42501', NULL, 'a recorded choice does not change');
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
