\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- A collection event whose altitude step does not block it: the site is photographed, the altitude
-- arrives late from a barometer, and the label step follows the altitude step without waiting for it.
\ir ../fixture.sql
RESET ROLE;
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
-- Moves a run to `status` at `at`, starting it there when it goes in progress.
CREATE FUNCTION pg_temp.move(run UUID, status TEXT, at TIMESTAMPTZ, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedures SET status_id = status,
    started_at = CASE WHEN status = 'in_progress' THEN at ELSE started_at END,
    ended_at = CASE WHEN status = 'in_progress' THEN NULL ELSE at END,
    performed_by_id = authz.caller_id(), note = coalesce(reason, note)
  WHERE id = run;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER), pg_temp.move(UUID, TEXT, TIMESTAMPTZ, TEXT) TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(9);

SELECT pg_temp.new_model(pg_temp.u('aa', 1), 'site', NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'photograph site');
SELECT pg_temp.new_template(pg_temp.u('ca', 2), 'read altitude');
SELECT pg_temp.new_template(pg_temp.u('ca', 3), 'write label');
SELECT pg_temp.new_slot(pg_temp.u('da', n), pg_temp.u('ca', n), 'site', pg_temp.u('aa', 1), 'input', 0, NULL) FROM generate_series(1, 3) n;
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
    procedure_template_id, name, value_kind_id, quantity_kind_id)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('7a', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', pg_temp.u('ca', 2), 'pressure', 'number', 'pressure');
UPDATE procedure_templates SET state_id = 'published' WHERE id IN (pg_temp.u('ca', 1), pg_temp.u('ca', 2), pg_temp.u('ca', 3));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_template(pg_temp.u('ca', 20), 'collection event');
SELECT pg_temp.new_step(pg_temp.u('ea', 1), pg_temp.u('ca', 20), pg_temp.u('ca', 1), 'photograph site', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 2), pg_temp.u('ca', 20), pg_temp.u('ca', 2), 'read altitude', 0);
SELECT pg_temp.new_step(pg_temp.u('ea', 3), pg_temp.u('ca', 20), pg_temp.u('ca', 3), 'write label', 1);
UPDATE procedure_template_steps SET blocking = FALSE WHERE id = pg_temp.u('ea', 2);
SELECT pg_temp.new_edge(pg_temp.u('ea', 2), pg_temp.u('ea', 3));
UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('ca', 20);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_procedure(pg_temp.u('fa', 20), pg_temp.u('ca', 20), 'in_progress', NULL, NULL);
UPDATE procedures SET started_at = now() - interval '1 day' WHERE id = pg_temp.u('fa', 20);
SELECT pg_temp.new_procedure(pg_temp.u('fa', 1), pg_temp.u('ca', 1), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 1));
SELECT pg_temp.new_procedure(pg_temp.u('fa', 2), pg_temp.u('ca', 2), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 2));
SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 3), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 3));
SELECT pg_temp.move(pg_temp.u('fa', 1), 'in_progress', now() - interval '20 hours');
SELECT pg_temp.move(pg_temp.u('fa', 1), 'completed', now() - interval '19 hours');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 3), 'in_progress', now() - interval '17 hours'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a successor of a non-blocking step starts without waiting for it to close');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.move(pg_temp.u('fa', 3), 'completed', now() - interval '16 hours');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 20), 'completed', now() - interval '2 hours'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000020 has children that are still open',
  'a planned run of a non-blocking step holds the parent, since it could never start afterwards');
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.move(pg_temp.u('fa', 2), 'in_progress', now() - interval '18 hours');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SAVEPOINT parent_fails;
SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 20), 'failed', now() - interval '2 hours', 'site flooded'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the parent fails while a non-blocking run is in progress');
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('fa', 2)), 'in_progress', 'the non-blocking run stays open when its parent fails');
ROLLBACK TO parent_fails;
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($statement$SELECT pg_temp.move(pg_temp.u('fa', 20), 'completed', now() - interval '2 hours'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the parent completes while a non-blocking run is in progress');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT status_id FROM procedures WHERE id = pg_temp.u('fa', 2)), 'in_progress', 'the non-blocking run stays open when its parent completes');
SELECT lives_ok($statement$SELECT pg_temp.record_number(pg_temp.u('fa', 2), pg_temp.u('7a', 1), 87000);
  SELECT pg_temp.move(pg_temp.u('fa', 2), 'completed', now()); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'the late value arrives and the non-blocking run completes after its parent and its successor');
SET CONSTRAINTS ALL DEFERRED;
SELECT is((SELECT number_value FROM procedure_parameter_values WHERE procedure_id = pg_temp.u('fa', 2)), 87000::DOUBLE PRECISION,
  'the late value is stored in the non-blocking run');
SELECT throws_ok($statement$SELECT pg_temp.new_procedure(pg_temp.u('fa', 4), pg_temp.u('ca', 2), 'planned', pg_temp.u('fa', 20), pg_temp.u('ea', 2)); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000004 cannot be planned under a parent that is completed',
  'no run of a non-blocking step is added once the parent completed');
SET CONSTRAINTS ALL DEFERRED;

SELECT * FROM finish();
ROLLBACK;
