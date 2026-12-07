\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- Every row of the run state table in plans/procedure-choices.md, for one batch of eight samples flowing
-- through a repeated drying step, two successors taking them as they arrive and as a batch, a capacity-bound
-- centrifuge and replicate steps losing a sample.
\ir ../fixture.sql
RESET ROLE;
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
CREATE FUNCTION pg_temp.publish(template UUID) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_templates SET state_id = 'published' WHERE id = template;
$$;
-- Closes a run as `status` now.
CREATE FUNCTION pg_temp.close(run UUID, status TEXT, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedures SET status_id = status, ended_at = now(), note = coalesce(reason, note) WHERE id = run;
$$;
-- Binds sample `number` to `run` through `slot`, inheriting the parent's binding of that sample.
CREATE FUNCTION pg_temp.flow(run UUID, slot UUID, number INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.bind(gen_random_uuid(), run, slot, pg_temp.u('ba', number));
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.publish(UUID), pg_temp.close(UUID, TEXT, TEXT), pg_temp.flow(UUID, UUID, INTEGER)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(47);

SELECT pg_temp.new_model(pg_temp.u('aa', 1), 'sample', NULL);
SELECT pg_temp.new_asset(pg_temp.u('ba', n), 'sample ' || n, pg_temp.u('aa', 1)) FROM generate_series(1, 8) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'dry');
SELECT pg_temp.new_slot(pg_temp.u('da', 1), pg_temp.u('ca', 1), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id, required, fillable_after_close)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('7a', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('ca', 1), 'moisture', 'number', 'ratio', TRUE, TRUE);
SELECT pg_temp.new_template(pg_temp.u('ca', 2), 'weigh');
SELECT pg_temp.new_slot(pg_temp.u('da', 2), pg_temp.u('ca', 2), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 3), 'pool');
SELECT pg_temp.new_slot(pg_temp.u('da', 3), pg_temp.u('ca', 3), 'samples', pg_temp.u('aa', 1), 'input', 1, NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 4), 'centrifuge');
SELECT pg_temp.new_slot(pg_temp.u('da', 4), pg_temp.u('ca', 4), 'samples', pg_temp.u('aa', 1), 'input', 1, 4);
SELECT pg_temp.new_template(pg_temp.u('ca', 5), 'strict replicates');
SELECT pg_temp.new_slot(pg_temp.u('da', 5), pg_temp.u('ca', 5), 'samples', pg_temp.u('aa', 1), 'input', 3, 3);
SELECT pg_temp.new_template(pg_temp.u('ca', 6), 'lenient replicates');
SELECT pg_temp.new_slot(pg_temp.u('da', 6), pg_temp.u('ca', 6), 'samples', pg_temp.u('aa', 1), 'input', 3, 3);
UPDATE procedure_template_slots SET shortfall_fails = FALSE WHERE id = pg_temp.u('da', 6);
SELECT pg_temp.publish(pg_temp.u('ca', n)) FROM generate_series(1, 6) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- A dries until dry, B weighs each sample as it arrives, C pools the batch, D centrifuges four at most,
-- E and F take three replicates, failing the run or not when one is lost.
SELECT pg_temp.new_template(pg_temp.u('ca', 20), 'batch');
SELECT pg_temp.new_slot(pg_temp.u('da', 20), pg_temp.u('ca', 20), 'samples', pg_temp.u('aa', 1), 'input', 1, 8);
SELECT pg_temp.new_step(pg_temp.u('ea', 1), pg_temp.u('ca', 20), pg_temp.u('ca', 1), 'dry', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 2), pg_temp.u('ca', 20), pg_temp.u('ca', 2), 'weigh', 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 3), pg_temp.u('ca', 20), pg_temp.u('ca', 3), 'pool', 1);
SELECT pg_temp.new_step(pg_temp.u('ea', 4), pg_temp.u('ca', 20), pg_temp.u('ca', 4), 'centrifuge', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 5), pg_temp.u('ca', 20), pg_temp.u('ca', 5), 'strict replicates', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 6), pg_temp.u('ca', 20), pg_temp.u('ca', 6), 'lenient replicates', 0);
UPDATE procedure_template_steps SET optional = TRUE WHERE id IN (pg_temp.u('ea', 4), pg_temp.u('ea', 5), pg_temp.u('ea', 6));
UPDATE procedure_template_steps SET flow_slot_namespace_id = pg_temp.ns(pg_temp.u('da', 20)), flow_slot_id = pg_temp.u('da', 20)
  WHERE id IN (SELECT pg_temp.u('ea', n) FROM generate_series(1, 6) n);
