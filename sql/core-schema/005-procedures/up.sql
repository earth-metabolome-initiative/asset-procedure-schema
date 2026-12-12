-- A procedure is one execution of a published template. A composite template
-- runs as a parent procedure whose children each execute one alternative of
-- one of its steps, once, or over a share of the assets flowing through the
-- step, at one iteration of a repeated step.
CREATE TABLE procedures (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the connetto `resource` of kind `'ownable'` this procedure extends.
    id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row.
    organization_id UUID NOT NULL,
    -- Namespace of `project_id`.
    project_namespace_id UUID NOT NULL,
    -- connetto project holding the procedure.
    project_id UUID NOT NULL,
    -- Most concrete APS table holding this procedure.
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    -- Namespace of `procedure_template_id`.
    procedure_template_namespace_id UUID NOT NULL,
    -- Template the procedure executes.
    procedure_template_id UUID NOT NULL,
    -- Lifecycle status, `planned`, `in_progress`, `completed`, `failed`,
    -- `aborted` or `skipped`. Only a step is skipped, and skipping a
    -- non-optional step records a deviation whose reason is in `note`. A
    -- failed run reached its end without its goal, with the reason in `note`.
    status_id TEXT NOT NULL DEFAULT 'planned' REFERENCES procedure_statuses (id),
    -- Namespace of `parent_procedure_id`.
    parent_procedure_namespace_id UUID,
    -- Procedure whose step this procedure executes.
    parent_procedure_id UUID,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID,
    -- Template of the parent procedure.
    parent_template_id UUID,
    -- Namespace of `step_id`.
    step_namespace_id UUID,
    -- The step of the parent template this procedure executes.
    step_id UUID,
    -- Namespace of `root_procedure_id`.
    root_procedure_namespace_id UUID NOT NULL,
    -- Top-level procedure of the run this procedure belongs to, itself for a
    -- procedure without a parent.
    root_procedure_id UUID NOT NULL,
    -- Iteration of a repeated step this run performs, 1 for every other run.
    iteration BIGINT NOT NULL DEFAULT 1 CHECK (iteration >= 1),
    -- When the procedure is planned to happen.
    planned_for TIMESTAMPTZ,
    -- When the procedure started, by the clock of the device that recorded
    -- it, which uploads the change later when offline. A time entered by
    -- hand may lie earlier, and none lies beyond the clock tolerance ahead.
    started_at TIMESTAMPTZ CHECK (started_at <= now() + interval '5 minutes'),
    -- When the procedure completed, was aborted or was skipped, by the same
    -- device clock and under the same bound as `started_at`.
    ended_at TIMESTAMPTZ CHECK (ended_at <= now() + interval '5 minutes'),
    -- connetto user who performed the procedure.
    performed_by_id UUID REFERENCES users (id),
    -- Namespace of `performed_by_installation_id`.
    performed_by_installation_namespace_id UUID,
    -- connetto app installation that performed the procedure.
    performed_by_installation_id UUID,
    FOREIGN KEY (organization_namespace_id, organization_id, performed_by_installation_namespace_id, performed_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    CONSTRAINT procedures_installation_performer_pair CHECK ((performed_by_installation_namespace_id IS NULL) = (performed_by_installation_id IS NULL)),
    CONSTRAINT procedures_single_performer CHECK (performed_by_id IS NULL OR performed_by_installation_id IS NULL),
    -- Free-text note, editable in every status.
    note TEXT CHECK (note <> '' AND length(note) <= 65536),
    CHECK ((parent_procedure_namespace_id, parent_procedure_id) <> (namespace_id, id)),
    CHECK ((parent_procedure_id IS NULL) = (step_id IS NULL)),
    CHECK ((parent_procedure_id IS NULL) = (parent_template_id IS NULL)),
    CHECK (iteration = 1 OR step_id IS NOT NULL),
    CHECK (status_id <> 'planned' OR (started_at IS NULL AND ended_at IS NULL)),
    CHECK (status_id <> 'in_progress' OR (started_at IS NOT NULL AND ended_at IS NULL)),
    CHECK (status_id <> 'completed' OR (started_at IS NOT NULL AND ended_at IS NOT NULL)),
    CONSTRAINT procedures_failed_times_and_note CHECK (status_id <> 'failed' OR (started_at IS NOT NULL AND ended_at IS NOT NULL AND note IS NOT NULL AND (note ~ '[^[:space:]]'))),
    CHECK (status_id <> 'aborted' OR ended_at IS NOT NULL),
    CHECK (status_id <> 'skipped' OR (step_id IS NOT NULL AND started_at IS NULL AND ended_at IS NOT NULL)),
    CHECK ((parent_procedure_id IS NULL) = ((root_procedure_namespace_id, root_procedure_id) = (namespace_id, id))),
    CHECK (ended_at >= started_at),
    CHECK (status_id NOT IN ('in_progress', 'completed', 'failed')
        OR ((performed_by_id IS NOT NULL) <> (performed_by_installation_id IS NOT NULL))),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, root_procedure_namespace_id, root_procedure_id, organization_namespace_id, organization_id),
    -- A child runs in its parent's project. Moving a run moves its whole tree in one transaction.
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Resource kind fixed to `'ownable'`.
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    -- Archive state of the row named by `procedure_template_id`.
    procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Archive state of the row named by `parent_procedure_id`.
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
    CHECK ((step_namespace_id IS NULL) = (step_id IS NULL))
);
-- Supports lookups by `procedure_template_id` and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedures (procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `parent_procedure_id` and `project_id`, and the foreign key check from `procedures`.
CREATE INDEX ON procedures (parent_procedure_namespace_id, parent_procedure_id, project_namespace_id, project_id);
-- Supports lookups by `root_procedure_id`.
CREATE INDEX ON procedures (root_procedure_namespace_id, root_procedure_id);
-- Supports lookups by `performed_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedures (performed_by_id);
-- Supports lookups by `performed_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedures (performed_by_installation_namespace_id, performed_by_installation_id);
-- Supports lookups by `status_id` and the foreign key check from `procedure_statuses`.
CREATE INDEX ON procedures (status_id);
-- Supports lookups by `step_id`, `parent_template_id` and `procedure_template_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedures (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON procedures (table_name_id);
INSERT INTO table_names (id) VALUES ('procedures');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedures', 'procedures');
UPDATE table_names SET instance_table_name_id = 'procedures' WHERE id = 'procedure_templates';

-- The only place a procedure names an asset. `asset_id` stays NULL when the
-- asset's model is known but its identity is not tracked. The status is a
-- copy of the procedure's, kept by the cascade, so closed procedures can be
-- guarded and aborted or skipped ones excluded from the uniqueness of production and
-- consumption. A row filling a child slot its step binds names the parent's
-- row, and only rows without one count towards that uniqueness.
CREATE TABLE procedure_assets (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the binding.
    id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the procedure.
    organization_id UUID NOT NULL,
    -- Namespace of `procedure_id`.
    procedure_namespace_id UUID NOT NULL,
    -- Procedure binding the asset.
    procedure_id UUID NOT NULL,
    -- Namespace of `procedure_template_id`.
    procedure_template_namespace_id UUID NOT NULL,
    -- Template of the procedure.
    procedure_template_id UUID NOT NULL,
    -- Status of the procedure, kept equal by the cascade.
    status_id TEXT NOT NULL DEFAULT 'planned',
    -- Namespace of `slot_id`.
    slot_namespace_id UUID NOT NULL,
    -- Slot the asset fills.
    slot_id UUID NOT NULL,
    -- Namespace of `slot_asset_model_id`.
    slot_asset_model_namespace_id UUID NOT NULL,
    -- Model of the slot.
    slot_asset_model_id UUID NOT NULL,
    -- Role of the slot.
    slot_role_id TEXT NOT NULL,
    -- Namespace of `asset_model_id`.
    asset_model_namespace_id UUID NOT NULL,
    -- Model of the asset, equal to or below the slot's.
    asset_model_id UUID NOT NULL,
    -- Namespace of `asset_model_organization_id`.
    asset_model_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `asset_model_id`.
    asset_model_organization_id UUID NOT NULL,
    -- Namespace of `asset_id`.
    asset_namespace_id UUID,
    -- Tracked asset, NULL when only its model is known.
    asset_id UUID,
    -- Namespace of `asset_organization_id`.
    asset_organization_namespace_id UUID,
    -- connetto organization owning the row named by `asset_id`.
    asset_organization_id UUID,
    CHECK ((asset_organization_namespace_id IS NULL) = (asset_id IS NULL)),
    CHECK ((asset_organization_id IS NULL) = (asset_id IS NULL)),
    -- Namespace of `parent_procedure_asset_id`.
    parent_procedure_asset_namespace_id UUID,
    -- Parent procedure's binding this row inherits through the step's slot binding.
    parent_procedure_asset_id UUID,
    -- Namespace of `parent_procedure_id`.
    parent_procedure_namespace_id UUID,
    -- Parent of the procedure, set exactly on a row that inherits a parent binding.
    parent_procedure_id UUID,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID,
    -- Template of the procedure's parent, copied from the procedure on insert.
    parent_template_id UUID,
    CHECK ((parent_procedure_asset_id IS NULL) = (parent_procedure_id IS NULL)),
    CHECK ((parent_template_namespace_id IS NULL) = (parent_template_id IS NULL)),
    UNIQUE (procedure_namespace_id, procedure_id, slot_namespace_id, slot_id, asset_namespace_id, asset_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_namespace_id, procedure_id, asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_namespace_id, procedure_id, organization_namespace_id, organization_id),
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
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Archive state of the row named by `asset_id`.
    asset_archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Archive state of the row named by `asset_model_id`.
    asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_namespace_id, asset_id, asset_archived, asset_organization_namespace_id, asset_organization_id) REFERENCES assets (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_archived, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (namespace_id, id),
    CHECK ((asset_namespace_id IS NULL) = (asset_id IS NULL)),
    CHECK ((parent_procedure_asset_namespace_id IS NULL) = (parent_procedure_asset_id IS NULL)),
    CHECK ((parent_procedure_namespace_id IS NULL) = (parent_procedure_id IS NULL))
);
-- Supports lookups by `asset_id` and the foreign key check from `assets`.
CREATE INDEX ON procedure_assets (asset_namespace_id, asset_id);
-- Supports lookups by `slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_assets (slot_namespace_id, slot_id);
-- Supports lookups by `parent_procedure_asset_id` and the foreign key check from `procedure_assets`.
CREATE INDEX ON procedure_assets (parent_procedure_asset_namespace_id, parent_procedure_asset_id);
-- Supports lookups by `asset_model_id` and `slot_asset_model_id`, and the foreign key check from `asset_model_ancestors`.
CREATE INDEX ON procedure_assets (asset_model_namespace_id, asset_model_id, slot_asset_model_namespace_id, slot_asset_model_id);
INSERT INTO table_names (id) VALUES ('procedure_assets');

-- The value a procedure records for a parameter its template declares, next
-- to the value its step instructed. The status is a copy of the procedure's,
-- kept by the cascade.
CREATE TABLE procedure_parameter_values (
    -- Namespace of `procedure_id`.
    procedure_namespace_id UUID NOT NULL,
    -- Procedure recording the value.
    procedure_id UUID NOT NULL,
    -- Namespace of `parameter_id`.
    parameter_namespace_id UUID NOT NULL,
    -- Parameter of the procedure's template.
    parameter_id UUID NOT NULL,
    -- Namespace of `procedure_template_id`.
    procedure_template_namespace_id UUID NOT NULL,
    -- Template of the procedure.
    procedure_template_id UUID NOT NULL,
    -- Status of the procedure, kept equal by the cascade.
    status_id TEXT NOT NULL DEFAULT 'planned',
    -- Kind of the parameter's value.
    value_kind_id TEXT NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the procedure.
    organization_id UUID NOT NULL,
    -- Value of a number parameter, in the parameter's unit.
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    -- Value of a text parameter.
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    -- Value of a boolean parameter.
    boolean_value BOOLEAN,
    -- Value the run was instructed to use for a number parameter, its
    -- parent's step parameter, else the template default. The recording
    -- device sends it and the server checks it.
    instructed_number_value DOUBLE PRECISION CHECK (instructed_number_value > '-Infinity'::double precision AND instructed_number_value < 'Infinity'::double precision),
    -- Value the run was instructed to use for a text parameter.
    instructed_text_value TEXT CHECK (instructed_text_value <> '' AND length(instructed_text_value) <= 8192),
    -- Value the run was instructed to use for a boolean parameter.
    instructed_boolean_value BOOLEAN,
    -- Why the recorded value differs from the instructed one, or why a value
    -- outside a strict range stands.
    deviation_reason TEXT CHECK (deviation_reason <> '' AND length(deviation_reason) <= 8192),
    PRIMARY KEY (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, organization_namespace_id, organization_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    CHECK (instructed_number_value IS NULL OR value_kind_id = 'number'),
    CHECK (instructed_text_value IS NULL OR value_kind_id = 'text'),
    CHECK (instructed_boolean_value IS NULL OR value_kind_id = 'boolean'),
    FOREIGN KEY (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `parameter_id` and the foreign key check from `procedure_template_parameters`.
CREATE INDEX ON procedure_parameter_values (parameter_namespace_id, parameter_id);
INSERT INTO table_names (id) VALUES ('procedure_parameter_values');

-- What became of an asset flowing through a step under a parent run, at one
-- iteration of the step. `again` sends the asset into the next iteration of
-- a repeated step, `done` closes the step for it, and `failed` takes it out
-- of the parent's flow. An outcome decided when a run completed names that
-- run, and an asset failing outside a run names none.
CREATE TABLE procedure_asset_outcomes (
    -- Namespace of `parent_procedure_id`.
    parent_procedure_namespace_id UUID NOT NULL,
    -- Parent run the asset flows through.
    parent_procedure_id UUID NOT NULL,
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step of the parent's template the asset flows through.
    step_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template of the parent run.
    parent_template_id UUID NOT NULL,
    -- Namespace of `flowing_binding_id`.
    flowing_binding_namespace_id UUID NOT NULL,
    -- Parent run's binding of the asset in the step's flow slot.
    flowing_binding_id UUID NOT NULL,
    -- Iteration of the step the outcome ends.
    iteration BIGINT NOT NULL CHECK (iteration >= 1),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent run.
    organization_id UUID NOT NULL,
    -- `again`, `done` or `failed`.
    outcome_id TEXT NOT NULL REFERENCES asset_outcome_kinds (id),
    -- Namespace of `run_id`.
    run_namespace_id UUID,
    -- Completed run of the step whose assets the outcome decides.
    run_id UUID,
    -- Outcome the step's decision expression proposed on the device.
    proposed_outcome_id TEXT REFERENCES asset_outcome_kinds (id),
    -- Why the performer decided otherwise than the proposal.
    override_reason TEXT CHECK (override_reason <> '' AND length(override_reason) <= 8192),
    -- Free-text note, the reason of a failure.
    note TEXT CHECK (note <> '' AND length(note) <= 65536),
    -- connetto user who decided.
    decided_by_id UUID REFERENCES users (id),
    -- Namespace of `decided_by_installation_id`.
    decided_by_installation_namespace_id UUID,
    -- App installation that decided.
    decided_by_installation_id UUID,
    -- When the outcome was decided, by the clock of the device that recorded
    -- it, under the same bound as a procedure's times.
    decided_at TIMESTAMPTZ NOT NULL CHECK (decided_at <= now() + interval '5 minutes'),
    PRIMARY KEY (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id),
    CHECK (outcome_id <> 'failed' OR (note IS NOT NULL AND (note ~ '[^[:space:]]'))),
    CHECK (outcome_id = 'failed' OR run_id IS NOT NULL),
    CHECK (proposed_outcome_id = outcome_id OR (override_reason IS NOT NULL AND (override_reason ~ '[^[:space:]]'))),
    CHECK ((run_namespace_id IS NULL) = (run_id IS NULL)),
    CHECK ((decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)),
    CHECK ((decided_by_id IS NOT NULL) <> (decided_by_installation_id IS NOT NULL)),
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (flowing_binding_namespace_id, flowing_binding_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_assets (namespace_id, id, procedure_namespace_id, procedure_id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `parent_procedure_id`, `parent_template_id` and `organization_id`, and the cascade from `procedures`.
CREATE INDEX ON procedure_asset_outcomes (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `step_id`, `parent_template_id` and `organization_id`, and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_asset_outcomes (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `flowing_binding_id`, `parent_procedure_id` and `organization_id`, and the foreign key check from `procedure_assets`.
CREATE INDEX ON procedure_asset_outcomes (flowing_binding_namespace_id, flowing_binding_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id);
-- Supports lookups by `run_id`, `parent_procedure_id` and `organization_id`, and the foreign key check from `procedures`.
CREATE INDEX ON procedure_asset_outcomes (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id);
-- Supports lookups by `organization_id` and `decided_by_installation_id`, and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_asset_outcomes (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id);
-- Supports lookups by `organization_id`, `parent_procedure_id` and `archived`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_asset_outcomes (organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, archived);
-- Supports lookups by `decided_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_asset_outcomes (decided_by_id);
-- Supports lookups by `outcome_id` and the foreign key check from `asset_outcome_kinds`.
CREATE INDEX ON procedure_asset_outcomes (outcome_id);
-- Supports lookups by `proposed_outcome_id` and the foreign key check from `asset_outcome_kinds`.
CREATE INDEX ON procedure_asset_outcomes (proposed_outcome_id);
INSERT INTO table_names (id) VALUES ('procedure_asset_outcomes');

-- A value a decision read for one of its step's decision variables, as the
-- device uploaded it with the outcome.
CREATE TABLE procedure_asset_outcome_inputs (
    -- Namespace of `parent_procedure_id`.
    parent_procedure_namespace_id UUID NOT NULL,
    -- Parent run of the outcome.
    parent_procedure_id UUID NOT NULL,
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Deciding step of the outcome.
    step_id UUID NOT NULL,
    -- Namespace of `flowing_binding_id`.
    flowing_binding_namespace_id UUID NOT NULL,
    -- Parent run's binding the outcome decides.
    flowing_binding_id UUID NOT NULL,
    -- Iteration the outcome ends.
    iteration BIGINT NOT NULL,
    -- Namespace of `variable_id`.
    variable_namespace_id UUID NOT NULL,
    -- Decision variable of the step the value was read for.
    variable_id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent run.
    organization_id UUID NOT NULL,
    -- Kind of the variable's value.
    value_kind_id TEXT NOT NULL,
    -- Value of a number variable.
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    -- Value of a text variable.
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    -- Value of a boolean variable.
    boolean_value BOOLEAN,
    PRIMARY KEY (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id, variable_namespace_id, variable_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id)
        REFERENCES procedure_asset_outcomes (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, flowing_binding_namespace_id, flowing_binding_id, iteration, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (variable_namespace_id, variable_id, step_namespace_id, step_id, value_kind_id)
        REFERENCES procedure_template_decision_variables (namespace_id, id, step_namespace_id, step_id, value_kind_id) ON DELETE RESTRICT,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `variable_id`, `step_id` and `value_kind_id`, and the foreign key check from `procedure_template_decision_variables`.
CREATE INDEX ON procedure_asset_outcome_inputs (variable_namespace_id, variable_id, step_namespace_id, step_id, value_kind_id);
-- Supports lookups by `organization_id`, `parent_procedure_id` and `archived`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_asset_outcome_inputs (organization_namespace_id, organization_id, parent_procedure_namespace_id, parent_procedure_id, archived);
INSERT INTO table_names (id) VALUES ('procedure_asset_outcome_inputs');

-- The alternative a run of an alternative step took for an asset flowing
-- through it, with the alternative the step's expressions proposed on the
-- device and why the performer took another. No proposal means the
-- expressions did not reduce to one alternative.
CREATE TABLE procedure_asset_choices (
    -- Namespace of `run_id`.
    run_namespace_id UUID NOT NULL,
    -- Run of the step that took the asset.
    run_id UUID NOT NULL,
    -- Namespace of `parent_procedure_id`.
    parent_procedure_namespace_id UUID NOT NULL,
    -- Parent run the asset flows through.
    parent_procedure_id UUID NOT NULL,
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step of the parent's template the run performs.
    step_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template of the parent run.
    parent_template_id UUID NOT NULL,
    -- Namespace of `chosen_template_id`.
    chosen_template_namespace_id UUID NOT NULL,
    -- Alternative the run took, its template.
    chosen_template_id UUID NOT NULL,
    -- Namespace of `flowing_binding_id`.
    flowing_binding_namespace_id UUID NOT NULL,
    -- Parent run's binding of the asset in the step's flow slot.
    flowing_binding_id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the runs.
    organization_id UUID NOT NULL,
    -- Namespace of `proposed_template_id`.
    proposed_template_namespace_id UUID,
    -- Alternative the step's expressions proposed for the asset.
    proposed_template_id UUID,
    -- Why the performer took another alternative than the proposed one.
    override_reason TEXT CHECK (override_reason <> '' AND length(override_reason) <= 8192),
    PRIMARY KEY (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, organization_namespace_id, organization_id),
    UNIQUE (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, step_namespace_id, step_id, organization_namespace_id, organization_id),
    CHECK ((proposed_template_namespace_id IS NULL) = (proposed_template_id IS NULL)),
    CHECK ((proposed_template_namespace_id, proposed_template_id) = (chosen_template_namespace_id, chosen_template_id)
        OR (override_reason IS NOT NULL AND (override_reason ~ '[^[:space:]]'))),
    FOREIGN KEY (run_namespace_id, run_id, chosen_template_namespace_id, chosen_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, proposed_template_namespace_id, proposed_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (flowing_binding_namespace_id, flowing_binding_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_assets (namespace_id, id, procedure_namespace_id, procedure_id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, run_namespace_id, run_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `run_id`, `chosen_template_id` and `organization_id`, and the cascade from `procedures`.
CREATE INDEX ON procedure_asset_choices (run_namespace_id, run_id, chosen_template_namespace_id, chosen_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `run_id`, `parent_procedure_id` and `organization_id`, and the cascade from `procedures`.
CREATE INDEX ON procedure_asset_choices (run_namespace_id, run_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id);
-- Supports lookups by `parent_procedure_id`, `parent_template_id` and `organization_id`, and the cascade from `procedures`.
CREATE INDEX ON procedure_asset_choices (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `step_id`, `parent_template_id`, `chosen_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_asset_choices (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `step_id`, `parent_template_id`, `proposed_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_asset_choices (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, proposed_template_namespace_id, proposed_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `flowing_binding_id`, `parent_procedure_id` and `organization_id`, and the foreign key check from `procedure_assets`.
CREATE INDEX ON procedure_asset_choices (flowing_binding_namespace_id, flowing_binding_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id);
-- Supports lookups by `organization_id`, `run_id` and `archived`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_asset_choices (organization_namespace_id, organization_id, run_namespace_id, run_id, archived);
INSERT INTO table_names (id) VALUES ('procedure_asset_choices');

-- A value the evaluation of a choice read for one of its step's decision
-- variables, as the device uploaded it with the run.
CREATE TABLE procedure_asset_choice_inputs (
    -- Namespace of `run_id`.
    run_namespace_id UUID NOT NULL,
    -- Run of the choice.
    run_id UUID NOT NULL,
    -- Namespace of `flowing_binding_id`.
    flowing_binding_namespace_id UUID NOT NULL,
    -- Parent run's binding the choice was made for.
    flowing_binding_id UUID NOT NULL,
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step of the choice.
    step_id UUID NOT NULL,
    -- Namespace of `variable_id`.
    variable_namespace_id UUID NOT NULL,
    -- Decision variable of the step the value was read for.
    variable_id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the run.
    organization_id UUID NOT NULL,
    -- Kind of the variable's value.
    value_kind_id TEXT NOT NULL,
    -- Value of a number variable.
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    -- Value of a text variable.
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    -- Value of a boolean variable.
    boolean_value BOOLEAN,
    PRIMARY KEY (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, step_namespace_id, step_id, organization_namespace_id, organization_id)
        REFERENCES procedure_asset_choices (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, step_namespace_id, step_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (variable_namespace_id, variable_id, step_namespace_id, step_id, value_kind_id)
        REFERENCES procedure_template_decision_variables (namespace_id, id, step_namespace_id, step_id, value_kind_id) ON DELETE RESTRICT,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, run_namespace_id, run_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `run_id`, `flowing_binding_id`, `step_id` and `organization_id`, and the cascade from `procedure_asset_choices`.
CREATE INDEX ON procedure_asset_choice_inputs (run_namespace_id, run_id, flowing_binding_namespace_id, flowing_binding_id, step_namespace_id, step_id, organization_namespace_id, organization_id);
-- Supports lookups by `variable_id`, `step_id` and `value_kind_id`, and the foreign key check from `procedure_template_decision_variables`.
CREATE INDEX ON procedure_asset_choice_inputs (variable_namespace_id, variable_id, step_namespace_id, step_id, value_kind_id);
-- Supports lookups by `organization_id`, `run_id` and `archived`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_asset_choice_inputs (organization_namespace_id, organization_id, run_namespace_id, run_id, archived);
INSERT INTO table_names (id) VALUES ('procedure_asset_choice_inputs');

-- Locks a procedure row of an organization before checking its dependents.
CREATE FUNCTION lock_procedure(locked_organization_namespace_id UUID, locked_organization_id UUID, locked_procedure_namespace_id UUID, locked_procedure_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM procedure.id FROM public.procedures procedure
        WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (locked_procedure_namespace_id, locked_procedure_id, locked_organization_namespace_id, locked_organization_id)
        FOR NO KEY UPDATE;
END;
$$;
REVOKE ALL ON procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT, UPDATE (id, status_id, ended_at) ON procedures TO aps_writer;
REVOKE ALL ON procedure_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_parameter_values FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_asset_outcomes FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_asset_outcome_inputs FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_asset_choices FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_asset_choice_inputs FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT ON procedure_assets, procedure_parameter_values, procedure_asset_outcomes, procedure_asset_outcome_inputs, procedure_asset_choices,
    procedure_asset_choice_inputs, memberships TO aps_writer;
ALTER FUNCTION lock_procedure(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_procedure(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Lists a step with every step it follows through edges.
CREATE FUNCTION upstream_steps(checked_step_namespace_id UUID, checked_step_id UUID) RETURNS TABLE (step_namespace_id UUID, step_id UUID)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE upstream (namespace_id, id) AS (
        SELECT checked_step_namespace_id, checked_step_id
        UNION
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id
        FROM public.procedure_template_step_edges edge
        JOIN upstream ON (edge.successor_step_namespace_id, edge.successor_step_id) = (upstream.namespace_id, upstream.id)
    )
    SELECT upstream.namespace_id, upstream.id FROM upstream
$$;
ALTER FUNCTION upstream_steps(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION upstream_steps(UUID, UUID) FROM PUBLIC;

-- Whether the parent's binding failed at the step or at a step the step
-- follows, by a `failed` outcome or by a failed run binding it.
CREATE FUNCTION binding_failed_through(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.procedure_asset_outcomes outcome
        WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND outcome.outcome_id = 'failed'
          AND (outcome.step_namespace_id, outcome.step_id) IN (SELECT * FROM public.upstream_steps(checked_step_namespace_id, checked_step_id))
    ) OR EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_assets flowing ON (flowing.procedure_namespace_id, flowing.procedure_id) = (run.namespace_id, run.id)
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND run.status_id = 'failed'
          AND (flowing.parent_procedure_asset_namespace_id, flowing.parent_procedure_asset_id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (run.step_namespace_id, run.step_id) IN (SELECT * FROM public.upstream_steps(checked_step_namespace_id, checked_step_id))
    )
$$;
ALTER FUNCTION binding_failed_through(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION binding_failed_through(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether the step closed for the parent's binding: decided `done`, skipped,
-- or completed by a run of a step that does not repeat.
CREATE FUNCTION binding_closed_at(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.procedure_asset_outcomes outcome
        WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND (outcome.step_namespace_id, outcome.step_id) = (checked_step_namespace_id, checked_step_id)
          AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND outcome.outcome_id = 'done'
    ) OR EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_assets flowing ON (flowing.procedure_namespace_id, flowing.procedure_id) = (run.namespace_id, run.id)
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND (run.step_namespace_id, run.step_id) = (checked_step_namespace_id, checked_step_id)
          AND (flowing.parent_procedure_asset_namespace_id, flowing.parent_procedure_asset_id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (run.status_id = 'skipped' OR (run.status_id = 'completed' AND NOT step.repeated))
    )
$$;
ALTER FUNCTION binding_closed_at(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION binding_closed_at(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether the step closed under the parent. A step without a flow slot
-- closes with its completed or skipped run, and a step with one once it
-- closed for every binding of the slot that did not fail on the way.
CREATE FUNCTION step_closed(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE WHEN step.flow_slot_id IS NULL THEN EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND (run.step_namespace_id, run.step_id) = (step.namespace_id, step.id) AND run.status_id IN ('completed', 'skipped')
    ) ELSE NOT EXISTS (
        SELECT 1 FROM public.procedure_assets flowing
        WHERE (flowing.procedure_namespace_id, flowing.procedure_id) = (checked_parent_namespace_id, checked_parent_id)
          AND (flowing.slot_namespace_id, flowing.slot_id) = (step.flow_slot_namespace_id, step.flow_slot_id)
          AND NOT public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, step.namespace_id, step.id, flowing.namespace_id, flowing.id)
          AND NOT public.binding_closed_at(checked_parent_namespace_id, checked_parent_id, step.namespace_id, step.id, flowing.namespace_id, flowing.id)
    ) END
    FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id)
$$;
ALTER FUNCTION step_closed(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION step_closed(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether a predecessor step lets a successor take the parent's binding,
-- NULL for a successor without a flow slot. The predecessor closed for the
-- binding when it flows the binding's slot, or as a whole otherwise. A
-- non-blocking predecessor counts as closed, and an optional predecessor
-- without a run in progress over the binding counts as skipped.
CREATE FUNCTION predecessor_closed_for(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_predecessor_namespace_id UUID, checked_predecessor_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE WHEN flow.shared
            THEN public.binding_closed_at(checked_parent_namespace_id, checked_parent_id, predecessor.namespace_id, predecessor.id, checked_flowing_namespace_id, checked_flowing_id)
            ELSE public.step_closed(checked_parent_namespace_id, checked_parent_id, predecessor.namespace_id, predecessor.id) END
        OR NOT predecessor.blocking
        OR (predecessor.optional AND NOT EXISTS (
            SELECT 1 FROM public.procedures run
            WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
              AND (run.step_namespace_id, run.step_id) = (predecessor.namespace_id, predecessor.id) AND run.status_id = 'in_progress'
              AND (NOT flow.shared OR EXISTS (
                  SELECT 1 FROM public.procedure_assets flowing
                  WHERE (flowing.procedure_namespace_id, flowing.procedure_id) = (run.namespace_id, run.id)
                    AND (flowing.parent_procedure_asset_namespace_id, flowing.parent_procedure_asset_id) = (checked_flowing_namespace_id, checked_flowing_id)
              ))
        ))
    FROM public.procedure_template_steps predecessor
    CROSS JOIN LATERAL (SELECT EXISTS (
        SELECT 1 FROM public.procedure_assets binding
        WHERE (binding.namespace_id, binding.id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (binding.slot_namespace_id, binding.slot_id) = (predecessor.flow_slot_namespace_id, predecessor.flow_slot_id)
    ) AS shared) flow
    WHERE (predecessor.namespace_id, predecessor.id) = (checked_predecessor_namespace_id, checked_predecessor_id)
$$;
ALTER FUNCTION predecessor_closed_for(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION predecessor_closed_for(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Why the parent's binding cannot take an iteration of a step with a flow
-- slot, NULL when it can. `failed` when it failed on the way, `iteration`
-- when the previous iteration did not decide again, `predecessor` when a
-- predecessor did not close for it, and, with `whole_batch` on a step
-- waiting for its batch, `batch` when a predecessor did not close for
-- another binding of the slot that did not fail on the way.
CREATE FUNCTION flow_refusal(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID, checked_iteration BIGINT, whole_batch BOOLEAN) RETURNS TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE
        WHEN public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, checked_step_namespace_id, checked_step_id, checked_flowing_namespace_id, checked_flowing_id)
            THEN 'failed'
        WHEN checked_iteration > 1 AND NOT EXISTS (
            SELECT 1 FROM public.procedure_asset_outcomes outcome
            WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
              AND (outcome.step_namespace_id, outcome.step_id) = (checked_step_namespace_id, checked_step_id)
              AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (checked_flowing_namespace_id, checked_flowing_id)
              AND outcome.iteration = checked_iteration - 1 AND outcome.outcome_id = 'again'
        ) THEN 'iteration'
        WHEN EXISTS (
            SELECT 1 FROM public.procedure_template_step_edges edge
            WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (checked_step_namespace_id, checked_step_id)
              AND NOT public.predecessor_closed_for(checked_parent_namespace_id, checked_parent_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id,
                  checked_flowing_namespace_id, checked_flowing_id)
        ) THEN 'predecessor'
        WHEN whole_batch AND EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            JOIN public.procedure_template_step_edges edge ON (edge.successor_step_namespace_id, edge.successor_step_id) = (step.namespace_id, step.id)
            JOIN public.procedure_assets other ON (other.slot_namespace_id, other.slot_id) = (step.flow_slot_namespace_id, step.flow_slot_id)
            WHERE (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id) AND step.waits_for_batch
              AND (other.procedure_namespace_id, other.procedure_id) = (checked_parent_namespace_id, checked_parent_id)
              AND (other.namespace_id, other.id) <> (checked_flowing_namespace_id, checked_flowing_id)
              AND NOT public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, step.namespace_id, step.id, other.namespace_id, other.id)
              AND NOT public.predecessor_closed_for(checked_parent_namespace_id, checked_parent_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id,
                  other.namespace_id, other.id)
        ) THEN 'batch'
    END
$$;
ALTER FUNCTION flow_refusal(UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION flow_refusal(UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) FROM PUBLIC;

-- Rejects a run taking the parent's binding at its iteration of a step with
-- a flow slot, for the reason `flow_refusal` names.
CREATE FUNCTION require_flow_ready(run_id UUID, checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID, checked_iteration BIGINT, whole_batch BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    refusal TEXT := public.flow_refusal(checked_parent_namespace_id, checked_parent_id, checked_step_namespace_id, checked_step_id,
        checked_flowing_namespace_id, checked_flowing_id, checked_iteration, whole_batch);
BEGIN
    IF refusal = 'failed' THEN
        RAISE EXCEPTION 'binding % failed and leaves the flow of procedure %', checked_flowing_id, checked_parent_id
            USING ERRCODE = 'check_violation';
    ELSIF refusal = 'iteration' THEN
        RAISE EXCEPTION 'binding % starts iteration % of step % without iteration % deciding again', checked_flowing_id, checked_iteration, checked_step_id, checked_iteration - 1
            USING ERRCODE = 'check_violation';
    ELSIF refusal = 'predecessor' THEN
        RAISE EXCEPTION 'procedure % takes binding % before a predecessor step closed for it', run_id, checked_flowing_id
            USING ERRCODE = 'check_violation';
    ELSIF refusal = 'batch' THEN
        RAISE EXCEPTION 'procedure % takes binding % before every asset of its batch closed at the predecessor steps', run_id, checked_flowing_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_flow_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_flow_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) FROM PUBLIC;

-- Checks every parent binding a run takes through its step's flow slot, for
-- a run starting with `whole_batch` and for a run skipped without it.
CREATE FUNCTION require_run_flow_ready(run_namespace_id UUID, run_id UUID, whole_batch BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    taken RECORD;
BEGIN
    FOR taken IN
        SELECT run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, run.iteration,
            child.parent_procedure_asset_namespace_id AS flowing_namespace_id, child.parent_procedure_asset_id AS flowing_id
        FROM public.procedures run
        JOIN public.procedure_assets child
            ON (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id) = (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id)
        WHERE (run.namespace_id, run.id) = (run_namespace_id, run_id) AND child.parent_procedure_asset_id IS NOT NULL
          AND EXISTS (
              SELECT 1 FROM public.procedure_assets flowing
              WHERE (flowing.namespace_id, flowing.id, flowing.organization_namespace_id, flowing.organization_id)
                  = (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id, child.organization_namespace_id, child.organization_id)
                AND EXISTS (
                    SELECT 1 FROM public.procedure_template_steps step
                    WHERE (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
                      AND (step.flow_slot_namespace_id, step.flow_slot_id) = (flowing.slot_namespace_id, flowing.slot_id)))
        ORDER BY child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id
    LOOP
        PERFORM public.require_flow_ready(run_id, taken.parent_procedure_namespace_id, taken.parent_procedure_id, taken.step_namespace_id, taken.step_id,
            taken.flowing_namespace_id, taken.flowing_id, taken.iteration, whole_batch);
    END LOOP;
END;
$$;
ALTER FUNCTION require_run_flow_ready(UUID, UUID, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_run_flow_ready(UUID, UUID, BOOLEAN) FROM PUBLIC;

-- Rejects starting a step without a flow slot before each of its
-- predecessors under the same parent closed.
CREATE FUNCTION require_predecessors_closed(procedure_id UUID, parent_namespace_id UUID, parent_id UUID, current_step_namespace_id UUID, current_step_id UUID)
RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_edges edge
        WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (current_step_namespace_id, current_step_id)
          AND NOT public.predecessor_closed_for(parent_namespace_id, parent_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id, NULL, NULL)
    ) THEN
        RAISE EXCEPTION 'procedure % starts before a predecessor step closed', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Rejects closing a procedure while a child is planned, or in progress at a
-- blocking step. A run of a non-blocking step in progress outlives it.
CREATE FUNCTION require_no_open_children(procedure_namespace_id UUID, procedure_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures child
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
        WHERE (child.parent_procedure_namespace_id, child.parent_procedure_id) = (procedure_namespace_id, procedure_id)
          AND (child.status_id = 'planned' OR (child.status_id = 'in_progress' AND step.blocking))
    ) THEN
        RAISE EXCEPTION 'procedure % has children that are still open', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_no_open_children(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_no_open_children(UUID, UUID) FROM PUBLIC;

-- Whether skipping a run is a deviation that needs its reason: its step is
-- not optional, it skips an iteration a decision asked for, or it skips an
-- asset whose attempt at the same iteration was aborted.
CREATE FUNCTION skip_needs_reason(checked_namespace_id UUID, checked_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT NOT step.optional OR run.iteration > 1 OR EXISTS (
        SELECT 1 FROM public.procedures attempt
        JOIN public.procedure_assets attempt_binding ON (attempt_binding.procedure_namespace_id, attempt_binding.procedure_id) = (attempt.namespace_id, attempt.id)
        WHERE (attempt.parent_procedure_namespace_id, attempt.parent_procedure_id) = (run.parent_procedure_namespace_id, run.parent_procedure_id)
          AND (attempt.step_namespace_id, attempt.step_id) = (run.step_namespace_id, run.step_id)
          AND attempt.iteration = run.iteration AND attempt.status_id = 'aborted'
          AND EXISTS (
              SELECT 1 FROM public.procedure_assets child
              WHERE (child.procedure_namespace_id, child.procedure_id) = (run.namespace_id, run.id)
                AND (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id) = (attempt_binding.parent_procedure_asset_namespace_id, attempt_binding.parent_procedure_asset_id))
    )
    FROM public.procedures run
    JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
    WHERE (run.namespace_id, run.id) = (checked_namespace_id, checked_id)
$$;
ALTER FUNCTION skip_needs_reason(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION skip_needs_reason(UUID, UUID) FROM PUBLIC;

-- Rejects a skip that needs a reason without one in its note.
CREATE FUNCTION require_skip_reason(skipped_namespace_id UUID, skipped_id UUID, reason TEXT) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF (reason IS NULL OR btrim(reason) = '') AND public.skip_needs_reason(skipped_namespace_id, skipped_id) THEN
        RAISE EXCEPTION 'procedure % skips a required step without a reason in its note', skipped_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_skip_reason(UUID, UUID, TEXT) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_skip_reason(UUID, UUID, TEXT) FROM PUBLIC;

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

-- Guards the life of a procedure. It is inserted planned or in progress on its
-- template's instance table and under an open parent, starts once its parent
-- runs and its step is ready, completes with its slots, required parameters,
-- required steps and bindings fulfilled, and once closed changes only its
-- note.
CREATE FUNCTION guard_procedure() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
    run_step public.procedure_template_steps;
    template_table public.table_kind;
    instance_table public.table_kind;
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.parent_procedure_id IS NOT NULL THEN
            PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.parent_procedure_namespace_id, OLD.parent_procedure_id);
            SELECT parent.status_id INTO parent_status FROM public.procedures parent WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (OLD.parent_procedure_namespace_id, OLD.parent_procedure_id, OLD.organization_namespace_id, OLD.organization_id);
            IF parent_status IN ('completed', 'aborted', 'skipped', 'failed') THEN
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
            IF parent_status IS NULL OR parent_status IN ('completed', 'aborted', 'skipped', 'failed')
                OR (parent_status = 'planned' AND NEW.status_id <> 'planned') THEN
                RAISE EXCEPTION 'procedure % cannot be % under a parent that is %', NEW.id, NEW.status_id, parent_status
                    USING ERRCODE = 'check_violation';
            END IF;
            SELECT * INTO run_step FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
            IF NEW.iteration > 1 AND NOT run_step.repeated THEN
                RAISE EXCEPTION 'procedure % runs iteration % of step %, which is not repeated', NEW.id, NEW.iteration, NEW.step_id
                    USING ERRCODE = 'check_violation';
            END IF;
            IF run_step.flow_slot_id IS NULL THEN
                IF EXISTS (
                    SELECT 1 FROM public.procedures sibling
                    WHERE (sibling.parent_procedure_namespace_id, sibling.parent_procedure_id, sibling.organization_namespace_id, sibling.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
                      AND (sibling.step_namespace_id, sibling.step_id) = (NEW.step_namespace_id, NEW.step_id)
                      AND (sibling.namespace_id, sibling.id) <> (NEW.namespace_id, NEW.id) AND sibling.status_id <> 'aborted'
                ) THEN
                    RAISE EXCEPTION 'step % already runs under procedure %', NEW.step_id, NEW.parent_procedure_id
                        USING ERRCODE = 'unique_violation';
                END IF;
                IF NEW.status_id = 'in_progress' THEN
                    PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id);
                END IF;
            END IF;
        END IF;
        RETURN NEW;
    END IF;

    IF OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed') THEN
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
            PERFORM public.require_skip_reason(NEW.namespace_id, NEW.id, NEW.note);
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
            SELECT * INTO run_step FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
            IF run_step.flow_slot_id IS NULL THEN
                PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id);
            ELSE
                PERFORM public.require_run_flow_ready(NEW.namespace_id, NEW.id, TRUE);
            END IF;
        END IF;
        RETURN NEW;
    END IF;

    IF NEW.status_id = 'skipped' THEN
        IF OLD.status_id <> 'planned' THEN
            RAISE EXCEPTION 'procedure % is %, and only a planned step can be skipped', NEW.id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        PERFORM public.require_no_open_children(NEW.namespace_id, NEW.id);
        PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
        PERFORM public.require_run_flow_ready(NEW.namespace_id, NEW.id, FALSE);
        PERFORM public.require_skip_reason(NEW.namespace_id, NEW.id, NEW.note);
        RETURN NEW;
    END IF;

    IF NEW.status_id = 'aborted' THEN
        UPDATE public.procedures child SET status_id = 'aborted', ended_at = NEW.ended_at
        WHERE (child.parent_procedure_namespace_id, child.parent_procedure_id, child.organization_namespace_id, child.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id) AND child.status_id IN ('planned', 'in_progress');
        RETURN NEW;
    END IF;

    IF OLD.status_id = 'in_progress' AND NEW.status_id = 'failed' THEN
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
                  WHERE (binding.procedure_namespace_id, binding.procedure_id, binding.organization_namespace_id, binding.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id) AND (binding.slot_namespace_id, binding.slot_id) = (slot.namespace_id, slot.id)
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
                  WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.organization_namespace_id, recorded.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id) AND (recorded.parameter_namespace_id, recorded.parameter_id) = (parameter.namespace_id, parameter.id)
              )
        ) THEN
            RAISE EXCEPTION 'procedure % completes without a required parameter value', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
              AND NOT step.optional AND step.blocking
              AND NOT public.step_closed(NEW.namespace_id, NEW.id, step.namespace_id, step.id)
        ) THEN
            RAISE EXCEPTION 'procedure % completes with a required step neither completed nor skipped', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_assets parent_binding
            WHERE (parent_binding.procedure_namespace_id, parent_binding.procedure_id, parent_binding.organization_namespace_id, parent_binding.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id)
              AND parent_binding.slot_role_id IN ('produced', 'consumed', 'intermediate')
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_asset_outcomes outcome
                  WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.organization_namespace_id, outcome.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id)
                    AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (parent_binding.namespace_id, parent_binding.id)
                    AND outcome.outcome_id = 'failed'
              )
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_assets failed_binding
                  JOIN public.procedures failed_run ON (failed_run.namespace_id, failed_run.id, failed_run.organization_namespace_id, failed_run.organization_id) = (failed_binding.procedure_namespace_id, failed_binding.procedure_id, failed_binding.organization_namespace_id, failed_binding.organization_id)
                  WHERE (failed_binding.parent_procedure_asset_namespace_id, failed_binding.parent_procedure_asset_id, failed_binding.organization_namespace_id, failed_binding.organization_id) = (parent_binding.namespace_id, parent_binding.id, NEW.organization_namespace_id, NEW.organization_id)
                    AND failed_run.status_id = 'failed'
              )
              AND EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings fulfillment
                  WHERE (fulfillment.parent_template_namespace_id, fulfillment.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
                    AND (fulfillment.parent_slot_namespace_id, fulfillment.parent_slot_id) = (parent_binding.slot_namespace_id, parent_binding.slot_id)
                    AND fulfillment.child_role_id IN ('produced', 'consumed')
                    AND NOT EXISTS (
                        SELECT 1 FROM public.procedure_assets child_binding
                        JOIN public.procedures child ON (child.namespace_id, child.id, child.organization_namespace_id, child.organization_id) = (child_binding.procedure_namespace_id, child_binding.procedure_id, child_binding.organization_namespace_id, child_binding.organization_id)
                        WHERE (child_binding.parent_procedure_asset_namespace_id, child_binding.parent_procedure_asset_id, child_binding.organization_namespace_id, child_binding.organization_id) = (parent_binding.namespace_id, parent_binding.id, NEW.organization_namespace_id, NEW.organization_id)
                          AND (child_binding.slot_namespace_id, child_binding.slot_id) = (fulfillment.child_slot_namespace_id, fulfillment.child_slot_id)
                          AND (child.parent_procedure_namespace_id, child.parent_procedure_id, child.organization_namespace_id, child.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id)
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
-- Rejects a procedure or status change its template, parent, steps or bindings do not allow.
CREATE TRIGGER procedures_guard AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id, iteration, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note OR DELETE ON procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure();
-- Rejects a performer other than the caller when a procedure names a performer or starts, completes or fails.
CREATE TRIGGER procedures_performer BEFORE UPDATE OF performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, status_id ON procedures
    FOR EACH ROW WHEN (((NEW.performed_by_id, NEW.performed_by_installation_namespace_id, NEW.performed_by_installation_id)
            IS DISTINCT FROM (OLD.performed_by_id, OLD.performed_by_installation_namespace_id, OLD.performed_by_installation_id)
            AND (NEW.performed_by_id IS NOT NULL OR NEW.performed_by_installation_namespace_id IS NOT NULL OR NEW.performed_by_installation_id IS NOT NULL))
        OR (OLD.status_id IS DISTINCT FROM NEW.status_id AND NEW.status_id IN ('in_progress', 'completed', 'failed')))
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
-- Copies a changed procedure status into its bindings and parameter values.
CREATE TRIGGER procedures_status_copy AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_procedure_status();

-- Rejects, wherever both times are known, a procedure starting before its
-- parent started or, at a blocking step, ending after its parent ended, and
-- a run starting before a run of a blocking predecessor step under the same
-- parent ended. An aborted predecessor run closes nothing and is ignored.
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
    JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
    WHERE ((child.namespace_id, child.id) = (checked_namespace_id, checked_id) OR (parent.namespace_id, parent.id) = (checked_namespace_id, checked_id)) AND child.ended_at > parent.ended_at
      AND step.blocking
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
              SELECT 1 FROM public.procedure_template_steps successor_step, public.procedure_template_steps predecessor_step
              WHERE (successor_step.namespace_id, successor_step.id) = (successor.step_namespace_id, successor.step_id)
                AND (predecessor_step.namespace_id, predecessor_step.id) = (predecessor.step_namespace_id, predecessor.step_id) AND predecessor_step.blocking
                AND (successor_step.flow_slot_id IS NULL OR predecessor_step.flow_slot_id IS NULL OR EXISTS (
                    SELECT 1 FROM public.procedure_assets successor_binding
                    WHERE (successor_binding.procedure_namespace_id, successor_binding.procedure_id) = (successor.namespace_id, successor.id)
                      AND EXISTS (
                          SELECT 1 FROM public.procedure_assets predecessor_binding
                          WHERE (predecessor_binding.procedure_namespace_id, predecessor_binding.procedure_id) = (predecessor.namespace_id, predecessor.id)
                            AND (predecessor_binding.parent_procedure_asset_namespace_id, predecessor_binding.parent_procedure_asset_id)
                                = (successor_binding.parent_procedure_asset_namespace_id, successor_binding.parent_procedure_asset_id))
                ))
          )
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
-- Checks at commit the times of a written procedure against its parent, children and sibling runs.
CREATE CONSTRAINT TRIGGER procedures_times AFTER INSERT OR UPDATE OF started_at, ended_at ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_times();

-- Rejects bindings on closed procedures, enforces `maximum_count`, and makes
-- a row filling a child slot its step binds inherit the parent's row of the
-- bound parent slot. A row other rows inherit or outcomes decide keeps its
-- asset and stays. A run in progress or completed that binds an asset keeps
-- its history and is aborted instead of deleted. A run takes a parent
-- binding through its step's flow slot only where no other attempt at the
-- same iteration holds it, and a run in progress only once it is ready.
CREATE FUNCTION guard_procedure_asset() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    bound_parent_slot_namespace_id UUID;
    bound_parent_slot UUID;
    flow_slot_namespace_id UUID;
    flow_slot UUID;
    run_step_namespace_id UUID;
    run_step_id UUID;
    run_iteration BIGINT;
    run_status TEXT;
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.procedure_namespace_id, OLD.procedure_id);
        IF EXISTS (SELECT 1 FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (OLD.procedure_namespace_id, OLD.procedure_id, OLD.organization_namespace_id, OLD.organization_id)) THEN
            IF OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed') THEN
                RAISE EXCEPTION 'procedure % is %, so its assets cannot change', OLD.procedure_id, OLD.status_id
                    USING ERRCODE = 'check_violation';
            END IF;
        ELSIF OLD.asset_id IS NOT NULL AND OLD.status_id IN ('in_progress', 'completed') THEN
            RAISE EXCEPTION 'procedure % is % and uses an asset, so it cannot be deleted', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN OLD;
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF TG_OP = 'UPDATE' THEN
        IF OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed') THEN
            RAISE EXCEPTION 'procedure % is %, so its assets cannot change', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.status_id IS DISTINCT FROM OLD.status_id THEN
            RETURN NEW;
        END IF;
        IF OLD.asset_id IS NOT NULL AND (NEW.asset_namespace_id, NEW.asset_id) IS DISTINCT FROM (OLD.asset_namespace_id, OLD.asset_id) AND (
            EXISTS (SELECT 1 FROM public.procedure_assets inheriting WHERE (inheriting.parent_procedure_asset_namespace_id, inheriting.parent_procedure_asset_id, inheriting.organization_namespace_id, inheriting.organization_id) = (OLD.namespace_id, OLD.id, OLD.organization_namespace_id, OLD.organization_id))
            OR EXISTS (SELECT 1 FROM public.procedure_asset_outcomes outcome WHERE (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id, outcome.organization_namespace_id, outcome.organization_id) = (OLD.namespace_id, OLD.id, OLD.organization_namespace_id, OLD.organization_id))
        ) THEN
            RAISE EXCEPTION 'binding % is inherited by a step, so its asset cannot change', OLD.id
                USING ERRCODE = 'check_violation';
        END IF;
    ELSIF NEW.status_id IN ('completed', 'aborted', 'skipped', 'failed') THEN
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
        SELECT binding.parent_slot_namespace_id, binding.parent_slot_id, step.flow_slot_namespace_id, step.flow_slot_id,
                child.step_namespace_id, child.step_id, child.iteration, child.status_id
            INTO bound_parent_slot_namespace_id, bound_parent_slot, flow_slot_namespace_id, flow_slot,
                run_step_namespace_id, run_step_id, run_iteration, run_status
            FROM public.procedures child
            JOIN public.procedure_template_slot_bindings binding
                ON (binding.step_namespace_id, binding.step_id) = (child.step_namespace_id, child.step_id) AND (binding.child_slot_namespace_id, binding.child_slot_id) = (NEW.slot_namespace_id, NEW.slot_id)
                    AND (binding.parent_template_namespace_id, binding.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
                    AND (binding.child_template_namespace_id, binding.child_template_id) = (child.procedure_template_namespace_id, child.procedure_template_id)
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
    ) THEN
        RAISE EXCEPTION 'procedure % must bind the asset its parent binds to slot %', NEW.procedure_id, NEW.slot_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF TG_OP = 'INSERT' AND (bound_parent_slot_namespace_id, bound_parent_slot) = (flow_slot_namespace_id, flow_slot) THEN
        IF EXISTS (
            SELECT 1 FROM public.procedure_assets other
            JOIN public.procedures other_run ON (other_run.namespace_id, other_run.id, other_run.organization_namespace_id, other_run.organization_id) = (other.procedure_namespace_id, other.procedure_id, other.organization_namespace_id, other.organization_id)
            WHERE (other.parent_procedure_asset_namespace_id, other.parent_procedure_asset_id, other.organization_namespace_id, other.organization_id) = (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id, NEW.organization_namespace_id, NEW.organization_id)
              AND (other_run.namespace_id, other_run.id) <> (NEW.procedure_namespace_id, NEW.procedure_id)
              AND (other_run.parent_procedure_namespace_id, other_run.parent_procedure_id, other_run.organization_namespace_id, other_run.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
              AND (other_run.step_namespace_id, other_run.step_id) = (run_step_namespace_id, run_step_id)
              AND other_run.iteration = run_iteration AND other_run.status_id <> 'aborted'
        ) THEN
            RAISE EXCEPTION 'binding % already flows through step % at iteration %', NEW.parent_procedure_asset_id, run_step_id, run_iteration
                USING ERRCODE = 'check_violation';
        END IF;
        IF run_status = 'in_progress' THEN
            PERFORM public.require_flow_ready(NEW.procedure_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, run_step_namespace_id, run_step_id,
                NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id, run_iteration, TRUE);
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_asset() FROM PUBLIC;
-- Rejects a binding added or removed where its procedure, slot or parent binding does not allow it.
CREATE TRIGGER procedure_assets_guard AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_asset();
-- Rejects a changed binding its procedure, slot or parent binding does not allow.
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

-- Fills a model-only binding's parent binding and inheriting bindings that
-- still name no asset with the asset it now names, so a parent or a step run
-- may fill a model-only binding they share. The `procedure_assets_fill`
-- trigger sorts before `procedure_assets_guard_update`, so every relative
-- names the asset by the time the guard compares a binding with its parent.
CREATE FUNCTION fill_procedure_asset() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.procedure_assets SET asset_namespace_id = NEW.asset_namespace_id, asset_id = NEW.asset_id,
            asset_organization_namespace_id = NEW.asset_organization_namespace_id, asset_organization_id = NEW.asset_organization_id
        WHERE (namespace_id, id) = (NEW.parent_procedure_asset_namespace_id, NEW.parent_procedure_asset_id) AND asset_id IS NULL;
    UPDATE public.procedure_assets SET asset_namespace_id = NEW.asset_namespace_id, asset_id = NEW.asset_id,
            asset_organization_namespace_id = NEW.asset_organization_namespace_id, asset_organization_id = NEW.asset_organization_id
        WHERE (parent_procedure_asset_namespace_id, parent_procedure_asset_id) = (NEW.namespace_id, NEW.id) AND asset_id IS NULL;
    RETURN NULL;
END;
$$;
GRANT UPDATE (asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id) ON procedure_assets TO aps_writer;
ALTER FUNCTION fill_procedure_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION fill_procedure_asset() FROM PUBLIC;
-- Names the asset on the relatives of a binding that still name none.
CREATE TRIGGER procedure_assets_fill AFTER UPDATE OF asset_namespace_id, asset_id ON procedure_assets
    FOR EACH ROW WHEN (OLD.asset_id IS NULL AND NEW.asset_id IS NOT NULL) EXECUTE FUNCTION fill_procedure_asset();

-- One row per binding naming an asset, kept equal to the binding and its
-- procedure by trusted triggers, so an asset's readers check its lifetime
-- without reading the procedures that used it.
CREATE TABLE asset_uses (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Binding naming the asset.
    id UUID NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the procedure.
    organization_id UUID NOT NULL,
    -- Namespace of `asset_id`.
    asset_namespace_id UUID NOT NULL,
    -- Asset the binding names.
    asset_id UUID NOT NULL,
    -- Namespace of `procedure_id`.
    procedure_namespace_id UUID NOT NULL,
    -- Procedure binding the asset.
    procedure_id UUID NOT NULL,
    -- Namespace and identifier pairs from the root down, each followed by `/`.
    lineage TEXT NOT NULL CHECK (lineage <> '' AND length(lineage) <= 4096),
    -- Whether the binding produces the asset.
    produces BOOLEAN NOT NULL,
    -- Whether the binding consumes the asset.
    consumes BOOLEAN NOT NULL,
    -- Status of the procedure.
    status_id TEXT NOT NULL,
    -- When the procedure started.
    started_at TIMESTAMPTZ,
    -- When the procedure ended.
    ended_at TIMESTAMPTZ,
    FOREIGN KEY (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, status_id)
        REFERENCES procedure_assets (namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, procedure_namespace_id, procedure_id, status_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id)
);
-- Supports lookups by `asset_id` and the foreign key check from `assets`.
CREATE INDEX ON asset_uses (asset_namespace_id, asset_id);
-- Supports lookups by `procedure_id`.
CREATE INDEX ON asset_uses (procedure_namespace_id, procedure_id);
-- Supports lookups by `status_id`.
CREATE INDEX ON asset_uses (status_id);
INSERT INTO table_names (id) VALUES ('asset_uses');
REVOKE ALL ON asset_uses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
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

-- Production and consumption facts visible to the asset's readers.
CREATE TABLE asset_lifecycle_facts (
    -- Namespace of `asset_id`.
    asset_namespace_id UUID NOT NULL,
    -- Asset produced or consumed.
    asset_id UUID NOT NULL,
    -- Namespace of `asset_organization_id`.
    asset_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `asset_id`.
    asset_organization_id UUID NOT NULL,
    -- `true` for production, `false` for consumption.
    produces BOOLEAN NOT NULL,
    PRIMARY KEY (asset_namespace_id, asset_id, produces),
    FOREIGN KEY (asset_namespace_id, asset_id, asset_organization_namespace_id, asset_organization_id) REFERENCES assets (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE
);
INSERT INTO table_names (id) VALUES ('asset_lifecycle_facts');
REVOKE ALL ON asset_lifecycle_facts FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT, INSERT, DELETE ON asset_lifecycle_facts TO aps_writer;
GRANT SELECT ON asset_lifecycle_facts TO authenticated, bot_installation, delegated;
ALTER TABLE asset_lifecycle_facts ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_lifecycle_facts FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_lifecycle_facts_select ON asset_lifecycle_facts FOR SELECT TO authenticated, bot_installation, delegated
    USING (((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));

-- Keeps `asset_lifecycle_facts` equal to what the top-level bindings of procedures neither aborted nor skipped produce and consume, after locking each asset written.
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
-- Records the production and consumption a new binding declares and removes those of a deleted one.
CREATE TRIGGER procedure_assets_lifecycle AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION record_asset_lifecycle_facts();
-- Rewrites the production and consumption of a binding whose role, status, asset or parent changed.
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
-- Records the use of a new binding.
CREATE TRIGGER procedure_assets_use AFTER INSERT ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION record_asset_use();
-- Rewrites the use of a binding whose asset changed.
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
-- Copies a procedure's changed status and times into the uses of its bindings.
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

-- Rechecks at commit the life of the asset a written use names, after locking it.
CREATE FUNCTION check_asset_use_lifetime() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_ledger_asset(NEW.asset_namespace_id, NEW.asset_id);
    PERFORM public.require_asset_lifetime(NEW.asset_namespace_id, NEW.asset_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_asset_use_lifetime() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_asset_use_lifetime() FROM PUBLIC;
-- Rejects at commit a written use that falls outside the life of its asset.
CREATE CONSTRAINT TRIGGER asset_uses_lifetime AFTER INSERT OR UPDATE ON asset_uses
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_asset_use_lifetime();

-- Guards a typed procedure subtype, which carries a copy of `status_id` held
-- equal to its procedure by a deferred `FOREIGN KEY (namespace_id, id, ..., status_id)
-- REFERENCES procedures (...)`, and keeps its table on the path of the
-- procedure's `table_name_id`.
CREATE FUNCTION guard_procedure_subtype() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed')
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
    IF (TG_OP = 'INSERT' AND NEW.status_id IN ('completed', 'aborted', 'skipped', 'failed'))
        OR (TG_OP = 'UPDATE' AND OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed')) THEN
        RAISE EXCEPTION 'procedure % is %, so it cannot change', NEW.id, NEW.status_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_subtype() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_subtype() FROM PUBLIC;

-- The value a run is instructed to use for a parameter, as `number_value`,
-- `text_value` and `boolean_value`, taken from its parent's step parameter,
-- else from the template default.
CREATE FUNCTION instructed_parameter_value(checked_procedure_namespace_id UUID, checked_procedure_id UUID, checked_parameter_namespace_id UUID, checked_parameter_id UUID,
    OUT number_value DOUBLE PRECISION, OUT text_value TEXT, OUT boolean_value BOOLEAN)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT coalesce(fixed.number_value, parameter.default_number), coalesce(fixed.text_value, parameter.default_text), coalesce(fixed.boolean_value, parameter.default_boolean)
    FROM public.procedures run
    JOIN public.procedure_template_parameters parameter
        ON (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
    LEFT JOIN public.procedure_template_step_parameters fixed
        ON (fixed.step_namespace_id, fixed.step_id, fixed.parent_template_namespace_id, fixed.parent_template_id) = (run.step_namespace_id, run.step_id, run.parent_template_namespace_id, run.parent_template_id)
        AND (fixed.parameter_namespace_id, fixed.parameter_id) = (parameter.namespace_id, parameter.id)
    WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id)
      AND (parameter.namespace_id, parameter.id) = (checked_parameter_namespace_id, checked_parameter_id)
$$;
ALTER FUNCTION instructed_parameter_value(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION instructed_parameter_value(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Rejects recording a parameter value on a closed procedure, except a value
-- of a parameter fillable after close on a completed one, and a recorded
-- value naming another instructed value than its run's.
CREATE FUNCTION guard_procedure_parameter_value() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    instructed RECORD;
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.lock_procedure(OLD.organization_namespace_id, OLD.organization_id, OLD.procedure_namespace_id, OLD.procedure_id);
        IF OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed')
            AND EXISTS (SELECT 1 FROM public.procedures procedure WHERE (procedure.namespace_id, procedure.id, procedure.organization_namespace_id, procedure.organization_id) = (OLD.procedure_namespace_id, OLD.procedure_id, OLD.organization_namespace_id, OLD.organization_id)) THEN
            RAISE EXCEPTION 'procedure % is %, so its parameter values cannot change', OLD.procedure_id, OLD.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN OLD;
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF ((TG_OP = 'INSERT' AND NEW.status_id IN ('completed', 'aborted', 'skipped', 'failed'))
        OR (TG_OP = 'UPDATE' AND OLD.status_id IN ('completed', 'aborted', 'skipped', 'failed')))
        AND NOT (NEW.status_id = 'completed' AND (TG_OP = 'INSERT' OR OLD.status_id = 'completed') AND EXISTS (
            SELECT 1 FROM public.procedure_template_parameters parameter
            WHERE (parameter.namespace_id, parameter.id) = (NEW.parameter_namespace_id, NEW.parameter_id) AND parameter.fillable_after_close
        )) THEN
        RAISE EXCEPTION 'procedure % is %, so its parameter values cannot change', NEW.procedure_id, NEW.status_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF TG_OP = 'INSERT' THEN
        SELECT * INTO instructed FROM public.instructed_parameter_value(NEW.procedure_namespace_id, NEW.procedure_id, NEW.parameter_namespace_id, NEW.parameter_id);
        IF (NEW.instructed_number_value, NEW.instructed_text_value, NEW.instructed_boolean_value)
            IS DISTINCT FROM (instructed.number_value, instructed.text_value, instructed.boolean_value) THEN
            RAISE EXCEPTION 'procedure % records parameter % with an instructed value other than its step or template sets', NEW.procedure_id, NEW.parameter_id
                USING ERRCODE = 'check_violation';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_parameter_value() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_parameter_value() FROM PUBLIC;
-- Rejects a parameter value added or removed where its procedure or parameter does not allow it.
CREATE TRIGGER procedure_parameter_values_guard AFTER INSERT OR DELETE ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_parameter_value();
-- Rejects a changed parameter value its procedure or parameter does not allow.
CREATE TRIGGER procedure_parameter_values_guard_update AFTER UPDATE OF procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, status_id, value_kind_id, number_value, text_value, boolean_value, deviation_reason ON procedure_parameter_values
    FOR EACH ROW WHEN ((OLD.procedure_namespace_id, OLD.procedure_id) IS DISTINCT FROM (NEW.procedure_namespace_id, NEW.procedure_id)
        OR (OLD.parameter_namespace_id, OLD.parameter_id) IS DISTINCT FROM (NEW.parameter_namespace_id, NEW.parameter_id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.number_value IS DISTINCT FROM NEW.number_value
        OR OLD.text_value IS DISTINCT FROM NEW.text_value
        OR OLD.boolean_value IS DISTINCT FROM NEW.boolean_value
        OR OLD.deviation_reason IS DISTINCT FROM NEW.deviation_reason) EXECUTE FUNCTION guard_procedure_parameter_value();

-- Lists the parameters a run recorded outside their range, a number beyond
-- its tolerance of the instructed value, and a text or boolean other than
-- the instructed one.
CREATE FUNCTION procedure_parameter_deviations(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS SETOF TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT parameter.name
    FROM public.procedure_parameter_values recorded
    JOIN public.procedure_template_parameters parameter ON (parameter.namespace_id, parameter.id) = (recorded.parameter_namespace_id, recorded.parameter_id)
    WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (checked_procedure_namespace_id, checked_procedure_id)
      AND (recorded.number_value < parameter.minimum_number OR recorded.number_value > parameter.maximum_number
        OR abs(recorded.number_value - recorded.instructed_number_value) > abs(recorded.instructed_number_value) * coalesce(parameter.tolerance_percentage, 0.0) / 100.0
        OR recorded.text_value <> recorded.instructed_text_value
        OR recorded.boolean_value <> recorded.instructed_boolean_value)
$$;
ALTER FUNCTION procedure_parameter_deviations(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_parameter_deviations(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION procedure_parameter_deviations(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Lists the slots of a completed run keeping fewer assets than their
-- minimum once the assets its outcomes failed are taken out, with whether
-- the shortfall fails the run.
CREATE FUNCTION procedure_shortfalls(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS TABLE (slot_id UUID, fails BOOLEAN)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT slot.id, slot.shortfall_fails
    FROM public.procedures run
    JOIN public.procedure_template_slots slot ON (slot.procedure_template_namespace_id, slot.procedure_template_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
    WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id) AND run.status_id = 'completed'
      AND slot.minimum_count::bigint > (
          SELECT count(*) FROM public.procedure_assets binding
          WHERE (binding.procedure_namespace_id, binding.procedure_id) = (run.namespace_id, run.id) AND (binding.slot_namespace_id, binding.slot_id) = (slot.namespace_id, slot.id)
            AND NOT EXISTS (
                SELECT 1 FROM public.procedure_asset_outcomes outcome
                WHERE (outcome.run_namespace_id, outcome.run_id) = (run.namespace_id, run.id)
                  AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (binding.parent_procedure_asset_namespace_id, binding.parent_procedure_asset_id)
                  AND outcome.outcome_id = 'failed'
            )
      )
$$;
ALTER FUNCTION procedure_shortfalls(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_shortfalls(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION procedure_shortfalls(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Rejects a completed run whose shortfall fails it, one recording a value
-- outside a strict range without the reading's reason, and one with
-- deviations but without a note.
CREATE FUNCTION require_deviations_noted(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    failing_slot_id UUID;
    unexplained_parameter_id UUID;
BEGIN
    SELECT shortfall.slot_id INTO failing_slot_id FROM public.procedure_shortfalls(checked_procedure_namespace_id, checked_procedure_id) shortfall
    WHERE shortfall.fails ORDER BY shortfall.slot_id LIMIT 1;
    IF failing_slot_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % keeps fewer assets than slot % requires, so it fails', checked_procedure_id, failing_slot_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT recorded.parameter_id INTO unexplained_parameter_id
    FROM public.procedures run
    JOIN public.procedure_parameter_values recorded
        ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.organization_namespace_id, recorded.organization_id) = (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id)
    JOIN public.procedure_template_parameters parameter ON (parameter.namespace_id, parameter.id) = (recorded.parameter_namespace_id, recorded.parameter_id)
    WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id) AND run.status_id = 'completed'
      AND parameter.range_enforcement_id = 'strict' AND recorded.deviation_reason IS NULL
      AND (recorded.number_value < parameter.minimum_number OR recorded.number_value > parameter.maximum_number)
    ORDER BY recorded.parameter_namespace_id, recorded.parameter_id LIMIT 1;
    IF unexplained_parameter_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % records parameter % outside its strict range without a reason', checked_procedure_id, unexplained_parameter_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedures run WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id) AND run.status_id = 'completed'
          AND (run.note IS NULL OR btrim(run.note) = '')
          AND (EXISTS (SELECT 1 FROM public.procedure_parameter_deviations(run.namespace_id, run.id))
            OR EXISTS (SELECT 1 FROM public.procedure_shortfalls(run.namespace_id, run.id)))
    ) THEN
        RAISE EXCEPTION 'procedure % requires a note for its deviations', checked_procedure_id USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_deviations_noted(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_deviations_noted(UUID, UUID) FROM PUBLIC;

-- Checks the deviations of a run when it is written.
CREATE FUNCTION check_run_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_deviations_noted(NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_run_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_run_deviations() FROM PUBLIC;
-- Rejects at commit a completed run whose deviations go unexplained.
CREATE CONSTRAINT TRIGGER procedures_deviations AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id, iteration, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_run_deviations();

-- Checks the deviations of a completed run whose late value changed.
CREATE FUNCTION check_parameter_value_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_deviations_noted(NEW.procedure_namespace_id, NEW.procedure_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_parameter_value_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_parameter_value_deviations() FROM PUBLIC;
-- Rechecks at commit the deviations of the completed run whose value changed.
CREATE CONSTRAINT TRIGGER procedure_parameter_values_deviations AFTER INSERT OR UPDATE OF number_value, text_value, boolean_value, deviation_reason ON procedure_parameter_values
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.status_id = 'completed') EXECUTE FUNCTION check_parameter_value_deviations();

-- Rejects an outcome under a parent that is not in progress, for a binding
-- that does not flow through the step, `again` or `done` on a step that
-- does not repeat, and a decision by a run that did not take the binding at
-- that iteration or did not complete. An asset fails outside a run only at
-- its current iteration of a step it reached, where no run holds it.
CREATE FUNCTION guard_procedure_asset_outcome() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
    deciding_step public.procedure_template_steps;
    deciding_run public.procedures;
    current_iteration BIGINT;
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    SELECT parent.status_id INTO parent_status FROM public.procedures parent
    WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id);
    IF parent_status IS DISTINCT FROM 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so the outcomes of its assets cannot change', NEW.parent_procedure_id, parent_status
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT * INTO deciding_step FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_assets flowing
        WHERE (flowing.namespace_id, flowing.id) = (NEW.flowing_binding_namespace_id, NEW.flowing_binding_id)
          AND (flowing.procedure_namespace_id, flowing.procedure_id, flowing.organization_namespace_id, flowing.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
          AND (flowing.slot_namespace_id, flowing.slot_id) = (deciding_step.flow_slot_namespace_id, deciding_step.flow_slot_id)
    ) THEN
        RAISE EXCEPTION 'binding % does not flow through step %', NEW.flowing_binding_id, NEW.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.outcome_id <> 'failed' AND NOT deciding_step.repeated THEN
        RAISE EXCEPTION 'step % is not repeated, so it decides no asset again or done', NEW.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.run_id IS NOT NULL THEN
        SELECT * INTO deciding_run FROM public.procedures run WHERE (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id) = (NEW.run_namespace_id, NEW.run_id, NEW.organization_namespace_id, NEW.organization_id);
        IF (deciding_run.step_namespace_id, deciding_run.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
            OR deciding_run.iteration IS DISTINCT FROM NEW.iteration
            OR NOT EXISTS (
                SELECT 1 FROM public.procedure_assets child
                WHERE (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id) = (NEW.run_namespace_id, NEW.run_id, NEW.organization_namespace_id, NEW.organization_id)
                  AND (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id) = (NEW.flowing_binding_namespace_id, NEW.flowing_binding_id)
            ) THEN
            RAISE EXCEPTION 'procedure % does not take binding % at iteration % of step %', NEW.run_id, NEW.flowing_binding_id, NEW.iteration, NEW.step_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF deciding_run.status_id <> 'completed' THEN
            RAISE EXCEPTION 'procedure % is %, and only a completed run decides its assets', NEW.run_id, deciding_run.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.proposed_outcome_id IS NOT NULL AND NEW.proposed_outcome_id <> NEW.outcome_id
            AND NOT deciding_step.decision_overridable AND deciding_run.performed_by_installation_id IS NOT NULL THEN
            RAISE EXCEPTION 'procedure % decides binding % otherwise than its step''s expression proposes, which the step does not allow', NEW.run_id, NEW.flowing_binding_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN NEW;
    END IF;
    IF public.binding_failed_through(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
        NEW.flowing_binding_namespace_id, NEW.flowing_binding_id) THEN
        RAISE EXCEPTION 'binding % failed and leaves the flow of procedure %', NEW.flowing_binding_id, NEW.parent_procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF public.binding_closed_at(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
        NEW.flowing_binding_namespace_id, NEW.flowing_binding_id) THEN
        RAISE EXCEPTION 'binding % is closed at step %, so it cannot fail there', NEW.flowing_binding_id, NEW.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_assets child ON (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id) = (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id)
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.organization_namespace_id, run.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
          AND (run.step_namespace_id, run.step_id) = (NEW.step_namespace_id, NEW.step_id) AND run.status_id IN ('planned', 'in_progress')
          AND (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id) = (NEW.flowing_binding_namespace_id, NEW.flowing_binding_id)
    ) THEN
        RAISE EXCEPTION 'binding % is in an open run of step %, so it fails when the run completes', NEW.flowing_binding_id, NEW.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT 1 + coalesce(max(outcome.iteration), 0) INTO current_iteration FROM public.procedure_asset_outcomes outcome
    WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.organization_namespace_id, outcome.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id)
      AND (outcome.step_namespace_id, outcome.step_id) = (NEW.step_namespace_id, NEW.step_id)
      AND (outcome.flowing_binding_namespace_id, outcome.flowing_binding_id) = (NEW.flowing_binding_namespace_id, NEW.flowing_binding_id)
      AND outcome.outcome_id = 'again';
    IF public.flow_refusal(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
        NEW.flowing_binding_namespace_id, NEW.flowing_binding_id, current_iteration, FALSE) IS NOT NULL THEN
        RAISE EXCEPTION 'binding % has not reached step %, so it cannot fail there', NEW.flowing_binding_id, NEW.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.iteration <> current_iteration THEN
        RAISE EXCEPTION 'binding % is at iteration % of step %, not %', NEW.flowing_binding_id, current_iteration, NEW.step_id, NEW.iteration
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_asset_outcome() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_asset_outcome() FROM PUBLIC;
-- Rejects an outcome its parent, step, binding or deciding run does not allow.
CREATE TRIGGER procedure_asset_outcomes_guard BEFORE INSERT ON procedure_asset_outcomes
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_asset_outcome();

-- Checks the deviations of the run an outcome decides.
CREATE FUNCTION check_outcome_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_deviations_noted(NEW.run_namespace_id, NEW.run_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_outcome_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_outcome_deviations() FROM PUBLIC;
-- Rejects at commit an outcome whose run leaves deviations unexplained.
CREATE CONSTRAINT TRIGGER procedure_asset_outcomes_deviations AFTER INSERT ON procedure_asset_outcomes
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.run_id IS NOT NULL) EXECUTE FUNCTION check_outcome_deviations();

-- Reads the latest completed source run for the decision's flowing binding.
CREATE FUNCTION stored_decision_reading(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID, checked_iteration BIGINT, checked_variable_namespace_id UUID, checked_variable_id UUID)
RETURNS TABLE (number_value DOUBLE PRECISION, text_value TEXT, boolean_value BOOLEAN)
LANGUAGE plpgsql STABLE SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    variable public.procedure_template_decision_variables;
    source_run RECORD;
    source_asset RECORD;
    reading_table TEXT;
    reading_column TEXT;
    reading_namespace_id UUID;
    reading_id UUID;
    model_table public.table_kind;
BEGIN
    SELECT declared.* INTO variable FROM public.procedure_template_decision_variables declared
    WHERE (declared.namespace_id, declared.id) = (checked_variable_namespace_id, checked_variable_id)
      AND (declared.step_namespace_id, declared.step_id) = (checked_step_namespace_id, checked_step_id);
    IF NOT FOUND THEN
        RETURN;
    END IF;
    SELECT run.namespace_id, run.id, run.procedure_template_namespace_id, run.procedure_template_id INTO source_run
    FROM public.procedures run
    JOIN public.procedure_template_steps source ON (source.namespace_id, source.id) = (variable.source_step_namespace_id, variable.source_step_id)
    WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
      AND (run.step_namespace_id, run.step_id) = (source.namespace_id, source.id) AND run.status_id = 'completed'
      AND ((source.namespace_id, source.id) <> (checked_step_namespace_id, checked_step_id) OR run.iteration = checked_iteration)
      AND (source.flow_slot_id IS NULL OR EXISTS (
          SELECT 1 FROM public.procedure_assets child
          WHERE (child.procedure_namespace_id, child.procedure_id) = (run.namespace_id, run.id)
            AND (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id) = (checked_flowing_namespace_id, checked_flowing_id)))
    ORDER BY run.iteration DESC, run.ended_at DESC
    LIMIT 1;
    IF NOT FOUND OR (source_run.procedure_template_namespace_id, source_run.procedure_template_id)
        IS DISTINCT FROM (variable.source_template_namespace_id, variable.source_template_id) THEN
        RETURN;
    END IF;
    IF variable.parameter_id IS NOT NULL THEN
        RETURN QUERY SELECT reading.number_value, reading.text_value, reading.boolean_value
        FROM public.procedure_parameter_values reading
        WHERE (reading.procedure_namespace_id, reading.procedure_id) = (source_run.namespace_id, source_run.id)
          AND (reading.parameter_namespace_id, reading.parameter_id) = (variable.parameter_namespace_id, variable.parameter_id);
        RETURN;
    END IF;
    IF variable.reading_column_name IS NOT NULL THEN
        SELECT template.table_name_id INTO model_table FROM public.procedure_templates template
        WHERE (template.namespace_id, template.id) = (variable.source_template_namespace_id, variable.source_template_id);
        reading_namespace_id := source_run.namespace_id;
        reading_id := source_run.id;
        reading_column := variable.reading_column_name;
    ELSE
        SELECT child.asset_namespace_id, child.asset_id, model.table_name_id INTO source_asset
        FROM public.procedure_assets child
        JOIN public.procedure_template_slots slot ON (slot.namespace_id, slot.id) = (child.slot_namespace_id, child.slot_id)
        JOIN public.asset_models model ON (model.namespace_id, model.id) = (slot.asset_model_namespace_id, slot.asset_model_id)
        WHERE (child.procedure_namespace_id, child.procedure_id) = (source_run.namespace_id, source_run.id)
          AND (child.slot_namespace_id, child.slot_id) = (variable.source_slot_namespace_id, variable.source_slot_id)
          AND (slot.maximum_count = 1 OR (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id)
            = (checked_flowing_namespace_id, checked_flowing_id));
        IF NOT FOUND THEN
            RETURN;
        END IF;
        model_table := source_asset.table_name_id;
        reading_namespace_id := source_asset.asset_namespace_id;
        reading_id := source_asset.asset_id;
        reading_column := variable.asset_column_name;
    END IF;
    SELECT reading.table_name INTO reading_table
    FROM public.decision_reading_column(model_table, reading_column, variable.reading_column_name IS NOT NULL) reading
    WHERE reading.value_kind_id = variable.value_kind_id AND reading.required;
    IF NOT FOUND THEN
        RETURN;
    END IF;
    RETURN QUERY EXECUTE format('SELECT %s, %s, %s FROM public.%I WHERE namespace_id = $1 AND id = $2',
        CASE WHEN variable.value_kind_id = 'number' THEN format('%I::double precision', reading_column) ELSE 'NULL::double precision' END,
        CASE WHEN variable.value_kind_id = 'text' THEN format('%I::text', reading_column) ELSE 'NULL::text' END,
        CASE WHEN variable.value_kind_id = 'boolean' THEN format('%I::boolean', reading_column) ELSE 'NULL::boolean' END,
        reading_table) USING reading_namespace_id, reading_id;
END;
$$;
ALTER FUNCTION stored_decision_reading(UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION stored_decision_reading(UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION stored_decision_reading(UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, UUID, UUID) TO authenticated, bot_installation, delegated;

-- Rejects a decision input under a parent that is not in progress, and one
-- differing from the reading it names.
CREATE FUNCTION check_procedure_asset_outcome_input() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedures parent
        WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id) AND parent.status_id = 'in_progress'
    ) THEN
        RAISE EXCEPTION 'procedure % is not in progress, so the outcomes of its assets cannot change', NEW.parent_procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.stored_decision_reading(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
            NEW.flowing_binding_namespace_id, NEW.flowing_binding_id, NEW.iteration, NEW.variable_namespace_id, NEW.variable_id) reading
        WHERE (reading.number_value, reading.text_value, reading.boolean_value) IS NOT DISTINCT FROM (NEW.number_value, NEW.text_value, NEW.boolean_value)
    ) THEN
        RAISE EXCEPTION 'decision input % of binding % differs from the stored reading', NEW.variable_id, NEW.flowing_binding_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_procedure_asset_outcome_input() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_procedure_asset_outcome_input() FROM PUBLIC;
-- Rejects a decision input under a closed parent or differing from its reading.
CREATE TRIGGER procedure_asset_outcome_inputs_check AFTER INSERT ON procedure_asset_outcome_inputs
    FOR EACH ROW EXECUTE FUNCTION check_procedure_asset_outcome_input();

-- Lists the decision inputs under a parent run that differ from the reading
-- stored now, each a reading corrected after a decision read it.
CREATE FUNCTION procedure_outcome_mismatches(checked_parent_namespace_id UUID, checked_parent_id UUID)
RETURNS TABLE (step_id UUID, flowing_binding_id UUID, iteration BIGINT, variable_id UUID)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT recorded.step_id, recorded.flowing_binding_id, recorded.iteration, recorded.variable_id
    FROM public.procedure_asset_outcome_inputs recorded
    WHERE (recorded.parent_procedure_namespace_id, recorded.parent_procedure_id) = (checked_parent_namespace_id, checked_parent_id)
      AND NOT EXISTS (
          SELECT 1 FROM public.stored_decision_reading(recorded.parent_procedure_namespace_id, recorded.parent_procedure_id, recorded.step_namespace_id, recorded.step_id,
              recorded.flowing_binding_namespace_id, recorded.flowing_binding_id, recorded.iteration, recorded.variable_namespace_id, recorded.variable_id) reading
          WHERE (reading.number_value, reading.text_value, reading.boolean_value) IS NOT DISTINCT FROM (recorded.number_value, recorded.text_value, recorded.boolean_value)
      )
$$;
ALTER FUNCTION procedure_outcome_mismatches(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_outcome_mismatches(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION procedure_outcome_mismatches(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Rejects a choice under a parent that is not in progress, by a run of
-- another step, on a step with a single alternative, for a binding the run
-- does not take through the step's flow slot, and an override on a step
-- that does not allow one when an installation performs the run.
CREATE FUNCTION guard_procedure_asset_choice() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
    choosing_step public.procedure_template_steps;
    choosing_run public.procedures;
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    SELECT parent.status_id INTO parent_status FROM public.procedures parent
    WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id);
    IF parent_status IS DISTINCT FROM 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so the choices of its steps cannot change', NEW.parent_procedure_id, parent_status
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT * INTO choosing_run FROM public.procedures run WHERE (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id) = (NEW.run_namespace_id, NEW.run_id, NEW.organization_namespace_id, NEW.organization_id);
    IF (choosing_run.step_namespace_id, choosing_run.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id) THEN
        RAISE EXCEPTION 'procedure % does not perform step %', NEW.run_id, NEW.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF (SELECT count(*) FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.step_namespace_id, alternative.step_id) = (NEW.step_namespace_id, NEW.step_id)) < 2 THEN
        RAISE EXCEPTION 'step % has a single alternative, so its runs choose none', NEW.step_id USING ERRCODE = 'check_violation';
    END IF;
    SELECT * INTO choosing_step FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_assets child
        JOIN public.procedure_assets flowing ON (flowing.namespace_id, flowing.id, flowing.organization_namespace_id, flowing.organization_id) = (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id, child.organization_namespace_id, child.organization_id)
        WHERE (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id) = (NEW.run_namespace_id, NEW.run_id, NEW.organization_namespace_id, NEW.organization_id)
          AND child.parent_procedure_asset_id IS NOT NULL
          AND (flowing.namespace_id, flowing.id) = (NEW.flowing_binding_namespace_id, NEW.flowing_binding_id)
          AND (flowing.slot_namespace_id, flowing.slot_id) = (choosing_step.flow_slot_namespace_id, choosing_step.flow_slot_id)
    ) THEN
        RAISE EXCEPTION 'procedure % does not take binding % through step %', NEW.run_id, NEW.flowing_binding_id, NEW.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF (NEW.proposed_template_namespace_id, NEW.proposed_template_id) <> (NEW.chosen_template_namespace_id, NEW.chosen_template_id)
        AND NOT choosing_step.decision_overridable AND choosing_run.performed_by_installation_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % takes another alternative for binding % than its step''s expressions propose, which the step does not allow', NEW.run_id, NEW.flowing_binding_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_asset_choice() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_asset_choice() FROM PUBLIC;
-- Rejects a choice its parent, run, step or binding does not allow.
CREATE TRIGGER procedure_asset_choices_guard BEFORE INSERT ON procedure_asset_choices
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_asset_choice();

-- Rejects a binding a run of an alternative step takes through the step's
-- flow slot without a choice for it. A skipped run chose nothing.
CREATE FUNCTION require_procedure_asset_choice() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_assets child
        JOIN public.procedures run ON (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id) = (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id)
        JOIN public.procedure_assets flowing ON (flowing.namespace_id, flowing.id, flowing.organization_namespace_id, flowing.organization_id) = (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id, child.organization_namespace_id, child.organization_id)
        WHERE (child.namespace_id, child.id, child.organization_namespace_id, child.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id) AND run.status_id <> 'skipped'
          AND child.parent_procedure_asset_id IS NOT NULL
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_steps step
              WHERE (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
                AND (step.flow_slot_namespace_id, step.flow_slot_id) = (flowing.slot_namespace_id, flowing.slot_id)
          )
          AND (SELECT count(*) FROM public.procedure_template_step_alternatives alternative
              WHERE (alternative.step_namespace_id, alternative.step_id) = (run.step_namespace_id, run.step_id)) > 1
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_asset_choices choice
              WHERE (choice.run_namespace_id, choice.run_id, choice.organization_namespace_id, choice.organization_id) = (run.namespace_id, run.id, NEW.organization_namespace_id, NEW.organization_id)
                AND (choice.flowing_binding_namespace_id, choice.flowing_binding_id) = (flowing.namespace_id, flowing.id)
          )
    ) THEN
        RAISE EXCEPTION 'procedure % takes binding % through an alternative step without recording its choice', NEW.procedure_id, NEW.parent_procedure_asset_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_procedure_asset_choice() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_procedure_asset_choice() FROM PUBLIC;
-- Rejects at commit a binding taken through an alternative step without its choice.
CREATE CONSTRAINT TRIGGER procedure_assets_choice AFTER INSERT ON procedure_assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.parent_procedure_asset_id IS NOT NULL) EXECUTE FUNCTION require_procedure_asset_choice();

-- Rejects a choice input under a parent that is not in progress, and one
-- differing from the reading it names at the run's iteration.
CREATE FUNCTION check_procedure_asset_choice_input() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    choosing_run public.procedures;
BEGIN
    SELECT * INTO choosing_run FROM public.procedures run WHERE (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id) = (NEW.run_namespace_id, NEW.run_id, NEW.organization_namespace_id, NEW.organization_id);
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, choosing_run.parent_procedure_namespace_id, choosing_run.parent_procedure_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedures parent
        WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (choosing_run.parent_procedure_namespace_id, choosing_run.parent_procedure_id, NEW.organization_namespace_id, NEW.organization_id) AND parent.status_id = 'in_progress'
    ) THEN
        RAISE EXCEPTION 'procedure % is not in progress, so the choices of its steps cannot change', choosing_run.parent_procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.stored_decision_reading(choosing_run.parent_procedure_namespace_id, choosing_run.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
            NEW.flowing_binding_namespace_id, NEW.flowing_binding_id, choosing_run.iteration, NEW.variable_namespace_id, NEW.variable_id) reading
        WHERE (reading.number_value, reading.text_value, reading.boolean_value) IS NOT DISTINCT FROM (NEW.number_value, NEW.text_value, NEW.boolean_value)
    ) THEN
        RAISE EXCEPTION 'choice input % of binding % differs from the stored reading', NEW.variable_id, NEW.flowing_binding_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_procedure_asset_choice_input() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_procedure_asset_choice_input() FROM PUBLIC;
-- Rejects a choice input under a closed parent or differing from its reading.
CREATE TRIGGER procedure_asset_choice_inputs_check AFTER INSERT ON procedure_asset_choice_inputs
    FOR EACH ROW EXECUTE FUNCTION check_procedure_asset_choice_input();

GRANT SELECT, INSERT ON procedure_asset_outcomes TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_asset_outcomes ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_asset_outcomes FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_asset_outcomes_select ON procedure_asset_outcomes FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_asset_outcomes_insert ON procedure_asset_outcomes FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (step_namespace_id, step_id) IN (SELECT step.namespace_id, step.id FROM public.procedure_template_steps step)
        AND (run_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (run_namespace_id, run_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))));
CREATE POLICY procedure_asset_outcomes_user_decider_insert ON procedure_asset_outcomes AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (decided_by_id = (SELECT authz.user_id())
        AND decided_by_id IN (SELECT decider.id FROM public.users decider));
CREATE POLICY procedure_asset_outcomes_installation_decider_insert ON procedure_asset_outcomes AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (decided_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND decided_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_asset_outcomes_archived_insert ON procedure_asset_outcomes AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_asset_outcomes_blocked ON procedure_asset_outcomes AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_asset_outcome_inputs TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_asset_outcome_inputs ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_asset_outcome_inputs FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_asset_outcome_inputs_select ON procedure_asset_outcome_inputs FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_asset_outcome_inputs_insert ON procedure_asset_outcome_inputs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (variable_namespace_id, variable_id) IN (SELECT variable.namespace_id, variable.id FROM public.procedure_template_decision_variables variable));
CREATE POLICY procedure_asset_outcome_inputs_archived_insert ON procedure_asset_outcome_inputs AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_asset_outcome_inputs_blocked ON procedure_asset_outcome_inputs AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_asset_choices TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_asset_choices ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_asset_choices FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_asset_choices_select ON procedure_asset_choices FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (run_namespace_id, run_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_asset_choices_insert ON procedure_asset_choices FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (run_namespace_id, run_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (step_namespace_id, step_id) IN (SELECT step.namespace_id, step.id FROM public.procedure_template_steps step)
        AND (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id)
            IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative)
        AND (proposed_template_id IS NULL OR (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, proposed_template_namespace_id, proposed_template_id)
            IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent)
        AND (flowing_binding_namespace_id, flowing_binding_id) IN (SELECT binding.namespace_id, binding.id FROM public.procedure_assets binding));
CREATE POLICY procedure_asset_choices_archived_insert ON procedure_asset_choices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_asset_choices_blocked ON procedure_asset_choices AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_asset_choice_inputs TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_asset_choice_inputs ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_asset_choice_inputs FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_asset_choice_inputs_select ON procedure_asset_choice_inputs FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (run_namespace_id, run_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_asset_choice_inputs_insert ON procedure_asset_choice_inputs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (run_namespace_id, run_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (variable_namespace_id, variable_id) IN (SELECT variable.namespace_id, variable.id FROM public.procedure_template_decision_variables variable));
CREATE POLICY procedure_asset_choice_inputs_archived_insert ON procedure_asset_choice_inputs AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_asset_choice_inputs_blocked ON procedure_asset_choice_inputs AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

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
            AND (step_namespace_id, step_id) IN (SELECT step.namespace_id, step.id FROM public.procedure_template_steps step)
            AND (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, procedure_template_namespace_id, procedure_template_id)
                IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative))));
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

-- Copies its procedure's status and parent template into a new binding.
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
-- Gives a new binding the status and parent template of its procedure.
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

-- Copies its procedure's status into a new `procedure_parameter_values` row.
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
-- Gives a new parameter value the status of its procedure.
CREATE TRIGGER procedure_parameter_values_status_initialize BEFORE INSERT ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION initialize_procedure_parameter_values_status();

GRANT SELECT, INSERT (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value, text_value, boolean_value, instructed_number_value, instructed_text_value, instructed_boolean_value, deviation_reason, archived), UPDATE (number_value, text_value, boolean_value, deviation_reason), DELETE ON procedure_parameter_values TO authenticated, bot_installation, delegated;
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
-- Records every changed `procedures` row in connetto's `audit_events`.
CREATE TRIGGER procedures_update_audit AFTER UPDATE ON procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_assets` row in connetto's `audit_events`.
CREATE TRIGGER procedure_assets_audit AFTER INSERT OR DELETE ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_assets` row in connetto's `audit_events`.
CREATE TRIGGER procedure_assets_update_audit AFTER UPDATE ON procedure_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_parameter_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_parameter_values_audit AFTER INSERT OR DELETE ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_parameter_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_parameter_values_update_audit AFTER UPDATE ON procedure_parameter_values
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted outcome in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_outcomes_audit AFTER INSERT OR DELETE ON procedure_asset_outcomes
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed outcome in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_outcomes_update_audit AFTER UPDATE ON procedure_asset_outcomes
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted outcome input in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_outcome_inputs_audit AFTER INSERT OR DELETE ON procedure_asset_outcome_inputs
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed outcome input in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_outcome_inputs_update_audit AFTER UPDATE ON procedure_asset_outcome_inputs
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted choice in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_choices_audit AFTER INSERT OR DELETE ON procedure_asset_choices
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed choice in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_choices_update_audit AFTER UPDATE ON procedure_asset_choices
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted choice input in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_choice_inputs_audit AFTER INSERT OR DELETE ON procedure_asset_choice_inputs
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed choice input in connetto's `audit_events`.
CREATE TRIGGER procedure_asset_choice_inputs_update_audit AFTER UPDATE ON procedure_asset_choice_inputs
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Clears the archive flag a binding copied from its previous asset.
CREATE FUNCTION reset_asset_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.asset_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_asset_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_asset_archived() FROM PUBLIC;
-- Lets a binding that names another asset start from that asset's state.
CREATE TRIGGER procedure_assets_asset_archive_reset BEFORE UPDATE OF asset_namespace_id, asset_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)) EXECUTE FUNCTION reset_asset_archived();
-- Lets a binding that names another asset model start from that model's state.
CREATE TRIGGER procedure_assets_asset_model_archive_reset BEFORE UPDATE OF asset_model_namespace_id, asset_model_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)) EXECUTE FUNCTION reset_asset_model_archived();
