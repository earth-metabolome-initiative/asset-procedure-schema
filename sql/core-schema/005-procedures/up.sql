CREATE TABLE procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    status_id TEXT NOT NULL DEFAULT 'planned' REFERENCES procedure_statuses (id),
    parent_procedure_namespace_id UUID,
    parent_procedure_id UUID,
    parent_template_namespace_id UUID,
    parent_template_id UUID,
    step_namespace_id UUID,
    step_id UUID,
    root_procedure_namespace_id UUID NOT NULL,
    root_procedure_id UUID NOT NULL,
    repeat_procedure_asset_namespace_id UUID,
    repeat_procedure_asset_id UUID,
    planned_for TIMESTAMPTZ,
    started_at TIMESTAMPTZ CHECK (started_at <= now() + interval '5 minutes'),
    ended_at TIMESTAMPTZ CHECK (ended_at <= now() + interval '5 minutes'),
    performed_by_id UUID REFERENCES users (id),
    performed_by_installation_namespace_id UUID,
    performed_by_installation_id UUID,
    FOREIGN KEY (organization_namespace_id, organization_id, performed_by_installation_namespace_id, performed_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    CONSTRAINT procedures_installation_performer_pair CHECK ((performed_by_installation_namespace_id IS NULL) = (performed_by_installation_id IS NULL)),
    CONSTRAINT procedures_single_performer CHECK (performed_by_id IS NULL OR performed_by_installation_id IS NULL),
    note TEXT CHECK (note <> '' AND length(note) <= 65536),
    CHECK ((parent_procedure_namespace_id, parent_procedure_id) <> (namespace_id, id)),
    CHECK ((parent_procedure_id IS NULL) = (step_id IS NULL)),
    CHECK ((parent_procedure_id IS NULL) = (parent_template_id IS NULL)),
    CHECK (repeat_procedure_asset_id IS NULL OR step_id IS NOT NULL),
    CHECK (status_id <> 'planned' OR (started_at IS NULL AND ended_at IS NULL)),
    CHECK (status_id <> 'in_progress' OR (started_at IS NOT NULL AND ended_at IS NULL)),
    CHECK (status_id <> 'completed' OR (started_at IS NOT NULL AND ended_at IS NOT NULL)),
    CHECK (status_id <> 'aborted' OR ended_at IS NOT NULL),
    CHECK (status_id <> 'skipped' OR (step_id IS NOT NULL AND started_at IS NULL AND ended_at IS NOT NULL)),
    CHECK ((parent_procedure_id IS NULL) = ((root_procedure_namespace_id, root_procedure_id) = (namespace_id, id))),
    CHECK (ended_at >= started_at),
    CHECK (status_id NOT IN ('in_progress', 'completed')
        OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- A child runs in its parent's project. Moving a run moves its whole tree in one transaction.
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    parent_procedure_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived),
    UNIQUE (organization_namespace_id, organization_id, namespace_id, id, archived),
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, procedure_template_archived) REFERENCES procedure_templates (namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, parent_procedure_archived)
        REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id) REFERENCES procedure_templates (namespace_id, id),
    CHECK ((parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL)),
    CHECK ((parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)),
    CHECK ((step_namespace_id IS NULL) = (step_id IS NULL)),
    CHECK ((repeat_procedure_asset_namespace_id IS NULL) = (repeat_procedure_asset_id IS NULL))
);
COMMENT ON TABLE procedures IS 'A procedure is one execution of a published template. A composite template runs as a parent procedure whose children each execute one of its steps, once, or once per asset of the step''s repeat slot.';
COMMENT ON COLUMN procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedures.id IS 'Identifier of the connetto `resource` of kind `''ownable''` this procedure extends.';
COMMENT ON COLUMN procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedures.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN procedures.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN procedures.project_id IS 'connetto project holding the procedure.';
COMMENT ON COLUMN procedures.table_name_id IS 'Most concrete APS table holding this procedure.';
COMMENT ON COLUMN procedures.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedures.procedure_template_id IS 'Template the procedure executes.';
COMMENT ON COLUMN procedures.status_id IS 'Lifecycle status, `planned`, `in_progress`, `completed`, `aborted` or `skipped`. Only a step is skipped, and skipping a non-optional step records a deviation whose reason is in `note`.';
COMMENT ON COLUMN procedures.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedures.parent_procedure_id IS 'Procedure whose step this procedure executes.';
COMMENT ON COLUMN procedures.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedures.parent_template_id IS 'Template of the parent procedure.';
COMMENT ON COLUMN procedures.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedures.step_id IS 'The step of the parent template this procedure executes.';
COMMENT ON COLUMN procedures.root_procedure_namespace_id IS 'Namespace of `root_procedure_id`.';
COMMENT ON COLUMN procedures.root_procedure_id IS 'Top-level procedure of the run this procedure belongs to, itself for a procedure without a parent.';
COMMENT ON COLUMN procedures.repeat_procedure_asset_namespace_id IS 'Namespace of `repeat_procedure_asset_id`.';
COMMENT ON COLUMN procedures.repeat_procedure_asset_id IS 'Parent binding of the repeat slot this run of a repeated step is for.';
COMMENT ON COLUMN procedures.planned_for IS 'When the procedure is planned to happen.';
COMMENT ON COLUMN procedures.started_at IS 'When the procedure started, by the clock of the device that recorded it, which uploads the change later when offline. A time entered by hand may lie earlier, and none lies beyond the clock tolerance ahead.';
COMMENT ON COLUMN procedures.ended_at IS 'When the procedure completed, was aborted or was skipped, by the same device clock and under the same bound as `started_at`.';
COMMENT ON COLUMN procedures.performed_by_id IS 'connetto user who performed the procedure.';
COMMENT ON COLUMN procedures.note IS 'Free-text note, editable in every status.';
COMMENT ON COLUMN procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedures.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN procedures.procedure_template_archived IS 'Archive state of the row named by `procedure_template_id`.';
COMMENT ON COLUMN procedures.parent_procedure_archived IS 'Archive state of the row named by `parent_procedure_id`.';
CREATE INDEX ON procedures (procedure_template_namespace_id, procedure_template_id);
CREATE INDEX ON procedures (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id);
CREATE INDEX ON procedures (root_procedure_namespace_id, root_procedure_id);
CREATE INDEX ON procedures (performed_by_id);
CREATE INDEX ON procedures (performed_by_installation_namespace_id, performed_by_installation_id);
CREATE INDEX ON procedures (repeat_procedure_asset_namespace_id, repeat_procedure_asset_id);
-- A step runs at most once under a parent, and a repeated step at most once
-- per bound asset of its repeat slot, aborted attempts aside.
CREATE UNIQUE INDEX procedures_step_once ON procedures (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id, step_namespace_id, step_id, organization_namespace_id, organization_id)
    WHERE repeat_procedure_asset_id IS NULL AND status_id <> 'aborted';
CREATE UNIQUE INDEX procedures_repeat_once ON procedures (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id, step_namespace_id, step_id, repeat_procedure_asset_namespace_id, repeat_procedure_asset_id, organization_namespace_id, organization_id)
    WHERE repeat_procedure_asset_id IS NOT NULL AND status_id <> 'aborted';
CREATE INDEX ON procedures (status_id);
CREATE INDEX ON procedures (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id);
CREATE INDEX ON procedures (table_name_id);
INSERT INTO table_names (id) VALUES ('procedures');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedures', 'procedures');
UPDATE table_names SET instance_table_name_id = 'procedures' WHERE id = 'procedure_templates';