UPDATE procedure_template_steps SET repeated = TRUE, decision_expression = 'moisture > 10' WHERE id = pg_temp.u('ea', 1);
UPDATE procedure_template_steps SET waits_for_batch = FALSE WHERE id = pg_temp.u('ea', 2);
SELECT pg_temp.new_edge(pg_temp.u('ea', 1), pg_temp.u('ea', 2));
SELECT pg_temp.new_edge(pg_temp.u('ea', 1), pg_temp.u('ea', 3));
SELECT pg_temp.new_binding(pg_temp.u('ea', n), pg_temp.u('da', n), pg_temp.u('da', 20)) FROM generate_series(1, 6) n;
SELECT pg_temp.new_variable(pg_temp.u('8a', 1), pg_temp.u('ea', 1), 'moisture', pg_temp.u('ea', 1), pg_temp.u('7a', 1));
SELECT pg_temp.publish(pg_temp.u('ca', 20));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_procedure(pg_temp.u('fa', 20), pg_temp.u('ca', 20), 'in_progress', NULL, NULL);
UPDATE procedures SET started_at = now() - interval '1 day' WHERE id = pg_temp.u('fa', 20);
SELECT pg_temp.bind(pg_temp.u('9a', n), pg_temp.u('fa', 20), pg_temp.u('da', 20), pg_temp.u('ba', n)) FROM generate_series(1, 8) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- S0, not reached: weighing sample 1 before drying closed for it.
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 30), pg_temp.u('ca', 2), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('fa', 30), pg_temp.u('da', 2), 1); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000030 takes binding 9a000000-0000-7000-8000-000000000001 before a predecessor step closed for it',
  'S0: a run cannot take an asset a predecessor has not closed');
SET CONSTRAINTS ALL DEFERRED;

-- S1, ready: drying starts iteration 1 over the whole batch.
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 1), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1));
  SELECT pg_temp.flow(pg_temp.u('fa', 1), pg_temp.u('da', 1), n) FROM generate_series(1, 8) n; SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S1: a ready asset starts iteration 1');
SET CONSTRAINTS ALL DEFERRED;

