\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- Runs of an alternative step over flowing samples, each recording per sample the alternative the expressions
-- proposed and the reason a performer took another (O9 of plans/field-collection-build.md).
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
CREATE FUNCTION pg_temp.choose(run UUID, number INTEGER, proposed UUID, override TEXT DEFAULT NULL) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  decision public.procedure_decisions;
  choosing_run public.procedures;
BEGIN
  SELECT * INTO choosing_run FROM public.procedures WHERE id = run;
  INSERT INTO public.procedure_decisions (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id,
      step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, for_each_asset_namespace_id, for_each_asset_id,
      organization_namespace_id, organization_id, decision_kind_id, attempt, iteration, override_reason, decided_by_id, decided_at)
    SELECT choosing_run.namespace_id, gen_random_uuid(), choosing_run.parent_procedure_namespace_id, choosing_run.parent_procedure_id,
      choosing_run.step_namespace_id, choosing_run.step_id, choosing_run.parent_template_namespace_id, choosing_run.parent_template_id,
      flowing.asset_namespace_id, flowing.asset_id, choosing_run.organization_namespace_id, choosing_run.organization_id,
      'branch', 1, choosing_run.iteration, override, authz.caller_id(), now()
    FROM public.procedure_assets flowing
    WHERE (flowing.procedure_namespace_id, flowing.procedure_id) = (choosing_run.parent_procedure_namespace_id, choosing_run.parent_procedure_id)
      AND flowing.asset_id = pg_temp.u('ba', number)
    RETURNING * INTO decision;
  INSERT INTO public.procedure_branch_decisions (namespace_id, id, organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id,
      step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id, proposed_template_namespace_id, proposed_template_id)
    VALUES (decision.namespace_id, decision.id, decision.organization_namespace_id, decision.organization_id, decision.parent_procedure_namespace_id, decision.parent_procedure_id,
      decision.step_namespace_id, decision.step_id,
      decision.parent_template_namespace_id, decision.parent_template_id, choosing_run.procedure_template_namespace_id, choosing_run.procedure_template_id,
      pg_temp.ns(proposed), proposed);
END;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.publish(UUID), pg_temp.flow(UUID, UUID, INTEGER),
  pg_temp.choose(UUID, INTEGER, UUID, TEXT)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(9);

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
SELECT pg_temp.new_rule(pg_temp.u('6a', 1), pg_temp.u('ca', 9), 'moisture < 10');
SELECT pg_temp.alternative_rule(pg_temp.u('ea', 2), 0, pg_temp.u('6a', 1));
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 9)), flow_slot_id = pg_temp.u('da', 9)
  WHERE id IN (pg_temp.u('ea', 1), pg_temp.u('ea', 2));
SELECT pg_temp.new_edge(pg_temp.u('ea', 1), pg_temp.u('ea', 2));
SELECT pg_temp.new_binding(pg_temp.u('ea', 1), pg_temp.u('da', 1), pg_temp.u('da', 9));
SELECT pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 2), pg_temp.u('da', 9));
SELECT pg_temp.new_binding(pg_temp.u('ea', 2), pg_temp.u('da', 3), pg_temp.u('da', 9));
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
  SELECT pg_temp.flow(pg_temp.u('f3', 1), pg_temp.u('da', 2), 1); SELECT pg_temp.choose(pg_temp.u('f3', 1), 1, pg_temp.u('ca', 2)); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a run takes the alternative the expressions proposed for its sample');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT (proposed_template_id, chosen_template_id, override_reason) FROM procedure_branch_decisions JOIN procedure_decisions USING (namespace_id, id) WHERE for_each_asset_id = pg_temp.u('ba', 1)),
  (pg_temp.u('ca', 2), pg_temp.u('ca', 2), NULL::text), 'the choice keeps the proposal and the alternative taken');
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 2), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 2), pg_temp.u('da', 3), 2); SELECT pg_temp.choose(pg_temp.u('f3', 2), 2, pg_temp.u('ca', 2))$$,
  '23514', 'taking another alternative needs a reason', 'taking another alternative than the proposed one needs a reason');
SELECT lives_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 2), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 2), pg_temp.u('da', 3), 2);
  SELECT pg_temp.choose(pg_temp.u('f3', 2), 2, pg_temp.u('ca', 2), 'the fine mill is broken'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a performer takes another alternative with a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3); SET CONSTRAINTS ALL IMMEDIATE$$,
  '23514', 'procedure f3000000-0000-7000-8000-000000000003 takes binding ab000000-0000-7000-8000-000000000003 through an alternative step without recording its choice', 'a run of an alternative step records the choice for each sample it takes');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3); SELECT pg_temp.choose(pg_temp.u('f3', 3), 1, pg_temp.u('ca', 3))$$,
  '23505', NULL, 'a sample has one branch decision per step and iteration');
SELECT throws_ok($$SELECT pg_temp.choose(pg_temp.u('f2', 3), 3, pg_temp.u('ca', 1))$$,
  '23514', 'step ea000000-0000-7000-8000-000000000001 has a single alternative, so its runs choose none', 'a step with one alternative records no choice');
SELECT lives_ok($$SELECT pg_temp.new_procedure(pg_temp.u('f3', 3), pg_temp.u('ca', 3), 'planned', pg_temp.u('f1', 1), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('f3', 3), pg_temp.u('da', 3), 3);
  UPDATE procedures SET status_id = 'skipped', ended_at = now(), note = 'no mill free' WHERE id = pg_temp.u('f3', 3);
  SET CONSTRAINTS ALL IMMEDIATE$$,
  'a skipped run of an alternative step takes its sample without a choice');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$UPDATE procedure_decisions SET override_reason = 'later' WHERE for_each_asset_id = pg_temp.u('ba', 1)$$,
  '42501', NULL, 'a recorded choice does not change');
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