CREATE TABLE procedure_assets (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    status_id TEXT NOT NULL DEFAULT 'planned',
    slot_namespace_id UUID NOT NULL,
    slot_id UUID NOT NULL,
    slot_asset_model_namespace_id UUID NOT NULL,
    slot_asset_model_id UUID NOT NULL,
    slot_role_id TEXT NOT NULL,
    asset_model_namespace_id UUID NOT NULL,
    asset_model_id UUID NOT NULL,
    asset_model_organization_namespace_id UUID NOT NULL,
    asset_model_organization_id UUID NOT NULL,
    asset_namespace_id UUID,
    asset_id UUID,
    asset_organization_namespace_id UUID,
    asset_organization_id UUID,
    CHECK ((asset_organization_namespace_id IS NULL) = (asset_id IS NULL)),
    CHECK ((asset_organization_id IS NULL) = (asset_id IS NULL)),
    parent_procedure_asset_namespace_id UUID,
    parent_procedure_asset_id UUID,
    parent_procedure_namespace_id UUID,
    parent_procedure_id UUID,
    parent_template_namespace_id UUID,
    parent_template_id UUID,
    CHECK ((parent_procedure_asset_id IS NULL) = (parent_procedure_id IS NULL)),
    CHECK ((parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)),
    UNIQUE (procedure_namespace_id, procedure_id, slot_namespace_id, slot_id, asset_namespace_id, asset_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_namespace_id, procedure_id, asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, status_id),
    FOREIGN KEY (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (slot_namespace_id, slot_id, procedure_template_namespace_id, procedure_template_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id),
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, slot_asset_model_namespace_id, slot_asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (asset_namespace_id, asset_id, asset_model_namespace_id, asset_model_id, asset_organization_namespace_id, asset_organization_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (procedure_namespace_id, procedure_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) REFERENCES procedures (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_procedure_asset_namespace_id, parent_procedure_asset_id, parent_procedure_namespace_id, parent_procedure_id, asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id)
        REFERENCES procedure_assets (namespace_id, id, procedure_namespace_id, procedure_id, asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    asset_archived BOOLEAN NOT NULL DEFAULT FALSE,
    asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_namespace_id, asset_id, asset_archived, asset_organization_namespace_id, asset_organization_id) REFERENCES assets (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_archived, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (namespace_id, id),
    CHECK ((asset_namespace_id IS NULL) = (asset_id IS NULL)),
    CHECK ((parent_procedure_asset_namespace_id IS NULL) = (parent_procedure_asset_id IS NULL)),
    CHECK ((parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL))
);
COMMENT ON TABLE procedure_assets IS 'The only place a procedure names an asset. `asset_id` stays NULL when the asset''s model is known but its identity is not tracked. The status is a copy of the procedure''s, kept by the cascade, so closed procedures can be guarded and aborted or skipped ones excluded from the uniqueness of production and consumption. A row filling a child slot its step binds names the parent''s row, and only rows without one count towards that uniqueness.';
COMMENT ON COLUMN procedure_assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_assets.id IS 'Identifier of the binding.';
COMMENT ON COLUMN procedure_assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_assets.organization_id IS 'connetto organization owning the procedure.';
COMMENT ON COLUMN procedure_assets.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_assets.procedure_id IS 'Procedure binding the asset.';
COMMENT ON COLUMN procedure_assets.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_assets.procedure_template_id IS 'Template of the procedure.';
COMMENT ON COLUMN procedure_assets.status_id IS 'Status of the procedure, kept equal by the cascade.';
COMMENT ON COLUMN procedure_assets.slot_namespace_id IS 'Namespace of `slot_id`.';
COMMENT ON COLUMN procedure_assets.slot_id IS 'Slot the asset fills.';
COMMENT ON COLUMN procedure_assets.slot_asset_model_namespace_id IS 'Namespace of `slot_asset_model_id`.';
COMMENT ON COLUMN procedure_assets.slot_asset_model_id IS 'Model of the slot.';
COMMENT ON COLUMN procedure_assets.slot_role_id IS 'Role of the slot.';
COMMENT ON COLUMN procedure_assets.asset_model_namespace_id IS 'Namespace of `asset_model_id`.';
COMMENT ON COLUMN procedure_assets.asset_model_id IS 'Model of the asset, equal to or below the slot''s.';
COMMENT ON COLUMN procedure_assets.asset_model_organization_namespace_id IS 'Namespace of `asset_model_organization_id`.';
COMMENT ON COLUMN procedure_assets.asset_model_organization_id IS 'connetto organization owning the row named by `asset_model_id`.';
COMMENT ON COLUMN procedure_assets.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN procedure_assets.asset_id IS 'Tracked asset, NULL when only its model is known.';
COMMENT ON COLUMN procedure_assets.asset_organization_namespace_id IS 'Namespace of `asset_organization_id`.';
COMMENT ON COLUMN procedure_assets.asset_organization_id IS 'connetto organization owning the row named by `asset_id`.';
COMMENT ON COLUMN procedure_assets.parent_procedure_asset_namespace_id IS 'Namespace of `parent_procedure_asset_id`.';
COMMENT ON COLUMN procedure_assets.parent_procedure_asset_id IS 'Parent procedure''s binding this row inherits through the step''s slot binding.';
COMMENT ON COLUMN procedure_assets.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_assets.parent_procedure_id IS 'Parent of the procedure, set exactly on a row that inherits a parent binding.';
COMMENT ON COLUMN procedure_assets.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_assets.parent_template_id IS 'Template of the procedure''s parent, copied from the procedure on insert.';
COMMENT ON COLUMN procedure_assets.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_assets.asset_archived IS 'Archive state of the row named by `asset_id`.';
COMMENT ON COLUMN procedure_assets.asset_model_archived IS 'Archive state of the row named by `asset_model_id`.';
CREATE INDEX ON procedure_assets (asset_namespace_id, asset_id);
CREATE INDEX ON procedure_assets (slot_namespace_id, slot_id);
CREATE INDEX ON procedure_assets (parent_procedure_asset_namespace_id, parent_procedure_asset_id);
CREATE INDEX ON procedure_assets (asset_model_namespace_id, asset_model_id, slot_asset_model_namespace_id, slot_asset_model_id);
INSERT INTO table_names (id) VALUES ('procedure_assets');

CREATE TABLE procedure_parameter_values (
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    parameter_namespace_id UUID NOT NULL,
    parameter_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    status_id TEXT NOT NULL DEFAULT 'planned',
    value_kind_id TEXT NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    boolean_value BOOLEAN,
    PRIMARY KEY (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, organization_namespace_id, organization_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_parameter_values IS 'The value a procedure records for a parameter its template declares. The status is a copy of the procedure''s, kept by the cascade.';
COMMENT ON COLUMN procedure_parameter_values.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_parameter_values.procedure_id IS 'Procedure recording the value.';
COMMENT ON COLUMN procedure_parameter_values.parameter_namespace_id IS 'Namespace of `parameter_id`.';
COMMENT ON COLUMN procedure_parameter_values.parameter_id IS 'Parameter of the procedure''s template.';
COMMENT ON COLUMN procedure_parameter_values.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_parameter_values.procedure_template_id IS 'Template of the procedure.';
COMMENT ON COLUMN procedure_parameter_values.status_id IS 'Status of the procedure, kept equal by the cascade.';
COMMENT ON COLUMN procedure_parameter_values.value_kind_id IS 'Kind of the parameter''s value.';
COMMENT ON COLUMN procedure_parameter_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_parameter_values.organization_id IS 'connetto organization owning the procedure.';
COMMENT ON COLUMN procedure_parameter_values.number_value IS 'Value of a number parameter, in the parameter''s unit.';
COMMENT ON COLUMN procedure_parameter_values.text_value IS 'Value of a text parameter.';
COMMENT ON COLUMN procedure_parameter_values.boolean_value IS 'Value of a boolean parameter.';
COMMENT ON COLUMN procedure_parameter_values.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON procedure_parameter_values (parameter_namespace_id, parameter_id);
INSERT INTO table_names (id) VALUES ('procedure_parameter_values');

-- Locks a procedure row of an organization, so the checks that read the
-- procedure's bindings, values or children run one after the writes to them.
CREATE FUNCTION lock_procedure(locked_organization_namespace_id UUID, locked_organization_id UUID, locked_procedure_namespace_id UUID, locked_procedure_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM procedure.id FROM public.procedures procedure
        WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (locked_procedure_namespace_id, locked_procedure_id, locked_organization_namespace_id, locked_organization_id)
        FOR NO KEY UPDATE;
END;
$$;
REVOKE ALL ON procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT, UPDATE (id) ON procedures TO aps_writer;
REVOKE ALL ON procedure_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_parameter_values FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON procedure_assets, procedure_parameter_values, memberships TO aps_writer;
ALTER FUNCTION lock_procedure(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_procedure(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether every required run of a step under a parent has closed as completed
-- or skipped, one run or one per parent binding of the step's repeat slot.
CREATE FUNCTION step_runs_closed(parent_namespace_id UUID, parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE WHEN step.repeat_slot_id IS NULL THEN EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (parent_namespace_id, parent_id) AND (run.step_namespace_id, run.step_id) = (step.namespace_id, step.id) AND run.status_id IN ('completed', 'skipped')
    ) ELSE NOT EXISTS (
        SELECT 1 FROM public.procedure_assets repeated
        WHERE (repeated.procedure_namespace_id, repeated.procedure_id) = (parent_namespace_id, parent_id) AND (repeated.slot_namespace_id, repeated.slot_id) = (step.repeat_slot_namespace_id, step.repeat_slot_id)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedures run
              WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (parent_namespace_id, parent_id) AND (run.step_namespace_id, run.step_id) = (step.namespace_id, step.id)
                AND (run.repeat_procedure_asset_namespace_id, run.repeat_procedure_asset_id) = (repeated.namespace_id, repeated.id) AND run.status_id IN ('completed', 'skipped')
          )
    ) END
    FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id)
$$;
ALTER FUNCTION step_runs_closed(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION step_runs_closed(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Rejects starting a step whose predecessor under the same parent has not
-- closed all its runs. An optional predecessor without a run in progress
-- counts as skipped.
CREATE FUNCTION require_predecessors_closed(procedure_id UUID, parent_namespace_id UUID, parent_id UUID, current_step_namespace_id UUID, current_step_id UUID)
RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_edges edge
        JOIN public.procedure_template_steps predecessor ON (predecessor.namespace_id, predecessor.id) = (edge.predecessor_step_namespace_id, edge.predecessor_step_id)
            AND (predecessor.organization_namespace_id, predecessor.organization_id) = (edge.organization_namespace_id, edge.organization_id)
        WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (current_step_namespace_id, current_step_id)
          AND NOT public.step_runs_closed(parent_namespace_id, parent_id, predecessor.namespace_id, predecessor.id)
          AND (NOT predecessor.optional OR EXISTS (
              SELECT 1 FROM public.procedures sibling
              WHERE (sibling.parent_procedure_namespace_id, sibling.parent_procedure_id) = (parent_namespace_id, parent_id)
                AND (sibling.step_namespace_id, sibling.step_id) = (edge.predecessor_step_namespace_id, edge.predecessor_step_id)
                AND sibling.status_id = 'in_progress'
          ))
    ) THEN
        RAISE EXCEPTION 'procedure % starts before a predecessor step closed', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

CREATE FUNCTION require_no_open_children(procedure_namespace_id UUID, procedure_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures child
        WHERE (child.parent_procedure_namespace_id, child.parent_procedure_id) = (procedure_namespace_id, procedure_id) AND child.status_id IN ('planned', 'in_progress')
    ) THEN
        RAISE EXCEPTION 'procedure % has children that are still open', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_no_open_children(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_no_open_children(UUID, UUID) FROM PUBLIC;

-- Rejects a skipped non-optional step without the reason in its note.
CREATE FUNCTION require_skip_reason(procedure_id UUID, skipped_step_namespace_id UUID, skipped_step_id UUID, reason TEXT) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF (reason IS NULL OR btrim(reason) = '') AND EXISTS (
        SELECT 1 FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (skipped_step_namespace_id, skipped_step_id) AND NOT step.optional
    ) THEN
        RAISE EXCEPTION 'procedure % skips a required step without a reason in its note', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_skip_reason(UUID, UUID, UUID, TEXT) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_skip_reason(UUID, UUID, UUID, TEXT) FROM PUBLIC;

-- Rejects running a template that is neither `published` nor, under a
-- parent, `deprecated`.
CREATE FUNCTION require_executable_template(procedure_id UUID, template_namespace_id UUID, template_id UUID, under_parent BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_templates template
        WHERE (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.state_id = 'published' OR (template.state_id = 'deprecated' AND under_parent))
    ) THEN
        RAISE EXCEPTION 'procedure % cannot execute template % in its state', procedure_id, template_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_executable_template(UUID, UUID, UUID, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_executable_template(UUID, UUID, UUID, BOOLEAN) FROM PUBLIC;

-- Rejects performer spoofing before foreign keys reveal whether the identity exists.
CREATE FUNCTION require_caller_performer() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT coalesce(
        (NEW.performed_by_id = authz.user_id()
            AND NEW.performed_by_installation_namespace_id IS NULL
            AND NEW.performed_by_id IN (SELECT performer.id FROM public.users performer))
        OR (authz.caller_kind() = 'bot_installation'
            AND NEW.performed_by_id IS NULL
            AND NEW.performed_by_installation_namespace_id = authz.acting_installation_namespace_id()
            AND NEW.performed_by_installation_id = authz.acting_installation_id()
            AND (NEW.organization_namespace_id, NEW.organization_id, NEW.performed_by_installation_namespace_id, NEW.performed_by_installation_id)
                IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation)),
        FALSE) THEN
        RAISE EXCEPTION 'procedure % names performer %, who is not the caller', NEW.id, coalesce(NEW.performed_by_id, NEW.performed_by_installation_id)
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION require_caller_performer() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_caller_performer() FROM PUBLIC;

CREATE FUNCTION guard_procedure() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
    repeat_slot_namespace_id UUID;
    repeat_slot UUID;
    template_table public.table_kind;
    instance_table public.table_kind;
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.parent_procedure_id IS NOT NULL THEN
            PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.parent_procedure_namespace_id, OLD.parent_procedure_id);
            SELECT parent.status_id INTO parent_status FROM public.procedures parent WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (OLD.parent_procedure_namespace_id, OLD.parent_procedure_id, OLD.organization_namespace_id, OLD.organization_id);
            IF parent_status IN ('completed', 'aborted', 'skipped') THEN
                RAISE EXCEPTION 'parent procedure % is %, so its step runs cannot be deleted', OLD.parent_procedure_id, parent_status
                    USING ERRCODE = 'check_violation';
            END IF;
        END IF;
        RETURN OLD;
    END IF;
    IF TG_OP = 'INSERT' THEN
        PERFORM public.require_table_path(NEW.table_name_id, NEW.id, TG_TABLE_NAME::public.table_kind);
        SELECT template.table_name_id INTO template_table FROM public.procedure_templates template
        WHERE (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id);
        instance_table := public.instance_table_name(template_table);
        IF instance_table IS DISTINCT FROM NEW.table_name_id THEN
            RAISE EXCEPTION 'procedure % does not name its template instance table', NEW.id USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.status_id NOT IN ('planned', 'in_progress') THEN
            RAISE EXCEPTION 'procedure % must be inserted as planned or in_progress', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        PERFORM public.require_executable_template(NEW.id, NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.parent_procedure_id IS NOT NULL);
        IF NEW.parent_procedure_id IS NOT NULL THEN
            PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
            SELECT parent.status_id INTO parent_status FROM public.procedures parent WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id);
            IF parent_status IS NULL OR parent_status IN ('completed', 'aborted', 'skipped')
                OR (parent_status = 'planned' AND NEW.status_id <> 'planned') THEN
                RAISE EXCEPTION 'procedure % cannot be % under a parent that is %', NEW.id, NEW.status_id, parent_status
                    USING ERRCODE = 'check_violation';
            END IF;
            SELECT step.repeat_slot_namespace_id, step.repeat_slot_id INTO repeat_slot_namespace_id, repeat_slot FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
            IF (repeat_slot IS NULL AND NEW.repeat_procedure_asset_id IS NOT NULL)
                OR (repeat_slot IS NOT NULL AND NOT EXISTS (
                    SELECT 1 FROM public.procedure_assets repeated
                    WHERE (repeated.namespace_id, repeated.id) = (NEW.repeat_procedure_asset_namespace_id, NEW.repeat_procedure_asset_id)
                      AND (repeated.procedure_namespace_id, repeated.procedure_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id)
                      AND (repeated.slot_namespace_id, repeated.slot_id) = (repeat_slot_namespace_id, repeat_slot)
                )) THEN
                RAISE EXCEPTION 'procedure % must name a parent binding of its step''s repeat slot, and only then', NEW.id
                    USING ERRCODE = 'check_violation';
            END IF;
            IF NEW.status_id = 'in_progress' THEN
                PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id);
            END IF;
        END IF;
        RETURN NEW;
    END IF;

    IF OLD.status_id IN ('completed', 'aborted', 'skipped') THEN
        IF NEW.status_id IS DISTINCT FROM OLD.status_id
            OR NEW.planned_for IS DISTINCT FROM OLD.planned_for
            OR NEW.started_at IS DISTINCT FROM OLD.started_at
            OR NEW.ended_at IS DISTINCT FROM OLD.ended_at
            OR (NEW.performed_by_id, NEW.performed_by_installation_namespace_id, NEW.performed_by_installation_id)
                IS DISTINCT FROM (OLD.performed_by_id, OLD.performed_by_installation_namespace_id, OLD.performed_by_installation_id) THEN
            RAISE EXCEPTION 'procedure % is %, so only its note can change', NEW.id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.status_id = 'skipped' THEN
            PERFORM public.require_skip_reason(NEW.id, NEW.step_namespace_id, NEW.step_id, NEW.note);
        END IF;
        RETURN NEW;
    END IF;

    IF NEW.status_id = OLD.status_id THEN
        RETURN NEW;
    END IF;

    IF OLD.status_id = 'planned' AND NEW.status_id = 'in_progress' THEN
        PERFORM public.require_executable_template(NEW.id, NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.parent_procedure_id IS NOT NULL);
        IF NEW.parent_procedure_id IS NOT NULL THEN
            PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
            IF NOT EXISTS (
                SELECT 1 FROM public.procedures parent
                WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id) AND parent.status_id = 'in_progress'
            ) THEN
                RAISE EXCEPTION 'procedure % starts while its parent is not in progress', NEW.id
                    USING ERRCODE = 'check_violation';
            END IF;
            PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id);
        END IF;
        RETURN NEW;
    END IF;

    IF NEW.status_id = 'skipped' THEN
        IF OLD.status_id <> 'planned' THEN
            RAISE EXCEPTION 'procedure % is %, and only a planned step can be skipped', NEW.id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        PERFORM public.require_no_open_children(NEW.namespace_id, NEW.id);
        PERFORM public.require_skip_reason(NEW.id, NEW.step_namespace_id, NEW.step_id, NEW.note);
        RETURN NEW;
    END IF;

    IF NEW.status_id = 'aborted' THEN
        PERFORM public.require_no_open_children(NEW.namespace_id, NEW.id);
        RETURN NEW;
    END IF;

    IF OLD.status_id = 'in_progress' AND NEW.status_id = 'completed' THEN
        PERFORM public.require_no_open_children(NEW.namespace_id, NEW.id);
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_slots slot
            WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
              AND slot.minimum_count::bigint > (
                  SELECT count(*) FROM public.procedure_assets binding
                  WHERE (binding.procedure_namespace_id, binding.procedure_id) = (NEW.namespace_id, NEW.id) AND (binding.slot_namespace_id, binding.slot_id) = (slot.namespace_id, slot.id)
              )
        ) THEN
            RAISE EXCEPTION 'procedure % completes with a slot below its minimum count', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_parameters parameter
            WHERE (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND parameter.required
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_parameter_values recorded
                  WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (NEW.namespace_id, NEW.id) AND (recorded.parameter_namespace_id, recorded.parameter_id) = (parameter.namespace_id, parameter.id)
              )
        ) THEN
            RAISE EXCEPTION 'procedure % completes without a required parameter value', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
              AND NOT step.optional
              AND NOT public.step_runs_closed(NEW.namespace_id, NEW.id, step.namespace_id, step.id)
        ) THEN
            RAISE EXCEPTION 'procedure % completes with a required step neither completed nor skipped', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_assets parent_binding
            WHERE (parent_binding.procedure_namespace_id, parent_binding.procedure_id) = (NEW.namespace_id, NEW.id)
              AND parent_binding.slot_role_id IN ('produced', 'consumed', 'intermediate')
              AND EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings fulfillment
                  WHERE (fulfillment.parent_template_namespace_id, fulfillment.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
                    AND (fulfillment.parent_slot_namespace_id, fulfillment.parent_slot_id) = (parent_binding.slot_namespace_id, parent_binding.slot_id)
                    AND fulfillment.child_role_id IN ('produced', 'consumed')
                    AND NOT EXISTS (
                        SELECT 1 FROM public.procedure_assets child_binding
                        JOIN public.procedures child ON (child.namespace_id, child.id) = (child_binding.procedure_namespace_id, child_binding.procedure_id)
                        WHERE (child_binding.parent_procedure_asset_namespace_id, child_binding.parent_procedure_asset_id) = (parent_binding.namespace_id, parent_binding.id)
                          AND (child_binding.slot_namespace_id, child_binding.slot_id) = (fulfillment.child_slot_namespace_id, fulfillment.child_slot_id)
                          AND (child.parent_procedure_namespace_id, child.parent_procedure_id) = (NEW.namespace_id, NEW.id)
                          AND (child.step_namespace_id, child.step_id) = (fulfillment.step_namespace_id, fulfillment.step_id)
                          AND child.status_id = 'completed'
                    )
              )
        ) THEN
            RAISE EXCEPTION 'procedure % completes with an unfulfilled asset binding', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN NEW;
    END IF;

    RAISE EXCEPTION 'procedure % cannot go from % to %', NEW.id, OLD.status_id, NEW.status_id
        USING ERRCODE = 'check_violation';