-- S2, in progress.
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 2), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1));
  SELECT pg_temp.flow(pg_temp.u('fa', 2), pg_temp.u('da', 1), 1); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000001 already flows through step ea000000-0000-7000-8000-000000000001 at iteration 1',
  'S2: an asset in an open run cannot start again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 1, 'done', pg_temp.u('fa', 1)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000001 is in_progress, and only a completed run decides its assets',
  'S2: deciding waits for the run to complete');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 1, 'failed', NULL, 'mould'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'binding 9a000000-0000-7000-8000-000000000001 is in an open run of step ea000000-0000-7000-8000-000000000001, so it fails when the run completes',
  'S2: failing waits for the run to complete');
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.record_number(pg_temp.u('fa', 1), pg_temp.u('7a', 1), 12);
SELECT pg_temp.close(pg_temp.u('fa', 1), 'completed');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- S3, completed without a decision.
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 2), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 2), pg_temp.u('da', 1), 1); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000001 starts iteration 2 of step ea000000-0000-7000-8000-000000000001 without iteration 1 deciding again',
  'S3: the next iteration needs a decision');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 8), 1, 'failed', pg_temp.u('fa', 1)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'S3: failing an asset needs a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 8), 1, 'failed', pg_temp.u('fa', 1), E' \t\n'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'S3: failing an asset needs a note with text');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 4), 1, 'done', pg_temp.u('fa', 1), NULL, 'again', '   '); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'S3: overriding the expression''s proposal needs a reason with text');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 4), 1, 'done', pg_temp.u('fa', 1), NULL, 'again'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'S3: overriding the expression''s proposal needs a reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 1, 'again', pg_temp.u('fa', 1), NULL, 'again');
  SELECT pg_temp.decide_input(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 1, pg_temp.u('8a', 1), 50); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'decision input 8a000000-0000-7000-8000-000000000001 of binding 9a000000-0000-7000-8000-000000000001 differs from the stored reading',
  'the server checks a decision''s inputs against the stored readings');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', n), 1, 'again', pg_temp.u('fa', 1), NULL, 'again') FROM generate_series(1, 3) n;
  SELECT pg_temp.decide_input(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', n), 1, pg_temp.u('8a', 1), 12) FROM generate_series(1, 3) n;
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 4), 1, 'done', pg_temp.u('fa', 1), NULL, 'again', 'dry to the touch');
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', n), 1, 'done', pg_temp.u('fa', 1)) FROM generate_series(5, 7) n;
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 8), 1, 'failed', pg_temp.u('fa', 1), 'mould'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S3: the performer decides each asset, three again, four done, one failed');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 1, 'done', pg_temp.u('fa', 1)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23505', NULL, 'S4: a decided asset is not decided again');
SET CONSTRAINTS ALL DEFERRED;

-- S4, decided again.
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 2), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 2), pg_temp.u('da', 1), n) FROM generate_series(1, 2) n; SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S4: an asset decided again starts the next iteration');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 3), pg_temp.u('da', 1), 4); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000004 starts iteration 2 of step ea000000-0000-7000-8000-000000000001 without iteration 1 deciding again',
  'S5: an asset decided done does not iterate again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 3), pg_temp.u('da', 1), 8); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000008 failed and leaves the flow of procedure fa000000-0000-7000-8000-000000000020',
  'S8: a failed asset does not start again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 2), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 2), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 3), pg_temp.u('da', 2), 4); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000003 runs iteration 2 of step ea000000-0000-7000-8000-000000000002, which is not repeated',
  'a run iterates only a repeated step past iteration 1');
SET CONSTRAINTS ALL DEFERRED;

-- S6, aborted: the same iteration starts as a new attempt.
SELECT pg_temp.close(pg_temp.u('fa', 2), 'aborted');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 2, 'done', pg_temp.u('fa', 2)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000002 is aborted, and only a completed run decides its assets',
  'S6: an aborted run decides nothing');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 3), pg_temp.u('da', 1), 1); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S6: an aborted iteration starts again as a new attempt');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 2), 2, 'failed', NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'S6: failing an asset needs a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 2), 2, 'failed', NULL, 'tube cracked'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S6: an asset whose run aborted fails with a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 4), 2, 'failed', NULL, 'late mould'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'binding 9a000000-0000-7000-8000-000000000004 is closed at step ea000000-0000-7000-8000-000000000001, so it cannot fail there',
  'S5: an asset decided done does not fail at the step');
SET CONSTRAINTS ALL DEFERRED;

-- S4 to S7: sample 3 skips its next iteration, with a note.
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 4), pg_temp.u('ca', 1), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 4), pg_temp.u('da', 1), 3);
  SELECT pg_temp.close(pg_temp.u('fa', 4), 'skipped'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514', NULL,
  'S4: skipping an iteration decided again needs a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 4), pg_temp.u('ca', 1), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 2);
  SELECT pg_temp.flow(pg_temp.u('fa', 4), pg_temp.u('da', 1), 3);
  SELECT pg_temp.close(pg_temp.u('fa', 4), 'skipped', 'oven needed elsewhere'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S4: an asset decided again skips its next iteration with a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 5), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1), 3);
  SELECT pg_temp.flow(pg_temp.u('fa', 5), pg_temp.u('da', 1), 3); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000003 starts iteration 3 of step ea000000-0000-7000-8000-000000000001 without iteration 2 deciding again',
  'S7: a skipped asset does not start again');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 3), 2, 'failed', NULL, 'mould'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'binding 9a000000-0000-7000-8000-000000000003 is closed at step ea000000-0000-7000-8000-000000000001, so it cannot fail there',
  'S7: a skipped asset does not fail at the step');
