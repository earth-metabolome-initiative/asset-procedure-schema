-- One organization with one project, founded by the first of two users, and helpers that author
-- templates and run procedures in that project. Each behaviour file includes it inside its own
-- transaction and continues as the founder under the `authenticated` role. The users are inserted with fixed
-- owned namespaces, `30000000-0000-7000-8000-000000000001` for the founder and
-- `30000000-0000-7000-8000-000000000002` for the second user, so files can name rows by literal pairs.
INSERT INTO users (id, owned_namespace_id) VALUES
  ('10000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001'),
  ('10000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000002');

CREATE FUNCTION pg_temp.act(principal TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT set_config('app.user_id', coalesce(principal, ''), false), set_config('app.installation_namespace_id', '', false),
         set_config('app.installation_id', '', false), set_config('app.link_ids', '', false),
         set_config('app.verified_email', '', false)
$$;
-- The namespace holding the row a file names by its identifier alone, which every file keeps unique
-- across namespaces.
CREATE FUNCTION pg_temp.ns(row_id UUID) RETURNS UUID LANGUAGE sql STABLE SECURITY DEFINER AS $$
  SELECT found.namespace_id FROM (
    SELECT resource.namespace_id FROM public.resources resource WHERE resource.id = row_id
    UNION ALL SELECT slot.namespace_id FROM public.procedure_template_slots slot WHERE slot.id = row_id
    UNION ALL SELECT step.namespace_id FROM public.procedure_template_steps step WHERE step.id = row_id
    UNION ALL SELECT parameter.namespace_id FROM public.procedure_template_parameters parameter WHERE parameter.id = row_id
    UNION ALL SELECT rule.namespace_id FROM public.procedure_template_rules rule WHERE rule.id = row_id
    UNION ALL SELECT binding.namespace_id FROM public.procedure_assets binding WHERE binding.id = row_id
  ) found
$$;
CREATE FUNCTION pg_temp.create_ownable(ownable UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id,
      created_by_id, kind, parent_kind)
    VALUES ((SELECT authz.caller_namespace()), ownable, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', authz.caller_id(), 'ownable', 'project');
$$;
-- The caller invites the member, who accepts, as an organization admin and the invitee do.
CREATE FUNCTION pg_temp.add_member(organization UUID, member UUID) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  inviter TEXT := current_setting('app.user_id');
  email TEXT := current_setting('app.verified_email');
  invitation UUID := gen_random_uuid();
  invitation_namespace UUID := (SELECT authz.caller_namespace());
BEGIN
  INSERT INTO public.invitations (namespace_id, id, organization_namespace_id, organization_id, email, expires_at, invited_by_id)
    VALUES (invitation_namespace, invitation, pg_temp.ns(organization), organization, member || '@example.com',
      now() + interval '1 day', inviter::uuid);
  PERFORM set_config('app.user_id', member::text, false), set_config('app.verified_email', member || '@example.com', false);
  INSERT INTO public.memberships (organization_namespace_id, organization_id, user_id, state, invitation_namespace_id, invitation_id)
    VALUES (pg_temp.ns(organization), organization, member, 'active', invitation_namespace, invitation);
  PERFORM set_config('app.user_id', inviter, false), set_config('app.verified_email', email, false);
END
$$;
-- The namespace of the organization owning the resource a file names by its identifier alone.
CREATE FUNCTION pg_temp.organization_ns(resource_id UUID) RETURNS UUID LANGUAGE sql STABLE SECURITY DEFINER AS $$
  SELECT resource.organization_namespace_id FROM public.resources resource WHERE resource.id = resource_id
$$;
-- The organization owning that resource.
CREATE FUNCTION pg_temp.organization(resource_id UUID) RETURNS UUID LANGUAGE sql STABLE SECURITY DEFINER AS $$
  SELECT resource.organization_id FROM public.resources resource WHERE resource.id = resource_id
$$;
-- A model with its complete ancestor rows, held by `model_table` as its most concrete table.
CREATE FUNCTION pg_temp.new_model(model UUID, model_name TEXT, parent UUID, model_table public.table_kind DEFAULT 'asset_models')
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.create_ownable(model);
  INSERT INTO public.asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, name, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
    VALUES ((SELECT authz.caller_namespace()), model, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', model_table, model_name, pg_temp.ns(parent), parent,
      pg_temp.organization_ns(parent), pg_temp.organization(parent));
$$;
-- A drawing of the fixture's project holding `drawing_svg`.
CREATE FUNCTION pg_temp.new_drawing(drawing UUID, drawing_name TEXT, drawing_svg TEXT) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.create_ownable(drawing);
  INSERT INTO public.drawings (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, name, svg)
    VALUES ((SELECT authz.caller_namespace()), drawing, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'drawings', drawing_name, drawing_svg);
$$;
-- Shows `model` by `drawing` in the view `view_name`.
CREATE FUNCTION pg_temp.show_model(model UUID, view_name TEXT, drawing UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.asset_model_drawings (asset_model_namespace_id, asset_model_id, view_id, organization_namespace_id, organization_id,
      drawing_namespace_id, drawing_id)
    VALUES (pg_temp.ns(model), model, view_name, pg_temp.organization_ns(model), pg_temp.organization(model), pg_temp.ns(drawing), drawing);
$$;
CREATE FUNCTION pg_temp.new_asset(asset UUID, asset_name TEXT, model UUID, asset_table public.table_kind DEFAULT 'assets')
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.create_ownable(asset);
  INSERT INTO public.assets (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id, name)
    VALUES ((SELECT authz.caller_namespace()), asset, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', asset_table, pg_temp.ns(model), model,
      pg_temp.organization_ns(model), pg_temp.organization(model), asset_name);
$$;
-- The identity of the file `attach_file` attaches to `asset`.
CREATE FUNCTION pg_temp.file_id(asset UUID) RETURNS BYTEA LANGUAGE sql IMMUTABLE AS $$
  SELECT sha256(asset::text::bytea)
$$;
-- Attaches a file to `asset` as the caller, before its `digital_assets` row names it.
CREATE FUNCTION pg_temp.attach_file(asset UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.connetto_file_attachments (organization_namespace_id, organization_id, resource_namespace_id, resource_id, file_id,
      attached_by_user_id)
    VALUES (pg_temp.organization_ns(asset), pg_temp.organization(asset), pg_temp.ns(asset), asset, pg_temp.file_id(asset),
      (SELECT authz.user_id()));
$$;
CREATE FUNCTION pg_temp.new_template(template UUID, template_name TEXT, template_table public.table_kind DEFAULT 'procedure_templates')
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.create_ownable(template);
  INSERT INTO public.procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
    VALUES ((SELECT authz.caller_namespace()), template, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', template_table, template_name, (SELECT authz.caller_namespace()), template, (SELECT authz.caller_namespace()), template);
$$;
CREATE FUNCTION pg_temp.new_slot(slot UUID, template UUID, slot_name TEXT, model UUID, role TEXT, minimum INTEGER, maximum INTEGER)
RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_slots
    (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name,
      asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count)
    VALUES ((SELECT authz.caller_namespace()), slot, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      pg_temp.ns(template), template, slot_name, pg_temp.ns(model), model, pg_temp.organization_ns(model), pg_temp.organization(model),
      role, minimum, maximum);
$$;
-- A rule of `template`, written as the owner since no client role writes the rule tables.
CREATE FUNCTION pg_temp.new_rule(rule UUID, template UUID, rule_expression TEXT) RETURNS VOID LANGUAGE sql SECURITY DEFINER AS $$
  INSERT INTO public.procedure_template_rules (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
      procedure_template_id, expression)
    VALUES (pg_temp.ns(template), rule, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      pg_temp.ns(template), template, rule_expression);
$$;
-- Guards the alternative at `alternative_position` of `step` by `rule`, written as the owner since no client role writes a rule key.
CREATE FUNCTION pg_temp.alternative_rule(step UUID, alternative_position INTEGER, rule UUID) RETURNS VOID LANGUAGE sql SECURITY DEFINER AS $$
  UPDATE public.procedure_template_step_alternatives SET rule_namespace_id = pg_temp.ns(rule), rule_id = rule
    WHERE step_id = step AND position = alternative_position;
$$;
-- Decides the repetition of `step` by `rule`, written as the owner since no client role writes a rule key.
CREATE FUNCTION pg_temp.decision_rule(step UUID, rule UUID) RETURNS VOID LANGUAGE sql SECURITY DEFINER AS $$
  UPDATE public.procedure_template_steps SET decision_rule_namespace_id = pg_temp.ns(rule), decision_rule_id = rule WHERE id = step;
$$;
CREATE FUNCTION pg_temp.new_alternative(step UUID, child UUID, alternative_position INTEGER) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
      child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id,
      organization_namespace_id, organization_id, position)
    SELECT step_row.namespace_id, step_row.id, step_row.parent_template_namespace_id, step_row.parent_template_id, pg_temp.ns(child), child,
      pg_temp.organization_ns(child), pg_temp.organization(child), step_row.organization_namespace_id, step_row.organization_id,
      alternative_position
    FROM public.procedure_template_steps step_row WHERE step_row.id = step;
$$;
-- A step running `child`, its first alternative.
CREATE FUNCTION pg_temp.new_step(step UUID, parent UUID, child UUID, step_name TEXT, step_position INTEGER) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id,
      parent_template_id, name, position)
    VALUES ((SELECT authz.caller_namespace()), step, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      pg_temp.ns(parent), parent, step_name, step_position);
  SELECT pg_temp.new_alternative(step, child, 0);
$$;
CREATE FUNCTION pg_temp.new_edge(predecessor UUID, successor UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_step_edges
    (predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id, parent_template_namespace_id,
      parent_template_id, organization_namespace_id, organization_id, predecessor_position, successor_position)
    SELECT before.namespace_id, before.id, after.namespace_id, after.id, before.parent_template_namespace_id, before.parent_template_id,
      before.organization_namespace_id, before.organization_id, before.position, after.position
    FROM public.procedure_template_steps before, public.procedure_template_steps after
    WHERE before.id = predecessor AND after.id = successor;
$$;
CREATE FUNCTION pg_temp.new_binding(step UUID, child_slot UUID, parent_slot UUID) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_template_slot_bindings
    (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id,
      child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id,
      parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id,
      parent_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id, child_role_id, parent_role_id,
      child_minimum_count, child_maximum_count, organization_namespace_id, organization_id)
    SELECT pg_temp.ns(step), step, child.namespace_id, child.id, parent.procedure_template_namespace_id, parent.procedure_template_id,
      child.procedure_template_namespace_id, child.procedure_template_id, child.organization_namespace_id, child.organization_id,
      parent.namespace_id, parent.id, child.asset_model_namespace_id, child.asset_model_id, parent.asset_model_namespace_id,
      parent.asset_model_id, parent.asset_model_organization_namespace_id, parent.asset_model_organization_id, child.role_id, parent.role_id,
      child.minimum_count, child.maximum_count, parent.organization_namespace_id, parent.organization_id
    FROM public.procedure_template_slots child, public.procedure_template_slots parent
    WHERE child.id = child_slot AND parent.id = parent_slot;
$$;
-- A run of `template`, at `iteration` of its step when it has one.
CREATE FUNCTION pg_temp.new_procedure(procedure UUID, template UUID, status TEXT, parent UUID, step UUID, iteration BIGINT DEFAULT 1,
    procedure_table public.table_kind DEFAULT 'procedures')
RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.create_ownable(procedure);
  INSERT INTO public.procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
      table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id,
      parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id,
      iteration, started_at, performed_by_id)
    SELECT (SELECT authz.caller_namespace()), procedure, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', procedure_table, pg_temp.ns(template), template,
      status, pg_temp.ns(parent), parent, parent_procedure.procedure_template_namespace_id, parent_procedure.procedure_template_id,
      pg_temp.ns(step), step, coalesce(parent_procedure.root_procedure_namespace_id, (SELECT authz.caller_namespace())),
      coalesce(parent_procedure.root_procedure_id, procedure), new_procedure.iteration,
      CASE WHEN status = 'planned' THEN NULL ELSE now() END, authz.caller_id()
    FROM (SELECT) single
    LEFT JOIN public.procedures parent_procedure ON parent_procedure.id = parent;
$$;
-- Binds an asset, or only a model when `asset` is NULL, inheriting the parent's row of the same asset when the
-- procedure's step binds the slot, or `inherited_binding` when given.
CREATE FUNCTION pg_temp.bind_model(binding UUID, procedure UUID, slot UUID, asset UUID, model UUID, inherited_binding UUID DEFAULT NULL)
RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_assets (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id,
      procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id,
      slot_role_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id,
      asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id, parent_procedure_asset_namespace_id,
      parent_procedure_asset_id, parent_procedure_namespace_id, parent_procedure_id)
    SELECT (SELECT authz.caller_namespace()), binding, executed.organization_namespace_id, executed.organization_id, executed.namespace_id,
      procedure, executed.procedure_template_namespace_id, executed.procedure_template_id, template_slot.namespace_id, slot,
      template_slot.asset_model_namespace_id, template_slot.asset_model_id, template_slot.role_id, pg_temp.ns(model), model,
      pg_temp.organization_ns(model), pg_temp.organization(model), pg_temp.ns(asset), asset, pg_temp.organization_ns(asset),
      pg_temp.organization(asset), inherited.namespace_id, inherited.id,
      CASE WHEN inherited.id IS NOT NULL THEN executed.parent_procedure_namespace_id END,
      CASE WHEN inherited.id IS NOT NULL THEN executed.parent_procedure_id END
    FROM public.procedures executed
    JOIN public.procedure_template_slots template_slot ON template_slot.id = slot
    LEFT JOIN LATERAL (
      SELECT inherited.namespace_id, inherited.id FROM public.procedure_template_slot_bindings step_binding
        JOIN public.procedure_assets inherited
          ON (inherited.procedure_namespace_id, inherited.procedure_id) = (executed.parent_procedure_namespace_id, executed.parent_procedure_id)
            AND (inherited.slot_namespace_id, inherited.slot_id) = (step_binding.parent_slot_namespace_id, step_binding.parent_slot_id)
      WHERE (step_binding.step_namespace_id, step_binding.step_id) = (executed.step_namespace_id, executed.step_id)
        AND (step_binding.child_slot_namespace_id, step_binding.child_slot_id) = (template_slot.namespace_id, template_slot.id)
        AND inherited.asset_id IS NOT DISTINCT FROM asset
        AND (inherited_binding IS NULL OR inherited.id = inherited_binding)
      LIMIT 1) inherited ON true
    WHERE executed.id = procedure;
$$;
CREATE FUNCTION pg_temp.bind(binding UUID, procedure UUID, slot UUID, asset UUID) RETURNS VOID LANGUAGE sql AS $$
  SELECT pg_temp.bind_model(binding, procedure, slot, asset, (SELECT bound.model_id FROM public.assets bound WHERE bound.id = asset));
$$;
-- Records a number, as a device does.
CREATE FUNCTION pg_temp.record_number(procedure UUID, parameter UUID, recorded DOUBLE PRECISION, reason TEXT DEFAULT NULL) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.procedure_parameter_values
    (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id,
      value_kind_id, organization_namespace_id, organization_id, number_value, deviation_reason)
    SELECT executed.namespace_id, procedure, read_parameter.namespace_id, parameter, executed.procedure_template_namespace_id,
      executed.procedure_template_id, 'number', executed.organization_namespace_id, executed.organization_id, recorded, reason
    FROM public.procedures executed
    JOIN public.procedure_template_parameters read_parameter ON read_parameter.id = parameter
    WHERE executed.id = procedure;
$$;
-- Records the outcome of a flowing asset, named by its parent binding, at an iteration of a step.
CREATE FUNCTION pg_temp.decide(parent UUID, step UUID, flowing UUID, iteration BIGINT, outcome TEXT, run UUID, reason TEXT DEFAULT NULL,
    proposed TEXT DEFAULT NULL, override TEXT DEFAULT NULL) RETURNS VOID LANGUAGE plpgsql AS $$
DECLARE
  decision public.procedure_decisions;
BEGIN
  INSERT INTO public.procedure_decisions (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id,
      parent_template_namespace_id, parent_template_id, for_each_asset_namespace_id, for_each_asset_id, iteration, organization_namespace_id,
      organization_id, decision_kind_id, attempt, override_reason, decided_by_id, decided_at)
    SELECT parent_run.namespace_id, gen_random_uuid(), parent_run.namespace_id, parent_run.id, pg_temp.ns(step), step,
      parent_run.procedure_template_namespace_id, parent_run.procedure_template_id, binding.asset_namespace_id, binding.asset_id,
      decide.iteration, parent_run.organization_namespace_id, parent_run.organization_id, 'loop', 1, override, authz.caller_id(), now()
    FROM public.procedures parent_run
    JOIN public.procedure_assets binding ON binding.id = flowing
    WHERE parent_run.id = parent
    RETURNING * INTO decision;
  INSERT INTO public.procedure_loop_decisions (namespace_id, id, organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, outcome_id,
      proposed_outcome_id, note)
    VALUES (decision.namespace_id, decision.id, decision.organization_namespace_id, decision.organization_id, decision.parent_procedure_namespace_id,
      decision.parent_procedure_id, outcome, proposed, reason);
END;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.ns(UUID), pg_temp.organization_ns(UUID), pg_temp.organization(UUID), pg_temp.create_ownable(UUID),
  pg_temp.add_member(UUID, UUID),
  pg_temp.new_model(UUID, TEXT, UUID, public.table_kind), pg_temp.new_drawing(UUID, TEXT, TEXT), pg_temp.show_model(UUID, TEXT, UUID), pg_temp.new_asset(UUID, TEXT, UUID, public.table_kind),
  pg_temp.file_id(UUID), pg_temp.attach_file(UUID),
  pg_temp.new_template(UUID, TEXT, public.table_kind), pg_temp.new_slot(UUID, UUID, TEXT, UUID, TEXT, INTEGER, INTEGER),
  pg_temp.new_rule(UUID, UUID, TEXT), pg_temp.alternative_rule(UUID, INTEGER, UUID), pg_temp.decision_rule(UUID, UUID),
  pg_temp.new_alternative(UUID, UUID, INTEGER), pg_temp.new_step(UUID, UUID, UUID, TEXT, INTEGER),
  pg_temp.new_edge(UUID, UUID), pg_temp.new_binding(UUID, UUID, UUID),
  pg_temp.new_procedure(UUID, UUID, TEXT, UUID, UUID, BIGINT, public.table_kind), pg_temp.bind_model(UUID, UUID, UUID, UUID, UUID, UUID),
  pg_temp.bind(UUID, UUID, UUID, UUID), pg_temp.record_number(UUID, UUID, DOUBLE PRECISION, TEXT),
  pg_temp.decide(UUID, UUID, UUID, BIGINT, TEXT, UUID, TEXT, TEXT, TEXT) TO authenticated, bot_installation, delegated;

SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SET ROLE authenticated;
INSERT INTO organizations (namespace_id, id, created_by_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