END;
$$;
ALTER FUNCTION guard_procedure() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure() FROM PUBLIC;
CREATE TRIGGER procedures_guard AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id, repeat_procedure_asset_namespace_id, repeat_procedure_asset_id, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note OR DELETE ON procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure();
CREATE TRIGGER procedures_performer BEFORE UPDATE OF performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, status_id ON procedures
    FOR EACH ROW WHEN (((NEW.performed_by_id, NEW.performed_by_installation_namespace_id, NEW.performed_by_installation_id)
            IS DISTINCT FROM (OLD.performed_by_id, OLD.performed_by_installation_namespace_id, OLD.performed_by_installation_id)
            AND (NEW.performed_by_id IS NOT NULL OR NEW.performed_by_installation_namespace_id IS NOT NULL OR NEW.performed_by_installation_id IS NOT NULL))
        OR (OLD.status_id IS DISTINCT FROM NEW.status_id AND NEW.status_id IN ('in_progress', 'completed')))
    EXECUTE FUNCTION require_caller_performer();

-- Writes a procedure's new status into its bindings and parameter values,
-- whose deferred foreign keys hold them equal to it at commit. The
-- `procedures_status_copy` triggers sort after `procedures_guard`, so a refused
-- status change is refused by the procedure's own guard first.
CREATE FUNCTION copy_procedure_status() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.procedure_assets SET status_id = NEW.status_id WHERE (procedure_namespace_id, procedure_id) = (NEW.namespace_id, NEW.id);
    UPDATE public.procedure_parameter_values SET status_id = NEW.status_id WHERE (procedure_namespace_id, procedure_id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
GRANT UPDATE (status_id) ON procedure_assets, procedure_parameter_values TO aps_writer;
ALTER FUNCTION copy_procedure_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_procedure_status() FROM PUBLIC;
CREATE TRIGGER procedures_status_copy AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_procedure_status();

-- Rejects, wherever both times are known, a procedure starting before its
-- parent started or ending after its parent ended, and a run starting before
-- a run of a predecessor step under the same parent ended. An aborted
-- predecessor run closes nothing and is ignored.
CREATE FUNCTION require_nested_times(checked_namespace_id UUID, checked_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    inner_id UUID;
    outer_id UUID;
BEGIN
    SELECT child.id, parent.id INTO inner_id, outer_id
    FROM public.procedures child
    JOIN public.procedures parent ON (parent.namespace_id, parent.id) = (child.parent_procedure_namespace_id, child.parent_procedure_id) AND (parent.organization_namespace_id, parent.organization_id) = (child.organization_namespace_id, child.organization_id)
    WHERE ((child.namespace_id, child.id) = (checked_namespace_id, checked_id) OR (parent.namespace_id, parent.id) = (checked_namespace_id, checked_id)) AND child.started_at < parent.started_at
    LIMIT 1;
    IF inner_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % starts before its parent % started', inner_id, outer_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT child.id, parent.id INTO inner_id, outer_id
    FROM public.procedures child
    JOIN public.procedures parent ON (parent.namespace_id, parent.id) = (child.parent_procedure_namespace_id, child.parent_procedure_id) AND (parent.organization_namespace_id, parent.organization_id) = (child.organization_namespace_id, child.organization_id)
    WHERE ((child.namespace_id, child.id) = (checked_namespace_id, checked_id) OR (parent.namespace_id, parent.id) = (checked_namespace_id, checked_id)) AND child.ended_at > parent.ended_at
    LIMIT 1;
    IF inner_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % ends after its parent % ended', inner_id, outer_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT successor.id, violation.id INTO inner_id, outer_id
    FROM public.procedures successor
    CROSS JOIN LATERAL (
        SELECT predecessor.id
        FROM public.procedures predecessor
        WHERE (predecessor.parent_procedure_namespace_id, predecessor.parent_procedure_id) = (successor.parent_procedure_namespace_id, successor.parent_procedure_id)
          AND (predecessor.organization_namespace_id, predecessor.organization_id) = (successor.organization_namespace_id, successor.organization_id)
          AND ((successor.namespace_id, successor.id) = (checked_namespace_id, checked_id)
            OR (predecessor.namespace_id, predecessor.id) = (checked_namespace_id, checked_id))
          AND predecessor.status_id <> 'aborted'
          AND successor.started_at < predecessor.ended_at
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_step_edges edge
              WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (successor.step_namespace_id, successor.step_id)
                AND (edge.parent_template_namespace_id, edge.parent_template_id) = (successor.parent_template_namespace_id, successor.parent_template_id)
                AND (edge.predecessor_step_namespace_id, edge.predecessor_step_id) = (predecessor.step_namespace_id, predecessor.step_id)
          )
        LIMIT 1
    ) violation
    LIMIT 1;
    IF inner_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % starts before its predecessor run % ended', inner_id, outer_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_nested_times(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_nested_times(UUID, UUID) FROM PUBLIC;

-- Checks the times of a procedure against its parent, its children and its
-- sibling runs at commit, after locking the parent that every sibling's and
-- child's check locks too.
CREATE FUNCTION check_procedure_times() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NEW.parent_procedure_id IS NOT NULL THEN
        PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    END IF;
    PERFORM public.require_nested_times(NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_procedure_times() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_procedure_times() FROM PUBLIC;
CREATE CONSTRAINT TRIGGER procedures_times AFTER INSERT OR UPDATE OF started_at, ended_at ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_times();

-- Rejects bindings on closed procedures, enforces `maximum_count`, and makes
-- a row filling a child slot its step binds inherit the parent's row of the
-- bound parent slot, the repeat binding itself for a repeated step's repeat
-- slot. A row other rows or runs inherit keeps its asset and stays. A run in
-- progress or completed that binds an asset keeps its history and is aborted
-- instead of deleted.
CREATE FUNCTION guard_procedure_asset() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    bound_parent_slot_namespace_id UUID;
    bound_parent_slot UUID;
    repeat_slot_namespace_id UUID;
    repeat_slot UUID;
    repeat_row_namespace_id UUID;
    repeat_row UUID;
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.procedure_namespace_id, OLD.procedure_id);
        IF EXISTS (SELECT 1 FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (OLD.procedure_namespace_id, OLD.procedure_id, OLD.organization_namespace_id, OLD.organization_id)) THEN
            IF OLD.status_id IN ('completed', 'aborted', 'skipped') THEN
                RAISE EXCEPTION 'procedure % is %, so its assets cannot change', OLD.procedure_id, OLD.status_id
                    USING ERRCODE = 'check_violation';
            END IF;
            IF EXISTS (SELECT 1 FROM public.procedures run WHERE (run.repeat_procedure_asset_namespace_id, run.repeat_procedure_asset_id, run.organization_namespace_id, run.organization_id) = (OLD.namespace_id, OLD.id, OLD.organization_namespace_id, OLD.organization_id)) THEN
                RAISE EXCEPTION 'binding % has runs of a repeated step', OLD.id USING ERRCODE = 'check_violation';
            END IF;
        ELSIF OLD.asset_id IS NOT NULL AND OLD.status_id IN ('in_progress', 'completed') THEN
            RAISE EXCEPTION 'procedure % is % and uses an asset, so it cannot be deleted', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN OLD;
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF TG_OP = 'UPDATE' THEN
        IF OLD.status_id IN ('completed', 'aborted', 'skipped') THEN
            RAISE EXCEPTION 'procedure % is %, so its assets cannot change', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.status_id IS DISTINCT FROM OLD.status_id THEN
            RETURN NEW;
        END IF;
        IF (NEW.asset_namespace_id, NEW.asset_id) IS DISTINCT FROM (OLD.asset_namespace_id, OLD.asset_id) AND (
            EXISTS (SELECT 1 FROM public.procedure_assets inheriting WHERE (inheriting.parent_procedure_asset_namespace_id, inheriting.parent_procedure_asset_id, inheriting.organization_namespace_id, inheriting.organization_id) = (OLD.namespace_id, OLD.id, OLD.organization_namespace_id, OLD.organization_id))
            OR EXISTS (SELECT 1 FROM public.procedures run WHERE (run.repeat_procedure_asset_namespace_id, run.repeat_procedure_asset_id, run.organization_namespace_id, run.organization_id) = (OLD.namespace_id, OLD.id, OLD.organization_namespace_id, OLD.organization_id))
        ) THEN
            RAISE EXCEPTION 'binding % is inherited by a step, so its asset cannot change', OLD.id
                USING ERRCODE = 'check_violation';
        END IF;
    ELSIF NEW.status_id IN ('completed', 'aborted', 'skipped') THEN
        RAISE EXCEPTION 'procedure % is %, so its assets cannot change', NEW.procedure_id, NEW.status_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slots slot
        WHERE (slot.namespace_id, slot.id) = (NEW.slot_namespace_id, NEW.slot_id)
          AND slot.maximum_count::bigint <= (
              SELECT count(*) FROM public.procedure_assets binding
              WHERE (binding.procedure_namespace_id, binding.procedure_id, binding.organization_namespace_id, binding.organization_id) = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.organization_namespace_id, NEW.organization_id) AND (binding.slot_namespace_id, binding.slot_id) = (NEW.slot_namespace_id, NEW.slot_id) AND (binding.namespace_id, binding.id) <> (NEW.namespace_id, NEW.id)
          )
    ) THEN
        RAISE EXCEPTION 'procedure % binds more assets than slot % admits', NEW.procedure_id, NEW.slot_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.parent_template_id IS NOT NULL THEN
        SELECT binding.parent_slot_namespace_id, binding.parent_slot_id, step.repeat_slot_namespace_id, step.repeat_slot_id, child.repeat_procedure_asset_namespace_id, child.repeat_procedure_asset_id
            INTO bound_parent_slot_namespace_id, bound_parent_slot, repeat_slot_namespace_id, repeat_slot, repeat_row_namespace_id, repeat_row
            FROM public.procedures child
            JOIN public.procedure_template_slot_bindings binding
                ON (binding.step_namespace_id, binding.step_id) = (child.step_namespace_id, child.step_id) AND (binding.child_slot_namespace_id, binding.child_slot_id) = (NEW.slot_namespace_id, NEW.slot_id)
                    AND (binding.parent_template_namespace_id, binding.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
            JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
                AND (step.parent_template_namespace_id, step.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
            WHERE (child.namespace_id, child.id, child.organization_namespace_id, child.organization_id) = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.organization_namespace_id, NEW.organization_id) AND child.step_id IS NOT NULL;
    END IF;
    -- The run's key holds a named parent equal to the run's own parent, and the
    -- write policies check the writer's access to it.
    IF bound_parent_slot IS NOT NULL AND NEW.parent_procedure_id IS NOT NULL THEN
        PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    END IF;
    IF bound_parent_slot IS NULL THEN
        IF NEW.parent_procedure_asset_id IS NOT NULL THEN
            RAISE EXCEPTION 'procedure % inherits a binding for slot %, which its step does not bind', NEW.procedure_id, NEW.slot_id
                USING ERRCODE = 'check_violation';
        END IF;
    ELSIF NOT EXISTS (
        SELECT 1 FROM public.procedure_assets parent_asset
        WHERE (parent_asset.namespace_id, parent_asset.id) = (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id)
          AND (parent_asset.procedure_namespace_id, parent_asset.procedure_id, parent_asset.organization_namespace_id, parent_asset.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
          AND (parent_asset.slot_namespace_id, parent_asset.slot_id) = (bound_parent_slot_namespace_id, bound_parent_slot)
          AND (parent_asset.asset_namespace_id, parent_asset.asset_id) IS NOT DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)
    ) OR ((bound_parent_slot_namespace_id, bound_parent_slot) = (repeat_slot_namespace_id, repeat_slot) AND (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id) IS DISTINCT FROM (repeat_row_namespace_id, repeat_row)) THEN
        RAISE EXCEPTION 'procedure % must bind the asset its parent binds to slot %', NEW.procedure_id, NEW.slot_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_asset() FROM PUBLIC;
CREATE TRIGGER procedure_assets_guard AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_asset();
CREATE TRIGGER procedure_assets_guard_update AFTER UPDATE OF namespace_id, id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, status_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id, asset_model_id, asset_namespace_id, asset_id, parent_procedure_asset_namespace_id, parent_procedure_asset_id, parent_procedure_namespace_id, parent_procedure_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.procedure_namespace_id, OLD.procedure_id) IS DISTINCT FROM (NEW.procedure_namespace_id, NEW.procedure_id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR (OLD.slot_namespace_id, OLD.slot_id) IS DISTINCT FROM (NEW.slot_namespace_id, NEW.slot_id)
        OR (OLD.slot_asset_model_namespace_id, OLD.slot_asset_model_id) IS DISTINCT FROM (NEW.slot_asset_model_namespace_id, NEW.slot_asset_model_id)
        OR OLD.slot_role_id IS DISTINCT FROM NEW.slot_role_id
        OR (OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)
        OR (OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)
        OR (OLD.parent_procedure_asset_namespace_id, OLD.parent_procedure_asset_id) IS DISTINCT FROM (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id)
        OR (OLD.parent_procedure_namespace_id, OLD.parent_procedure_id) IS DISTINCT FROM (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id)) EXECUTE FUNCTION guard_procedure_asset();