SET CONSTRAINTS ALL DEFERRED;

-- Successors: weighing takes samples as they arrive, pooling waits for the batch.
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 31), pg_temp.u('ca', 2), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('fa', 31), pg_temp.u('da', 2), n) FROM generate_series(3, 5) n; SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S5 and S7: a successor taking assets as they arrive reaches the done and skipped ones while others still dry');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.flow(pg_temp.u('fa', 31), pg_temp.u('da', 2), 1); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000031 takes binding 9a000000-0000-7000-8000-000000000001 before a predecessor step closed for it',
  'S2: a successor does not reach an asset still drying');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.flow(pg_temp.u('fa', 31), pg_temp.u('da', 2), 8); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000008 failed and leaves the flow of procedure fa000000-0000-7000-8000-000000000020',
  'S8: a successor does not reach a failed asset');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 32), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 3));
  SELECT pg_temp.flow(pg_temp.u('fa', 32), pg_temp.u('da', 3), 4); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000032 takes binding 9a000000-0000-7000-8000-000000000004 before every asset of its batch closed at the predecessor steps',
  'a successor waiting for the batch does not start while an asset still dries');
SET CONSTRAINTS ALL DEFERRED;

-- Failing a ready asset, and refusals before an asset is reached.
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 2), pg_temp.u('9a', 1), 1, 'failed', NULL, 'dropped'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'binding 9a000000-0000-7000-8000-000000000001 has not reached step ea000000-0000-7000-8000-000000000002, so it cannot fail there',
  'S0: an asset not reached does not fail at the step');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 2), pg_temp.u('9a', 6), 1, 'failed', NULL, 'dropped'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'S1: a ready asset fails with a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 2), pg_temp.u('9a', 7), 1, 'done', NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'only a repeated step decides again or done');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 33), pg_temp.u('ca', 2), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 2));
  SELECT pg_temp.flow(pg_temp.u('fa', 33), pg_temp.u('da', 2), 1);
  SELECT pg_temp.close(pg_temp.u('fa', 33), 'skipped', 'scale broken'); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000033 takes binding 9a000000-0000-7000-8000-000000000001 before a predecessor step closed for it',
  'S0: an asset not reached is not skipped');
SET CONSTRAINTS ALL DEFERRED;

-- The parent aborted while sample 1 dries: its open run aborts with it.
SAVEPOINT parent_abort;
SELECT lives_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 31), 'completed'); SELECT pg_temp.close(pg_temp.u('fa', 20), 'aborted', 'storm'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'parent run aborted while a step run is open');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('fa', 3)), 'aborted', 'S2: the open run aborts with its parent');
ROLLBACK TO parent_abort;
SET CONSTRAINTS ALL DEFERRED;

-- Sample 1 decided done at iteration 2, so the batch closes at drying and pooling starts.
SELECT pg_temp.record_number(pg_temp.u('fa', 3), pg_temp.u('7a', 1), 8);
SELECT pg_temp.close(pg_temp.u('fa', 3), 'completed');
SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 1), pg_temp.u('9a', 1), 2, 'done', pg_temp.u('fa', 3));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 32), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 3));
  SELECT pg_temp.flow(pg_temp.u('fa', 32), pg_temp.u('da', 3), 2); SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'binding 9a000000-0000-7000-8000-000000000002 failed and leaves the flow of procedure fa000000-0000-7000-8000-000000000020',
  'a successor waiting for the batch does not reach a failed asset');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 32), pg_temp.u('ca', 3), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 3));
  SELECT pg_temp.flow(pg_temp.u('fa', 32), pg_temp.u('da', 3), n) FROM unnest(ARRAY[1, 3, 4, 5, 6, 7]) n; SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a successor waiting for the batch starts once every asset is closed or failed');
