-- Helpers of the isolation specs that name `tools`, and the laboratory they start from. The functions
-- run with the rights of their caller, so a session under `authenticated` writes as a client does.
CREATE SCHEMA tools;
GRANT USAGE ON SCHEMA tools TO authenticated;

CREATE FUNCTION tools.u(prefix TEXT, number INTEGER) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$
  SELECT (prefix || '000000-0000-7000-8000-' || lpad(number::TEXT, 12, '0'))::UUID
$$;
CREATE FUNCTION tools.key(prefix TEXT, identifier UUID) RETURNS JSONB LANGUAGE sql IMMUTABLE AS $$
  SELECT jsonb_build_object(prefix || '_namespace_id', CASE WHEN identifier IS NOT NULL THEN '30000000-0000-7000-8000-000000000001' END, prefix || '_id', identifier)
$$;
CREATE FUNCTION tools.entity(identifier UUID) RETURNS JSONB LANGUAGE sql IMMUTABLE AS $$
  SELECT jsonb_build_object('namespace_id', '30000000-0000-7000-8000-000000000001', 'id', identifier) || tools.key('organization', '20000000-0000-7000-8000-000000000001')
$$;
CREATE FUNCTION tools.insert_row(target REGCLASS, fields JSONB) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  columns TEXT := (SELECT string_agg(format('%I', name), ', ' ORDER BY name) FROM jsonb_object_keys(fields) name);
BEGIN
  EXECUTE format('INSERT INTO %s (%s) SELECT %s FROM jsonb_populate_record(NULL::%s, $1)', target, columns, columns, target) USING fields;