CREATE TABLE asset_uses (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    lineage TEXT NOT NULL CHECK (lineage <> '' AND length(lineage) <= 4096),
    produces BOOLEAN NOT NULL,
    consumes BOOLEAN NOT NULL,
    status_id TEXT NOT NULL,
    started_at TIMESTAMPTZ CHECK (started_at <= now() + interval '5 minutes'),
    ended_at TIMESTAMPTZ CHECK (ended_at <= now() + interval '5 minutes'),
    FOREIGN KEY (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, status_id)
        REFERENCES procedure_assets (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, status_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)
);
COMMENT ON TABLE asset_uses IS 'One row per binding naming an asset, kept equal to the binding and its procedure by trusted triggers, so an asset''s readers check its lifetime without reading the procedures that used it.';
COMMENT ON COLUMN asset_uses.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN asset_uses.id IS 'Binding naming the asset.';
COMMENT ON COLUMN asset_uses.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_uses.organization_id IS 'connetto organization owning the procedure.';
COMMENT ON COLUMN asset_uses.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN asset_uses.asset_id IS 'Asset the binding names.';
COMMENT ON COLUMN asset_uses.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN asset_uses.procedure_id IS 'Procedure binding the asset.';
COMMENT ON COLUMN asset_uses.lineage IS 'Namespace and identifier pairs from the root down, each followed by `/`.';
COMMENT ON COLUMN asset_uses.produces IS 'Whether the binding produces the asset.';
COMMENT ON COLUMN asset_uses.consumes IS 'Whether the binding consumes the asset.';
COMMENT ON COLUMN asset_uses.status_id IS 'Status of the procedure.';
COMMENT ON COLUMN asset_uses.started_at IS 'When the procedure started.';
COMMENT ON COLUMN asset_uses.ended_at IS 'When the procedure ended.';
CREATE INDEX ON asset_uses (asset_namespace_id, asset_id);
CREATE INDEX ON asset_uses (procedure_namespace_id, procedure_id);
CREATE INDEX ON asset_uses (status_id);
INSERT INTO table_names (id) VALUES ('asset_uses');
REVOKE ALL ON asset_uses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT, INSERT, UPDATE, DELETE ON asset_uses TO aps_writer;