SET CONSTRAINTS ALL DEFERRED;

-- D10b: a capacity below the batch splits by capacity.
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 40), pg_temp.u('ca', 4), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 4));
  SELECT pg_temp.flow(pg_temp.u('fa', 40), pg_temp.u('da', 4), n) FROM generate_series(3, 7) n; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23514',
  'procedure fa000000-0000-7000-8000-000000000040 binds more assets than slot da000000-0000-7000-8000-000000000004 admits',
  'D10b: a run takes no more assets than its slot admits');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 40), pg_temp.u('ca', 4), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 4));
  SELECT pg_temp.flow(pg_temp.u('fa', 40), pg_temp.u('da', 4), n) FROM generate_series(1, 4) n;
  SELECT pg_temp.new_procedure(pg_temp.u('fa', 41), pg_temp.u('ca', 4), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 4));
  SELECT pg_temp.flow(pg_temp.u('fa', 41), pg_temp.u('da', 4), n) FROM generate_series(5, 7) n; SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'D10b: the batch splits into runs within the slot''s capacity');
SET CONSTRAINTS ALL DEFERRED;

-- D10c and D10d: three replicates where one is lost.
SELECT pg_temp.new_procedure(pg_temp.u('fa', 50), pg_temp.u('ca', 5), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 5));
SELECT pg_temp.flow(pg_temp.u('fa', 50), pg_temp.u('da', 5), n) FROM generate_series(3, 5) n;
SELECT pg_temp.new_procedure(pg_temp.u('fa', 51), pg_temp.u('ca', 6), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 6));
SELECT pg_temp.flow(pg_temp.u('fa', 51), pg_temp.u('da', 6), n) FROM generate_series(3, 5) n;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 50), 'completed');
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 5), pg_temp.u('9a', 5), 1, 'failed', pg_temp.u('fa', 50), 'spilled'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000050 keeps fewer assets than slot da000000-0000-7000-8000-000000000005 requires, so it fails',
  'D10c: losing a replicate below the minimum fails the run where the designer said so');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 50), 'failed', 'spilled'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'D10c: the run fails as a whole');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 51), 'completed');
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 6), pg_temp.u('9a', 5), 1, 'failed', pg_temp.u('fa', 51), 'spilled'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000051 requires a note for its deviations', 'D10d: going on with fewer records a deviation');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 51), 'completed', 'two replicates suffice');
  SELECT pg_temp.decide(pg_temp.u('fa', 20), pg_temp.u('ea', 6), pg_temp.u('9a', 5), 1, 'failed', pg_temp.u('fa', 51), 'spilled'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'D10d: the performer goes on with fewer where the designer allows it');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT array_agg(binding.asset_id ORDER BY binding.asset_id) FROM procedure_asset_outcomes outcome
    JOIN procedure_assets binding ON (binding.namespace_id, binding.id) = (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id)
    WHERE outcome.outcome_id = 'failed'), ARRAY[pg_temp.u('ba', 2), pg_temp.u('ba', 5), pg_temp.u('ba', 6), pg_temp.u('ba', 8)],
  'each failed sample keeps its record and the step that failed it');

-- D9: a reading corrected after a decision read it is stored, and the mismatch is listed.
SELECT lives_ok($statement$UPDATE procedure_parameter_values SET number_value = 9 WHERE procedure_id = pg_temp.u('fa', 1); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'D9: a reading a decision read can be corrected');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT count(*) FROM procedure_outcome_mismatches(pg_temp.ns(pg_temp.u('fa', 20)), pg_temp.u('fa', 20))), 3::bigint,
  'D9: each decision whose input no longer matches the reading is listed as a deviation');

SELECT * FROM finish();
ROLLBACK;