END
$$;
CREATE FUNCTION tools.ownable(identifier UUID, project UUID DEFAULT '50000000-0000-7000-8000-000000000001') RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.resources', tools.entity(identifier) || tools.key('parent', project) || '{"kind":"ownable","parent_kind":"project","created_by_id":"10000000-0000-7000-8000-000000000001"}')
$$;
CREATE FUNCTION tools.template(number INTEGER, template_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.ownable(tools.u('cb', number));
  SELECT tools.insert_row('public.procedure_templates', tools.entity(tools.u('cb', number)) || tools.key('project', '50000000-0000-7000-8000-000000000001')
    || tools.key('first_version', tools.u('cb', number)) || tools.key('live', tools.u('cb', number)) || jsonb_build_object('table_name_id', 'procedure_templates', 'name', template_name))
$$;
CREATE FUNCTION tools.variable(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, limits JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.value_declarations', tools.entity(tools.u('b1', number)) || tools.key('owner', tools.u('cb', template)) || '{"table_name_id":"procedure_template_variables"}' || limits);
  SELECT tools.insert_row('public.procedure_template_variables', tools.entity(tools.u('b1', number)) || tools.key('procedure_template', tools.u('cb', template))
    || jsonb_build_object('name', variable_name, 'direction_id', direction))
$$;
CREATE FUNCTION tools.number(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.variable(number, template, variable_name, direction, '{"value_kind_id":"number","storage_id":"float","unit":"mg","minimum_float":0,"maximum_float":100,"nullable":true}')
$$;
CREATE FUNCTION tools.tube(number INTEGER, template INTEGER, variable_name TEXT, direction TEXT, role TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.variable(number, template, variable_name, direction, jsonb_build_object('value_kind_id', 'asset', 'storage_id', 'asset', 'role_id', role, 'requires_asset', false, 'nullable', direction = 'output')
    || tools.key('asset_model', tools.u('d2', 1)) || tools.key('asset_model_organization', '20000000-0000-7000-8000-000000000001'))
$$;
CREATE FUNCTION tools.batch(number INTEGER, template INTEGER, minimum INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.variable(number, template, 'batch', 'input', jsonb_build_object('value_kind_id', 'asset_collection', 'storage_id', 'asset_collection', 'role_id', 'input', 'minimum_count', minimum, 'maximum_count', 3, 'shortfall_fails', false)
    || tools.key('asset_model', tools.u('d2', 1)) || tools.key('asset_model_organization', '20000000-0000-7000-8000-000000000001'))
$$;
-- A step of `template` running `child`, over each tube of the variable `batch` when given.
CREATE FUNCTION tools.step(number INTEGER, template INTEGER, child INTEGER, step_name TEXT, step_position INTEGER, batch INTEGER, details JSONB DEFAULT '{}') RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_steps', tools.entity(tools.u('b3', number)) || tools.key('parent_template', tools.u('cb', template)) || CASE WHEN batch IS NOT NULL THEN tools.key('for_each_variable', tools.u('b1', batch)) ELSE '{}' END
    || jsonb_build_object('name', step_name, 'position', step_position) || details);
  SELECT tools.insert_row('public.procedure_template_step_alternatives', tools.entity(NULL) - 'id' - 'namespace_id' || tools.key('step', tools.u('b3', number)) || tools.key('parent_template', tools.u('cb', template))
    || tools.key('child_template', tools.u('cb', child)) || tools.key('child_template_organization', '20000000-0000-7000-8000-000000000001') || '{"position":0}')
$$;
CREATE FUNCTION tools.bind(number INTEGER, step INTEGER, child_variable INTEGER, parent_variable INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_call_bindings', tools.entity(tools.u('b4', number)) || tools.key('parent_template', parent.owner_id) || tools.key('step', tools.u('b3', step))
    || tools.key('child_template', child.owner_id) || tools.key('child_variable', child.id) || tools.key('child_template_organization', child.organization_id) || tools.key('parent_variable', parent.id)
    || jsonb_build_object('child_empty_output_name', CASE WHEN named.direction_id = 'output' AND child.nullable THEN named.name END, 'child_direction_id', named.direction_id, 'child_value_kind_id', child.value_kind_id,
      'parent_value_kind_id', parent.value_kind_id, 'child_has_asset_model', child.has_asset_model, 'child_has_role', child.has_role, 'child_role_id', child.role_id)
    || tools.key('child_asset_model', child.asset_model_id)
    || CASE WHEN child.value_kind_id = 'asset' AND parent.value_kind_id = 'asset_collection' THEN tools.key('batch_asset_model', parent.asset_model_id) || tools.key('batch_asset_model_organization', parent.asset_model_organization_id) ELSE '{}' END)
    FROM public.value_declarations child JOIN public.procedure_template_variables named ON named.id = child.id CROSS JOIN public.value_declarations parent
    WHERE child.id = tools.u('b1', child_variable) AND parent.id = tools.u('b1', parent_variable)
$$;
CREATE FUNCTION tools.follow(predecessor INTEGER, successor INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_step_edges', tools.entity(NULL) - 'id' - 'namespace_id' || tools.key('parent_template', earlier.parent_template_id) || tools.key('predecessor_step', earlier.id)
    || tools.key('successor_step', later.id) || jsonb_build_object('predecessor_position', earlier.position, 'successor_position', later.position))
    FROM public.procedure_template_steps earlier, public.procedure_template_steps later WHERE earlier.id = tools.u('b3', predecessor) AND later.id = tools.u('b3', successor)
$$;
-- Lets a failed tube of `template` go nowhere.
CREATE FUNCTION tools.state_failure(template INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_statements', tools.entity(tools.u('b6', template)) || tools.key('procedure_template', tools.u('cb', template)) || '{"case_id":"failure","action_id":"nothing"}')
$$;
-- Repeats `step` while the rule over the variable `mass` holds.
CREATE FUNCTION tools.repeat_while(number INTEGER, template INTEGER, step INTEGER, expression TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_rules', tools.entity(tools.u('b2', number)) || tools.key('procedure_template', tools.u('cb', template)) || jsonb_build_object('expression', expression));
  SELECT tools.insert_row('public.procedure_template_rule_reads', tools.entity(tools.u('b5', number)) || tools.key('procedure_template', tools.u('cb', template)) || tools.key('rule', tools.u('b2', number)) || '{"name":"mass"}');
  UPDATE public.procedure_template_steps SET repeated = TRUE, decision_rule_namespace_id = '30000000-0000-7000-8000-000000000001', decision_rule_id = tools.u('b2', number) WHERE id = tools.u('b3', step)
$$;
-- Forbids an earlier run of the template that declares `origin` on the asset of `input`.
CREATE FUNCTION tools.forbid_origin(number INTEGER, template INTEGER, input INTEGER, origin INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_origin_requirements', tools.entity(tools.u('b9', number)) || tools.key('procedure_template', tools.u('cb', template)) || tools.key('input_variable', tools.u('b1', input))
    || tools.key('required_template', declared.owner_id) || tools.key('required_template_organization', declared.organization_id) || tools.key('required_variable', declared.id)
    || '{"input_value_kind_id":"asset","presence_id":"forbidden","through_sources":false,"range_enforcement_id":"strict"}')
    FROM public.value_declarations declared WHERE declared.id = tools.u('b1', origin)
$$;
-- A draft, ready for publication, that weighs each tube of a batch until its mass is low.
CREATE FUNCTION tools.draft() RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.template(8, 'weigh until dry'), tools.batch(81, 8, 1), tools.number(82, 8, 'mass', 'local'), tools.tube(83, 8, 'reference', 'input', 'input'), tools.step(81, 8, 1, 'weigh', 0, 81);
  SELECT tools.bind(81, 81, 11, 81), tools.repeat_while(8, 8, 81, 'mass > 5'), tools.state_failure(8)
$$;
CREATE FUNCTION tools.state_step_failure(number INTEGER, step INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_statements', tools.entity(tools.u('b6', number)) || tools.key('procedure_template', stated.parent_template_id) || tools.key('step', stated.id) || '{"case_id":"failure","action_id":"nothing"}')
    FROM public.procedure_template_steps stated WHERE stated.id = tools.u('b3', step)
$$;
CREATE FUNCTION tools.read(number INTEGER, template INTEGER, rule INTEGER, read_name TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_template_rule_reads', tools.entity(tools.u('b5', number)) || tools.key('procedure_template', tools.u('cb', template)) || tools.key('rule', tools.u('b2', rule)) || jsonb_build_object('name', read_name))
$$;
CREATE FUNCTION tools.publish(template INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedure_templates SET state_id = 'published' WHERE id = tools.u('cb', template)
$$;
-- A run of `template`, called by the run `caller` at `step` and over `tube` of its batch when given.
CREATE FUNCTION tools.run(number INTEGER, template INTEGER, caller INTEGER DEFAULT NULL, step INTEGER DEFAULT NULL, tube INTEGER DEFAULT NULL, project UUID DEFAULT '50000000-0000-7000-8000-000000000001') RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.ownable(tools.u('cc', number), project);
  SELECT tools.insert_row('public.procedures', tools.entity(tools.u('cc', number)) || tools.key('project', project) || tools.key('procedure_template', tools.u('cb', template))
    || tools.key('root_procedure', tools.u('cc', coalesce(caller, number))) || tools.key('parent_procedure', tools.u('cc', caller)) || tools.key('step', tools.u('b3', step))
    || tools.key('parent_template', (SELECT called.procedure_template_id FROM public.procedures called WHERE called.id = tools.u('cc', caller)))
    || tools.key('for_each_value', CASE WHEN tube IS NOT NULL THEN tools.u('a1', caller) END) || tools.key('for_each_asset', tools.u('da', tube))
    || jsonb_build_object('table_name_id', 'procedures', 'status_id', 'in_progress', 'iteration', 1, 'started_at', now(), 'performed_by_id', '10000000-0000-7000-8000-000000000001'))
$$;
CREATE FUNCTION tools.complete(run INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.procedures SET status_id = 'completed', ended_at = now() WHERE id = tools.u('cc', run)
$$;
CREATE FUNCTION tools.record(number INTEGER, run INTEGER, variable INTEGER, payload JSONB, value_version INTEGER DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.values', tools.entity(tools.u('a1', number)) || tools.key('resource', tools.u('cc', run)) || tools.key('declaration', declared.id) || tools.key('declaration_owner', declared.owner_id)
    || jsonb_build_object('table_name_id', 'procedure_values', 'value_kind_id', declared.value_kind_id, 'storage_id', declared.storage_id, 'role_id', declared.role_id, 'maximum_length', declared.maximum_length, 'clock_checked', declared.clock_checked) || payload)
    FROM public.value_declarations declared WHERE declared.id = tools.u('b1', variable);
  SELECT tools.insert_row('public.procedure_values', tools.entity(tools.u('a1', number)) || tools.key('procedure', tools.u('cc', run)) || tools.key('variable', tools.u('b1', variable))
    || tools.key('procedure_template', declared.owner_id) || jsonb_build_object('version', value_version, 'recorded_by_id', '10000000-0000-7000-8000-000000000001'))
    FROM public.value_declarations declared WHERE declared.id = tools.u('b1', variable);
  SELECT tools.insert_row('public.procedure_value_corrections', tools.entity(tools.u('ac', number)) || tools.key('procedure', tools.u('cc', run)) || tools.key('variable', tools.u('b1', variable))
    || jsonb_build_object('version', value_version, 'reason', 'The notebook was read again.', 'flips_decisions', false)) WHERE value_version > 1
$$;
CREATE FUNCTION tools.measure(number INTEGER, run INTEGER, variable INTEGER, reading DOUBLE PRECISION, value_version INTEGER DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.record(number, run, variable, jsonb_build_object('float_value', reading), value_version)
$$;
-- The value of a tube, known by its model alone when `tube` is NULL.
CREATE FUNCTION tools.hold(number INTEGER, run INTEGER, variable INTEGER, tube INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.record(number, run, variable, tools.key('bound_asset_model', tools.u('d2', 1)) || CASE WHEN tube IS NOT NULL THEN tools.key('bound_asset', tools.u('da', tube)) ELSE '{}' END)
$$;
CREATE FUNCTION tools.fill(value INTEGER, tube INTEGER) RETURNS VOID LANGUAGE sql AS $$
  UPDATE public.values SET bound_asset_namespace_id = '30000000-0000-7000-8000-000000000001', bound_asset_id = tools.u('da', tube) WHERE id = tools.u('a1', value)
$$;
CREATE FUNCTION tools.inherit(value INTEGER, run INTEGER, parent_value INTEGER, parent_run INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.asset_value_inheritances', tools.entity(gen_random_uuid()) || tools.key('value', tools.u('a1', value)) || tools.key('resource', tools.u('cc', run))
    || tools.key('parent_value', tools.u('a1', parent_value)) || tools.key('parent_resource', tools.u('cc', parent_run)))
$$;
-- Records the tubes 1 to `size` as a version of the batch of `run`.
CREATE FUNCTION tools.gather(number INTEGER, run INTEGER, variable INTEGER, size INTEGER, value_version INTEGER DEFAULT 1) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.record(number, run, variable, '{}', value_version);
  SELECT tools.insert_row('public.asset_collection_elements', tools.entity(gen_random_uuid()) || tools.key('collection', tools.u('a1', number)) || tools.key('collection_resource', tools.u('cc', run))
    || tools.key('asset', tools.u('da', tube)) || jsonb_build_object('position', tube)) FROM generate_series(1, size) tube
$$;
CREATE FUNCTION tools.decide(number INTEGER, run INTEGER, step INTEGER, tube INTEGER, kind TEXT, outcome JSONB) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.insert_row('public.procedure_decisions', tools.entity(tools.u('de', number)) || tools.key('parent_procedure', tools.u('cc', run)) || tools.key('parent_template', (SELECT parent_template_id FROM public.procedure_template_steps WHERE id = tools.u('b3', step)))
    || tools.key('step', tools.u('b3', step)) || tools.key('for_each_value', tools.u('a1', run)) || tools.key('for_each_asset', tools.u('da', tube))
    || jsonb_build_object('decision_kind_id', kind, 'iteration', 1, 'attempt', 1, 'decided_by_id', '10000000-0000-7000-8000-000000000001', 'decided_at', now()));
  SELECT tools.insert_row(format('public.procedure_%s_decisions', kind)::REGCLASS, tools.entity(tools.u('de', number)) || tools.key('parent_procedure', tools.u('cc', run)) || outcome)
$$;
CREATE FUNCTION tools.skip(number INTEGER, run INTEGER, step INTEGER, tube INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.decide(number, run, step, tube, 'skip', '{"note":"The day is over."}')
$$;
CREATE FUNCTION tools.fail(number INTEGER, run INTEGER, step INTEGER, tube INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.decide(number, run, step, tube, 'failure', '{"failed":true,"note":"The tube broke."}')
$$;
-- Sends a tube through another pass of a repeated step, having read the mass in `value` of the run `weighing`.
CREATE FUNCTION tools.repeat_step(number INTEGER, run INTEGER, step INTEGER, tube INTEGER, value INTEGER, weighing INTEGER) RETURNS VOID LANGUAGE sql AS $$
  SELECT tools.decide(number, run, step, tube, 'loop', '{"outcome_id":"again","proposed_outcome_id":"again"}');
  SELECT tools.insert_row('public.procedure_decision_inputs', tools.entity(tools.u('df', number)) || tools.key('parent_procedure', tools.u('cc', run)) || tools.key('decision', tools.u('de', number)) || tools.key('value', tools.u('a1', value))
    || tools.key('value_resource', tools.u('cc', weighing)) || '{"read_name":"mass"}')
$$;
CREATE PROCEDURE tools.client() LANGUAGE plpgsql AS $$
BEGIN
  PERFORM set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false), set_config('statement_timeout', '20s', false), set_config('role', 'authenticated', false);
END
$$;
-- One person with an organization, two projects and three tubes. Template 1 weighs a tube, template 2 weighs
-- each tube of a batch and then reads the batch, template 3 fills a new tube, template 4 pools two or three
-- tubes, template 5 weighs one tube through a step, template 6 refuses a tube weighed before and template 7
-- dries each tube of a batch until its mass is low. Run 1 is a run of template 2 over the tubes 1 and 2.
CREATE PROCEDURE tools.laboratory() LANGUAGE plpgsql AS $$
BEGIN
  PERFORM set_config('app.user_id', '10000000-0000-7000-8000-000000000001', false);
  INSERT INTO public.users (id, owned_namespace_id) VALUES ('10000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001');
  PERFORM tools.insert_row('public.organizations', '{"namespace_id":"30000000-0000-7000-8000-000000000001","id":"20000000-0000-7000-8000-000000000001","created_by_id":"10000000-0000-7000-8000-000000000001"}');
  PERFORM tools.insert_row('public.resources', tools.entity('20000000-0000-7000-8000-000000000001') || '{"kind":"organization"}');
  PERFORM tools.insert_row('public.memberships', tools.key('organization', '20000000-0000-7000-8000-000000000001') || '{"user_id":"10000000-0000-7000-8000-000000000001","state":"active"}');
  SET CONSTRAINTS ALL IMMEDIATE;
  SET CONSTRAINTS ALL DEFERRED;
  PERFORM tools.insert_row('public.resources', tools.entity(tools.u('50', project)) || tools.key('parent', '20000000-0000-7000-8000-000000000001') || '{"kind":"project","parent_kind":"organization"}')
    FROM generate_series(1, 2) project;
  PERFORM tools.ownable(tools.u('d2', 1));
  PERFORM tools.insert_row('public.asset_models', tools.entity(tools.u('d2', 1)) || tools.key('project', '50000000-0000-7000-8000-000000000001') || '{"table_name_id":"asset_models","name":"tube"}');
  PERFORM tools.ownable(tools.u('da', tube)), tools.insert_row('public.assets', tools.entity(tools.u('da', tube)) || tools.key('project', '50000000-0000-7000-8000-000000000001') || tools.key('model', tools.u('d2', 1))
    || tools.key('model_organization', '20000000-0000-7000-8000-000000000001') || jsonb_build_object('table_name_id', 'assets', 'name', 'tube ' || tube)) FROM generate_series(1, 3) tube;
  PERFORM tools.template(1, 'weigh a tube'), tools.tube(11, 1, 'tube', 'input', 'input'), tools.number(12, 1, 'mass', 'output'), tools.publish(1);
  PERFORM tools.template(2, 'weigh a batch'), tools.batch(21, 2, 1);
  PERFORM tools.step(21, 2, 1, 'weigh', 0, 21, '{"waits_for_batch":false}'), tools.step(22, 2, 1, 'read', 1, 21, '{"waits_for_batch":true}');
  PERFORM tools.bind(step, step, 11, 21) FROM generate_series(21, 22) step;
  PERFORM tools.follow(21, 22), tools.state_failure(2), tools.publish(2);
  PERFORM tools.template(3, 'fill a tube'), tools.tube(31, 3, 'product', 'output', 'produced'), tools.publish(3);
  PERFORM tools.template(4, 'pool tubes'), tools.batch(41, 4, 2), tools.publish(4);
  PERFORM tools.template(5, 'handle a tube'), tools.tube(51, 5, 'tube', 'input', 'input'), tools.step(51, 5, 1, 'weigh', 0, NULL, '{"optional":true}'), tools.bind(51, 51, 11, 51), tools.publish(5);
  PERFORM tools.template(6, 'open a sealed tube'), tools.tube(61, 6, 'tube', 'input', 'input'), tools.forbid_origin(6, 6, 61, 11), tools.publish(6);
  PERFORM tools.template(7, 'dry a batch'), tools.batch(71, 7, 1), tools.number(72, 7, 'mass', 'local'), tools.step(71, 7, 1, 'dry', 0, 71);
  PERFORM tools.repeat_while(7, 7, 71, 'mass > 5'), tools.bind(71, 71, 11, 71), tools.bind(72, 71, 12, 72), tools.state_failure(7), tools.publish(7);
  PERFORM tools.run(1, 2), tools.gather(1, 1, 21, 2);
END
$$;
-- Empties the laboratory for the next permutation. An organization identifier stays retired while its audit
-- events stand, so they go too.
CREATE PROCEDURE tools.clear() LANGUAGE plpgsql AS $$
BEGIN
  PERFORM set_config('role', 'none', false), set_config('client_min_messages', 'warning', false);
  TRUNCATE public.users, public.namespaces, public.audit_events CASCADE;
END
$$;
GRANT EXECUTE ON ALL ROUTINES IN SCHEMA tools TO authenticated;