-- Lists the assets whose ledgers the caller reads, which are the assets the
-- caller reads and those bound by procedures the caller reads, through
-- bindings outside the organizations blocking the caller and within the
-- caller's read scope.
CREATE FUNCTION ledger_assets() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    SELECT asset.namespace_id, asset.id FROM public.assets asset
    WHERE ((asset.organization_namespace_id, asset.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
          OR (asset.namespace_id, asset.id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
      AND NOT ((asset.organization_namespace_id, asset.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    UNION
    SELECT binding.asset_namespace_id, binding.asset_id FROM public.procedure_assets binding
    WHERE binding.asset_id IS NOT NULL
      AND ((binding.organization_namespace_id, binding.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
      AND NOT ((binding.organization_namespace_id, binding.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb))
$$;
ALTER FUNCTION ledger_assets() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION ledger_assets() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION ledger_assets() TO authenticated, bot_installation, delegated;

-- Serialises the checks of one asset's ledger without reading its row.
CREATE FUNCTION lock_ledger_asset(locked_asset_namespace_id UUID, locked_asset_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM pg_advisory_xact_lock(hashtextextended(locked_asset_namespace_id::text || '/' || locked_asset_id::text, 0));
END;
$$;
ALTER FUNCTION lock_ledger_asset(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_ledger_asset(UUID, UUID) FROM PUBLIC;

CREATE TABLE asset_lifecycle_facts (
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    asset_organization_namespace_id UUID NOT NULL,
    asset_organization_id UUID NOT NULL,
    produces BOOLEAN NOT NULL,
    PRIMARY KEY (asset_namespace_id, asset_id, produces),
    FOREIGN KEY (asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id) REFERENCES assets (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE
);
COMMENT ON TABLE asset_lifecycle_facts IS 'Production and consumption facts visible to the asset''s readers.';
COMMENT ON COLUMN asset_lifecycle_facts.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN asset_lifecycle_facts.asset_id IS 'Asset produced or consumed.';
COMMENT ON COLUMN asset_lifecycle_facts.asset_organization_namespace_id IS 'Namespace of `asset_organization_id`.';
COMMENT ON COLUMN asset_lifecycle_facts.asset_organization_id IS 'connetto organization owning the row named by `asset_id`.';
COMMENT ON COLUMN asset_lifecycle_facts.produces IS '`true` for production, `false` for consumption.';
INSERT INTO table_names (id) VALUES ('asset_lifecycle_facts');
REVOKE ALL ON asset_lifecycle_facts FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT, INSERT, DELETE ON asset_lifecycle_facts TO aps_writer;
GRANT SELECT ON asset_lifecycle_facts TO authenticated, bot_installation, delegated;
ALTER TABLE asset_lifecycle_facts ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_lifecycle_facts FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_lifecycle_facts_select ON asset_lifecycle_facts FOR SELECT TO authenticated, bot_installation, delegated
    USING (((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));

CREATE FUNCTION record_asset_lifecycle_facts() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    locked_namespace_id UUID;
    locked_id UUID;
BEGIN
    FOR locked_namespace_id, locked_id IN
        SELECT DISTINCT changed.namespace_id, changed.id
        FROM (VALUES
            (CASE WHEN TG_OP <> 'INSERT' THEN OLD.asset_namespace_id END, CASE WHEN TG_OP <> 'INSERT' THEN OLD.asset_id END),
            (CASE WHEN TG_OP <> 'DELETE' THEN NEW.asset_namespace_id END, CASE WHEN TG_OP <> 'DELETE' THEN NEW.asset_id END)
        ) changed(namespace_id, id)
        WHERE changed.id IS NOT NULL
        ORDER BY changed.namespace_id, changed.id
    LOOP
        PERFORM public.lock_ledger_asset(locked_namespace_id, locked_id);
    END LOOP;
    IF TG_OP <> 'INSERT' AND OLD.asset_id IS NOT NULL AND OLD.parent_procedure_asset_id IS NULL
        AND OLD.status_id NOT IN ('aborted', 'skipped') THEN
        DELETE FROM public.asset_lifecycle_facts fact
        WHERE (fact.asset_namespace_id, fact.asset_id) = (OLD.asset_namespace_id, OLD.asset_id)
          AND ((fact.produces AND OLD.slot_role_id IN ('produced', 'intermediate'))
            OR (NOT fact.produces AND OLD.slot_role_id IN ('consumed', 'intermediate')));
    END IF;
    IF TG_OP <> 'DELETE' AND NEW.asset_id IS NOT NULL AND NEW.parent_procedure_asset_id IS NULL
        AND NEW.status_id NOT IN ('aborted', 'skipped') THEN
        INSERT INTO public.asset_lifecycle_facts (asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id, produces)
        SELECT NEW.asset_namespace_id, NEW.asset_id, NEW.asset_organization_namespace_id, NEW.asset_organization_id, fact.produces
        FROM (VALUES (true), (false)) fact(produces)
        WHERE (fact.produces AND NEW.slot_role_id IN ('produced', 'intermediate'))
           OR (NOT fact.produces AND NEW.slot_role_id IN ('consumed', 'intermediate'));
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION record_asset_lifecycle_facts() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION record_asset_lifecycle_facts() FROM PUBLIC;
CREATE TRIGGER procedure_assets_lifecycle AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION record_asset_lifecycle_facts();
CREATE TRIGGER procedure_assets_lifecycle_update
    AFTER UPDATE OF slot_role_id, status_id, asset_namespace_id, asset_id, parent_procedure_asset_namespace_id, parent_procedure_asset_id ON procedure_assets
    FOR EACH ROW WHEN (OLD.slot_role_id IS DISTINCT FROM NEW.slot_role_id OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR (OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)
        OR (OLD.parent_procedure_asset_namespace_id, OLD.parent_procedure_asset_id) IS DISTINCT FROM (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id))
    EXECUTE FUNCTION record_asset_lifecycle_facts();

-- The lineage of a procedure, as `asset_uses.lineage` holds it. The walk
-- stops after 56 procedures, whose 74-character segments already exceed the
-- 4096 characters `asset_uses.lineage` admits.
CREATE FUNCTION procedure_lineage(lineage_procedure_namespace_id UUID, lineage_procedure_id UUID) RETURNS TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE line (namespace_id, id, parent_namespace_id, parent_id, depth) AS (
        SELECT run.namespace_id, run.id, run.parent_procedure_namespace_id, run.parent_procedure_id, 0 FROM public.procedures run WHERE (run.namespace_id, run.id) = (lineage_procedure_namespace_id, lineage_procedure_id)
        UNION ALL
        SELECT run.namespace_id, run.id, run.parent_procedure_namespace_id, run.parent_procedure_id, line.depth + 1
        FROM public.procedures run JOIN line ON (run.namespace_id, run.id) = (line.parent_namespace_id, line.parent_id)
        WHERE line.depth < 55
    )
    SELECT string_agg(line.namespace_id::text || '/' || line.id::text || '/', '' ORDER BY line.depth DESC) FROM line
$$;
ALTER FUNCTION procedure_lineage(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_lineage(UUID, UUID) FROM PUBLIC;

-- Rewrites the use of a written binding.
CREATE FUNCTION record_asset_use() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'UPDATE' THEN
        DELETE FROM public.asset_uses used WHERE (used.namespace_id, used.id) = (OLD.namespace_id, OLD.id);
    END IF;
    IF NEW.asset_id IS NOT NULL THEN
        INSERT INTO public.asset_uses
            (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, lineage, produces, consumes, status_id, started_at, ended_at)
        SELECT NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id, NEW.asset_namespace_id, NEW.asset_id, NEW.procedure_namespace_id, NEW.procedure_id, public.procedure_lineage(run.namespace_id, run.id),
            NEW.slot_role_id IN ('produced', 'intermediate'), NEW.slot_role_id IN ('consumed', 'intermediate'),
            run.status_id, run.started_at, run.ended_at
        FROM public.procedures run WHERE (run.namespace_id, run.id) = (NEW.procedure_namespace_id, NEW.procedure_id);
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION record_asset_use() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION record_asset_use() FROM PUBLIC;
CREATE TRIGGER procedure_assets_use AFTER INSERT ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION record_asset_use();
CREATE TRIGGER procedure_assets_use_update AFTER UPDATE OF asset_namespace_id, asset_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)) EXECUTE FUNCTION record_asset_use();

-- Copies a procedure's status and times into the uses of its bindings.
CREATE FUNCTION copy_procedure_use_times() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.asset_uses SET status_id = NEW.status_id, started_at = NEW.started_at, ended_at = NEW.ended_at
    WHERE (procedure_namespace_id, procedure_id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION copy_procedure_use_times() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_procedure_use_times() FROM PUBLIC;
CREATE TRIGGER procedures_use_times AFTER UPDATE OF status_id, started_at, ended_at ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.started_at IS DISTINCT FROM NEW.started_at
        OR OLD.ended_at IS DISTINCT FROM NEW.ended_at)
    EXECUTE FUNCTION copy_procedure_use_times();

-- Rejects uses of an asset outside its life. Among uses whose procedures are
-- neither aborted nor skipped and not nested in one another, a use starts no
-- earlier than the producing one ended and ends no later than the consuming
-- one started. An unknown time counts against the started procedure.
CREATE FUNCTION require_asset_lifetime(checked_asset_namespace_id UUID, checked_asset_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_uses edge
        WHERE (edge.asset_namespace_id, edge.asset_id) = (checked_asset_namespace_id, checked_asset_id)
          AND edge.status_id NOT IN ('aborted', 'skipped')
          AND EXISTS (
              SELECT 1 FROM public.asset_uses other
              WHERE (other.asset_namespace_id, other.asset_id) = (edge.asset_namespace_id, edge.asset_id)
                AND (other.procedure_namespace_id, other.procedure_id) <> (edge.procedure_namespace_id, edge.procedure_id)
                AND other.status_id NOT IN ('aborted', 'skipped')
                AND ((edge.produces AND other.started_at IS NOT NULL
                          AND (edge.ended_at IS NULL OR other.started_at < edge.ended_at))
                  OR (edge.consumes AND edge.started_at IS NOT NULL AND other.started_at IS NOT NULL
                          AND (other.ended_at IS NULL OR other.ended_at > edge.started_at)))
                AND other.lineage NOT LIKE (edge.lineage || '%')
                AND edge.lineage NOT LIKE (other.lineage || '%')
          )
    ) THEN
        RAISE EXCEPTION 'asset % is used outside the time between its production and its consumption', checked_asset_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_asset_lifetime(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_asset_lifetime(UUID, UUID) FROM PUBLIC;

CREATE FUNCTION check_asset_use_lifetime() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_ledger_asset(NEW.asset_namespace_id, NEW.asset_id);
    PERFORM public.require_asset_lifetime(NEW.asset_namespace_id, NEW.asset_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_asset_use_lifetime() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_asset_use_lifetime() FROM PUBLIC;
CREATE CONSTRAINT TRIGGER asset_uses_lifetime AFTER INSERT OR UPDATE ON asset_uses
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_asset_use_lifetime();

-- Guards a typed procedure subtype, which carries a copy of `status_id` held
-- equal to its procedure by a deferred `FOREIGN KEY (namespace_id, id, ..., status_id)
-- REFERENCES procedures (...)`, and keeps its table on the path of the
-- procedure's `table_name_id`.
CREATE FUNCTION guard_procedure_subtype() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.status_id IN ('completed', 'aborted', 'skipped')
            AND EXISTS (SELECT 1 FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id) = (OLD.namespace_id, OLD.id)) THEN
            RAISE EXCEPTION 'procedure % is %, so it cannot change', OLD.id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN OLD;
    END IF;
    IF TG_OP = 'INSERT' THEN
        PERFORM public.require_table_path(
            (SELECT procedure.table_name_id FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)), NEW.id, TG_TABLE_NAME::public.table_kind);
    END IF;
    IF (TG_OP = 'INSERT' AND NEW.status_id IN ('completed', 'aborted', 'skipped'))
        OR (TG_OP = 'UPDATE' AND OLD.status_id IN ('completed', 'aborted', 'skipped')) THEN
        RAISE EXCEPTION 'procedure % is %, so it cannot change', NEW.id, NEW.status_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_subtype() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_subtype() FROM PUBLIC;


-- Rejects recording a parameter value on a closed procedure.
CREATE FUNCTION guard_procedure_parameter_value() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.procedure_namespace_id, OLD.procedure_id);
        IF OLD.status_id IN ('completed', 'aborted', 'skipped')
            AND EXISTS (SELECT 1 FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (OLD.procedure_namespace_id, OLD.procedure_id, OLD.organization_namespace_id, OLD.organization_id)) THEN
            RAISE EXCEPTION 'procedure % is %, so its parameter values cannot change', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN OLD;
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF (TG_OP = 'INSERT' AND NEW.status_id IN ('completed', 'aborted', 'skipped'))
        OR (TG_OP = 'UPDATE' AND OLD.status_id IN ('completed', 'aborted', 'skipped')) THEN
        RAISE EXCEPTION 'procedure % is %, so its parameter values cannot change', NEW.procedure_id, NEW.status_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_parameter_value() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_parameter_value() FROM PUBLIC;
CREATE TRIGGER procedure_parameter_values_guard AFTER INSERT OR DELETE ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_parameter_value();
CREATE TRIGGER procedure_parameter_values_guard_update AFTER UPDATE OF procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, status_id, value_kind_id, number_value, text_value, boolean_value ON procedure_parameter_values
    FOR EACH ROW WHEN ((OLD.procedure_namespace_id, OLD.procedure_id) IS DISTINCT FROM (NEW.procedure_namespace_id, NEW.procedure_id)
        OR (OLD.parameter_namespace_id, OLD.parameter_id) IS DISTINCT FROM (NEW.parameter_namespace_id, NEW.parameter_id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.number_value IS DISTINCT FROM NEW.number_value
        OR OLD.text_value IS DISTINCT FROM NEW.text_value
        OR OLD.boolean_value IS DISTINCT FROM NEW.boolean_value) EXECUTE FUNCTION guard_procedure_parameter_value();

-- Lists number parameters recorded outside their admissible range.
CREATE FUNCTION procedure_parameter_deviations(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS SETOF TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT parameter.name
    FROM public.procedure_parameter_values recorded
    JOIN public.procedure_template_parameters parameter ON (parameter.namespace_id, parameter.id) = (recorded.parameter_namespace_id, recorded.parameter_id)
    WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (checked_procedure_namespace_id, checked_procedure_id)
      AND (recorded.number_value < parameter.minimum_number OR recorded.number_value > parameter.maximum_number)
$$;
ALTER FUNCTION procedure_parameter_deviations(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_parameter_deviations(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION procedure_parameter_deviations(UUID, UUID) TO authenticated, bot_installation, delegated;

CREATE FUNCTION check_procedure_parameter_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures run WHERE (run.namespace_id, run.id) = (NEW.namespace_id, NEW.id) AND run.status_id = 'completed'
          AND (run.note IS NULL OR btrim(run.note) = '')
          AND EXISTS (SELECT 1 FROM public.procedure_parameter_deviations(run.namespace_id, run.id))
    ) THEN
        RAISE EXCEPTION 'procedure % requires a note for its deviations', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_procedure_parameter_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_procedure_parameter_deviations() FROM PUBLIC;
CREATE CONSTRAINT TRIGGER procedures_parameter_deviations AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id, repeat_procedure_asset_namespace_id, repeat_procedure_asset_id, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_parameter_deviations();

GRANT SELECT, INSERT, UPDATE (status_id, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note)
    ON procedures TO authenticated, bot_installation, delegated;
ALTER TABLE procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY procedures_select ON procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedures_insert ON procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (parent_procedure_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
        AND (parent_template_id IS NULL OR ((parent_template_namespace_id, parent_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
            AND (step_namespace_id, step_id) IN (SELECT step.namespace_id, step.id FROM public.procedure_template_steps step))));
CREATE POLICY procedures_update ON procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedures_user_performer_insert ON procedures AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK ((performed_by_id IS NULL OR (performed_by_id = (SELECT authz.user_id())
            AND performed_by_id IN (SELECT performer.id FROM public.users performer)))
        AND performed_by_installation_namespace_id IS NULL);
CREATE POLICY procedures_installation_performer_insert ON procedures AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (performed_by_id IS NULL
        AND (performed_by_installation_namespace_id IS NULL
            OR (performed_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
                AND performed_by_installation_id = (SELECT authz.acting_installation_id())
                AND (organization_namespace_id, organization_id, performed_by_installation_namespace_id, performed_by_installation_id)
                    IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation))));
CREATE POLICY procedures_archived_insert ON procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT procedure_template_archived
        AND NOT parent_procedure_archived);
CREATE POLICY procedures_archived_update ON procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedures_blocked_select ON procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedures_blocked_insert ON procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedures_blocked_update ON procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE FUNCTION initialize_procedure_asset() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    run_status TEXT;
    run_parent_template_namespace_id UUID;
    run_parent_template_id UUID;
BEGIN
    SELECT procedure.status_id, procedure.parent_template_namespace_id, procedure.parent_template_id
    INTO run_status, run_parent_template_namespace_id, run_parent_template_id
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.procedure_namespace_id, NEW.procedure_id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := run_status;
        NEW.parent_template_namespace_id := run_parent_template_namespace_id;
        NEW.parent_template_id := run_parent_template_id;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_procedure_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_procedure_asset() FROM PUBLIC;
CREATE TRIGGER procedure_assets_initialize BEFORE INSERT ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION initialize_procedure_asset();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id, slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id, parent_procedure_asset_namespace_id, parent_procedure_asset_id, parent_procedure_namespace_id, parent_procedure_id, archived, asset_archived, asset_model_archived), UPDATE (asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id), DELETE ON procedure_assets TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_assets FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_assets_select ON procedure_assets FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_assets_insert ON procedure_assets FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (asset_id IS NULL OR ((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (slot_namespace_id, slot_id) IN (SELECT slot.namespace_id, slot.id FROM public.procedure_template_slots slot)
        AND (parent_template_id IS NULL OR ((parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates())
            AND (parent_template_namespace_id, parent_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)))
        AND (parent_procedure_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))));
CREATE POLICY procedure_assets_update ON procedure_assets FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (slot_namespace_id, slot_id) IN (SELECT slot.namespace_id, slot.id FROM public.procedure_template_slots slot)
        AND (parent_template_id IS NULL OR ((parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates())
            AND (parent_template_namespace_id, parent_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)))
        AND (asset_id IS NULL OR ((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (asset_id IS NULL OR ((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
        AND (parent_procedure_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))));
CREATE POLICY procedure_assets_delete ON procedure_assets FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (asset_id IS NULL OR ((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))));
CREATE POLICY procedure_assets_archived_insert ON procedure_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT asset_model_archived AND NOT asset_archived);
CREATE POLICY procedure_assets_archived_update ON procedure_assets AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived)
    WITH CHECK (NOT archived AND NOT asset_model_archived AND NOT asset_archived);
CREATE POLICY procedure_assets_archived_delete ON procedure_assets AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_assets_blocked ON procedure_assets AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE FUNCTION initialize_procedure_parameter_values_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.procedure_namespace_id, NEW.procedure_id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_procedure_parameter_values_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_procedure_parameter_values_status() FROM PUBLIC;
CREATE TRIGGER procedure_parameter_values_status_initialize BEFORE INSERT ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION initialize_procedure_parameter_values_status();

GRANT SELECT, INSERT (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value, text_value, boolean_value, archived), UPDATE (number_value, text_value, boolean_value), DELETE ON procedure_parameter_values TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_parameter_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_parameter_values FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_parameter_values_select ON procedure_parameter_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_parameter_values_insert ON procedure_parameter_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (parameter_namespace_id, parameter_id) IN (SELECT parameter.namespace_id, parameter.id FROM public.procedure_template_parameters parameter));
CREATE POLICY procedure_parameter_values_update ON procedure_parameter_values FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (parameter_namespace_id, parameter_id) IN (SELECT parameter.namespace_id, parameter.id FROM public.procedure_template_parameters parameter))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_parameter_values_delete ON procedure_parameter_values FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_parameter_values_archived_insert ON procedure_parameter_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_parameter_values_archived_update ON procedure_parameter_values AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_parameter_values_archived_delete ON procedure_parameter_values AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_parameter_values_blocked ON procedure_parameter_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT ON asset_uses TO authenticated, bot_installation, delegated;
ALTER TABLE asset_uses ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_uses FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_uses_select ON asset_uses FOR SELECT TO authenticated, bot_installation, delegated
    USING ((asset_namespace_id, asset_id) IN (SELECT * FROM public.ledger_assets()));
CREATE POLICY asset_uses_blocked_select ON asset_uses AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Lists the models the caller reads through connetto grants, procedures the
-- caller reads that bind them, and slots of templates the caller reads,
-- through bindings and slots outside the organizations blocking the caller
-- and within the caller's read scope.
CREATE FUNCTION named_models() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    SELECT model.namespace_id, model.id FROM public.asset_models model
    WHERE ((model.organization_namespace_id, model.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
          OR (model.namespace_id, model.id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
      AND NOT ((model.organization_namespace_id, model.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    UNION
    SELECT binding.asset_model_namespace_id, binding.asset_model_id FROM public.procedure_assets binding
    WHERE ((binding.organization_namespace_id, binding.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
      AND NOT ((binding.organization_namespace_id, binding.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb))
    UNION
    SELECT slot.asset_model_namespace_id, slot.asset_model_id FROM public.procedure_template_slots slot
    WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) IN (SELECT * FROM public.readable_templates())
      AND NOT ((slot.organization_namespace_id, slot.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
$$;
ALTER FUNCTION named_models() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION named_models() FROM PUBLIC;

-- Lists the models the caller reads, which are the named models with all
-- their ancestors, through ancestry outside the organizations blocking the
-- caller and within the caller's read scope.
CREATE FUNCTION readable_models() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    SELECT named.namespace_id, named.id FROM public.named_models() named
    UNION
    SELECT ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id FROM public.asset_model_ancestors ancestry
    WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) IN (SELECT * FROM public.named_models())
      AND NOT ((ancestry.organization_namespace_id, ancestry.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
$$;
ALTER FUNCTION readable_models() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION readable_models() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION readable_models() TO authenticated, bot_installation, delegated;

CREATE POLICY asset_models_select ON asset_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (namespace_id, id) IN (SELECT * FROM public.readable_models())
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY asset_model_ancestors_select ON asset_model_ancestors FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (descendant_model_namespace_id, descendant_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (descendant_model_namespace_id, descendant_model_id) IN (SELECT * FROM public.readable_models()));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER procedures_audit AFTER INSERT OR DELETE ON procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedures_update_audit AFTER UPDATE ON procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_assets_audit AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_assets_update_audit AFTER UPDATE ON procedure_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_parameter_values_audit AFTER INSERT OR DELETE ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_parameter_values_update_audit AFTER UPDATE ON procedure_parameter_values
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

CREATE FUNCTION reset_asset_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.asset_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_asset_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_asset_archived() FROM PUBLIC;
CREATE TRIGGER procedure_assets_asset_archive_reset BEFORE UPDATE OF asset_namespace_id, asset_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)) EXECUTE FUNCTION reset_asset_archived();
CREATE TRIGGER procedure_assets_asset_model_archive_reset BEFORE UPDATE OF asset_model_namespace_id, asset_model_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)) EXECUTE FUNCTION reset_asset_model_archived();
