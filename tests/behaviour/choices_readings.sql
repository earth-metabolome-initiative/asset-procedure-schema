\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
-- Readings keep the value their step instructed next to the value used. A water measurement declares a pH
-- with a strict range, a soaking time with a guideline range and a tolerance, a colour, a seal check and a
-- laboratory pH arriving after the run. A survey runs it with a soaking time of its own.
\ir ../fixture.sql
RESET ROLE;
CREATE FUNCTION pg_temp.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::text, 12, '0'))::uuid
$$;
CREATE FUNCTION pg_temp.new_parameter(parameter UUID, template UUID, parameter_name TEXT, kind TEXT, quantity TEXT,
    default_value DOUBLE PRECISION DEFAULT NULL, minimum DOUBLE PRECISION DEFAULT NULL, maximum DOUBLE PRECISION DEFAULT NULL,
    enforcement TEXT DEFAULT 'guideline', tolerance DOUBLE PRECISION DEFAULT NULL, default_words TEXT DEFAULT NULL, default_flag BOOLEAN DEFAULT NULL,
    late BOOLEAN DEFAULT FALSE) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, name, value_kind_id, quantity_kind_id, default_number, minimum_number, maximum_number, range_enforcement_id,
      tolerance_percentage, default_text, default_boolean, fillable_after_close)
    VALUES ('30000000-0000-7000-8000-000000000001', parameter, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', template, parameter_name, kind, quantity, default_value, minimum, maximum, enforcement, tolerance,
      default_words, default_flag, late);
$$;
-- Records a reading of `run` with the value used and the reason it differs from the instructed one.
CREATE FUNCTION pg_temp.read(run UUID, parameter UUID, used_number DOUBLE PRECISION, used_text TEXT, used_boolean BOOLEAN,
    reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_parameter_values (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id,
      procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value, text_value,
      boolean_value, deviation_reason)
    SELECT executed.namespace_id, run, read_parameter.namespace_id, parameter, executed.procedure_template_namespace_id, executed.procedure_template_id,
      read_parameter.value_kind_id, executed.organization_namespace_id, executed.organization_id, used_number, used_text, used_boolean, reason
    FROM public.procedures executed, public.procedure_template_parameters read_parameter
    WHERE executed.id = run AND read_parameter.id = parameter;
$$;
CREATE FUNCTION pg_temp.close(run UUID, status TEXT, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedures SET status_id = status, ended_at = now(), note = coalesce(reason, note) WHERE id = run;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.u(TEXT, INTEGER),
  pg_temp.new_parameter(UUID, UUID, TEXT, TEXT, TEXT, DOUBLE PRECISION, DOUBLE PRECISION, DOUBLE PRECISION, TEXT, DOUBLE PRECISION, TEXT, BOOLEAN, BOOLEAN),
  pg_temp.read(UUID, UUID, DOUBLE PRECISION, TEXT, BOOLEAN, TEXT), pg_temp.close(UUID, TEXT, TEXT)
  TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SELECT plan(17);

SELECT pg_temp.new_model(pg_temp.u('aa', 1), 'water body', NULL);
SELECT pg_temp.new_template(pg_temp.u('ca', 1), 'measure water');
SELECT pg_temp.new_slot(pg_temp.u('da', 1), pg_temp.u('ca', 1), 'water body', pg_temp.u('aa', 1), 'input', 0, NULL);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 1), pg_temp.u('ca', 1), 'ph', 'number', 'ratio', 7, 6, 8, 'strict', 5);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 2), pg_temp.u('ca', 1), 'soak', 'number', 'duration', 10, 0, 100, 'guideline', 10);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 3), pg_temp.u('ca', 1), 'colour', 'text', NULL, default_words => 'clear');
SELECT pg_temp.new_parameter(pg_temp.u('7a', 4), pg_temp.u('ca', 1), 'sealed', 'boolean', NULL, default_flag => TRUE);
SELECT pg_temp.new_parameter(pg_temp.u('7a', 5), pg_temp.u('ca', 1), 'laboratory ph', 'number', 'ratio', NULL, 6, 8, 'strict', late => TRUE);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT col_default_is('public', 'procedure_template_parameters', 'range_enforcement_id', 'guideline'::TEXT, 'a range is a guideline unless declared strict');
SELECT throws_ok($statement$SELECT pg_temp.new_parameter(pg_temp.u('7a', 6), pg_temp.u('ca', 1), 'turbidity', 'number', 'ratio', enforcement => 'strict'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'only a range is strict');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_parameter(pg_temp.u('7a', 6), pg_temp.u('ca', 1), 'odour', 'text', NULL, tolerance => 5); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'only a number has a tolerance');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.new_parameter(pg_temp.u('7a', 6), pg_temp.u('ca', 1), 'salinity', 'number', 'ratio', tolerance => 0); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'a tolerance is positive');
SET CONSTRAINTS ALL DEFERRED;

UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('ca', 1);
SELECT pg_temp.new_template(pg_temp.u('ca', 20), 'survey');
SELECT pg_temp.new_step(pg_temp.u('ea', 1), pg_temp.u('ca', 20), pg_temp.u('ca', 1), 'measure water', 0);
INSERT INTO procedure_template_step_parameters (step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id,
    parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, value_kind_id, organization_namespace_id, organization_id, number_value)
  VALUES ('30000000-0000-7000-8000-000000000001', pg_temp.u('ea', 1), '30000000-0000-7000-8000-000000000001', pg_temp.u('7a', 2),
    '30000000-0000-7000-8000-000000000001', pg_temp.u('ca', 20), '30000000-0000-7000-8000-000000000001', pg_temp.u('ca', 1), '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'number',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 20);
UPDATE procedure_templates SET state_id = 'published' WHERE id = pg_temp.u('ca', 20);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.new_procedure(pg_temp.u('fa', 20), pg_temp.u('ca', 20), 'in_progress', NULL, NULL);
UPDATE procedures SET started_at = now() - interval '1 day' WHERE id = pg_temp.u('fa', 20);
SELECT pg_temp.new_procedure(pg_temp.u('fa', 1), pg_temp.u('ca', 1), 'in_progress', pg_temp.u('fa', 20), pg_temp.u('ea', 1));
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($statement$INSERT INTO public.procedure_parameter_values (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id,
      procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value, instructed_number_value)
    SELECT executed.namespace_id, executed.id, read_parameter.namespace_id, read_parameter.id, executed.procedure_template_namespace_id,
      executed.procedure_template_id, 'number', executed.organization_namespace_id, executed.organization_id, 21, 20
    FROM public.procedures executed, public.procedure_template_parameters read_parameter
    WHERE executed.id = pg_temp.u('fa', 1) AND read_parameter.id = pg_temp.u('7a', 2)$statement$,
  '42501', NULL, 'a reading cannot name its instructed value');
SELECT lives_ok($statement$SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 1), 7.2, NULL, NULL);
  SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 2), 21, NULL, NULL);
  SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 3), NULL, 'cloudy', NULL, 'algae bloom');
  SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 4), NULL, NULL, FALSE); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'readings store the value used');
SET CONSTRAINTS ALL DEFERRED;
SELECT results_eq($query$SELECT parameter.name::text, recorded.instructed_number_value, recorded.instructed_text_value, recorded.instructed_boolean_value
    FROM procedure_parameter_values recorded JOIN procedure_template_parameters parameter ON parameter.id = recorded.parameter_id
    WHERE recorded.procedure_id = pg_temp.u('fa', 1) ORDER BY parameter.name$query$,
  $query$VALUES ('colour', NULL::double precision, 'clear', NULL::boolean), ('ph', 7, NULL, NULL), ('sealed', NULL, NULL, TRUE), ('soak', 20, NULL, NULL)$query$,
  'each reading holds as instructed the value its step sets, else its template default');
SELECT set_eq($query$SELECT * FROM procedure_parameter_deviations('30000000-0000-7000-8000-000000000001', 'fa000000-0000-7000-8000-000000000001')$query$,
  ARRAY['colour', 'sealed'], 'a number within its tolerance of the instructed value is no deviation, a differing text or boolean is');
UPDATE procedure_parameter_values SET number_value = 25 WHERE procedure_id = pg_temp.u('fa', 1) AND parameter_id = pg_temp.u('7a', 2);
SELECT set_eq($query$SELECT * FROM procedure_parameter_deviations('30000000-0000-7000-8000-000000000001', 'fa000000-0000-7000-8000-000000000001')$query$,
  ARRAY['colour', 'sealed', 'soak'], 'a number beyond its tolerance of the instructed value is a deviation');

UPDATE procedure_parameter_values SET number_value = 9 WHERE procedure_id = pg_temp.u('fa', 1) AND parameter_id = pg_temp.u('7a', 1);
SELECT throws_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 1), 'completed', 'cloudy after rain'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000001 records parameter 7a000000-0000-7000-8000-000000000001 outside its strict range without a reason',
  'a strict range miss refuses completion without the reading''s reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$UPDATE procedure_parameter_values SET deviation_reason = 'meter recalibrated, value accepted'
    WHERE procedure_id = pg_temp.u('fa', 1) AND parameter_id = pg_temp.u('7a', 1);
  SELECT pg_temp.close(pg_temp.u('fa', 1), 'completed', 'cloudy after rain'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a strict range miss with its reason completes');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($statement$SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 5), 9, NULL, NULL); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000001 records parameter 7a000000-0000-7000-8000-000000000005 outside its strict range without a reason',
  'a late value missing its strict range needs its reason');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.read(pg_temp.u('fa', 1), pg_temp.u('7a', 5), 9, NULL, NULL, 'sample contaminated in transit'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a late value missing its strict range is stored with its reason');
SET CONSTRAINTS ALL DEFERRED;

-- Runs of the measurement alone read the template defaults.
SELECT pg_temp.new_procedure(pg_temp.u('fa', 2), pg_temp.u('ca', 1), 'in_progress', NULL, NULL);
SELECT pg_temp.read(pg_temp.u('fa', 2), pg_temp.u('7a', 1), 9, NULL, NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 2), 'failed', '  '); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', NULL, 'a failed run needs a note with text');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 2), 'failed', 'water acidic beyond the method'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a strict range miss without a reason leaves the run to fail with a note');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_procedure(pg_temp.u('fa', 3), pg_temp.u('ca', 1), 'in_progress', NULL, NULL);
SELECT pg_temp.read(pg_temp.u('fa', 3), pg_temp.u('7a', 2), 150, NULL, NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 3), 'completed'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  '23514', 'procedure fa000000-0000-7000-8000-000000000003 requires a note for its deviations', 'a guideline range miss is a deviation');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($statement$SELECT pg_temp.close(pg_temp.u('fa', 3), 'completed', 'left to soak overnight'); SET CONSTRAINTS ALL IMMEDIATE$statement$,
  'a guideline range miss completes with a note and no reason on the reading');
SET CONSTRAINTS ALL DEFERRED;

SELECT * FROM finish();
ROLLBACK;
