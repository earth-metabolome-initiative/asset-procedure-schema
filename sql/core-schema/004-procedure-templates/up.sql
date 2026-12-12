-- A procedure template is the blueprint of a procedure. It declares the slots
-- its assets fill, and, when composite, the steps it runs as other templates.
-- Only a `draft` changes. Publishing freezes it, and a new version is a new
-- draft naming the published one as `previous_version_id`.
CREATE TABLE procedure_templates (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the connetto `resource` of kind `'ownable'` this template extends.
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row.
    organization_id UUID NOT NULL,
    -- Namespace of `project_id`.
    project_namespace_id UUID NOT NULL,
    -- connetto project holding the template.
    project_id UUID NOT NULL,
    -- Most concrete APS table holding this template.
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    -- Name shared by every version of the template, unique per version within the project.
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    -- Free-text description of what the procedure achieves.
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    -- Instruction a person follows to perform the procedure.
    instruction TEXT CHECK (instruction <> '' AND length(instruction) <= 65536),
    -- Lifecycle state, `draft`, `published` or `deprecated`.
    state_id TEXT NOT NULL DEFAULT 'draft' REFERENCES procedure_template_states (id),
    -- Version number, one more than the previous version's.
    version INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    -- Namespace of `previous_version_id`.
    previous_version_namespace_id UUID,
    -- Published version this draft revises, absent on the first version.
    previous_version_id UUID,
    CHECK ((previous_version_namespace_id IS NULL) = (previous_version_id IS NULL)),
    -- Version number of `previous_version_id`.
    previous_version INTEGER,
    CHECK ((previous_version_id IS NULL) = (version = 1)),
    CHECK ((previous_version_id IS NULL) = (previous_version IS NULL)),
    CHECK (version = previous_version + 1),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    UNIQUE (project_namespace_id, project_id, name, version, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id, name, version, organization_namespace_id, organization_id),
    FOREIGN KEY (previous_version_namespace_id, previous_version_id, project_namespace_id, project_id, name, previous_version, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, project_namespace_id, project_id, name, version, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Resource kind fixed to `'ownable'`.
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    -- Archive state of the row named by `previous_version_id`.
    previous_version_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (previous_version_namespace_id, previous_version_id, previous_version_archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `previous_version_id` and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedure_templates (previous_version_namespace_id, previous_version_id);
-- Supports lookups by `state_id` and the foreign key check from `procedure_template_states`.
CREATE INDEX ON procedure_templates (state_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON procedure_templates (table_name_id);
INSERT INTO table_names (id) VALUES ('procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedure_templates', 'procedure_templates');

-- A slot is a place in the procedure that assets fill, typed by the most
-- general admissible asset model and by the role the assets play. A slot may
-- name another slot of its template whose assets end up holding its assets,
-- and another whose assets held them until the procedure took them out.
CREATE TABLE procedure_template_slots (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the slot.
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the template.
    organization_id UUID NOT NULL,
    -- Namespace of `procedure_template_id`.
    procedure_template_namespace_id UUID NOT NULL,
    -- Template declaring the slot.
    procedure_template_id UUID NOT NULL,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Name, unique within the template.
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    -- Free-text description of what fills the slot.
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    -- Namespace of `asset_model_id`.
    asset_model_namespace_id UUID NOT NULL,
    -- Most general model the bound assets may have.
    asset_model_id UUID NOT NULL,
    -- Namespace of `asset_model_organization_id`.
    asset_model_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `asset_model_id`.
    asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id),
    -- What the procedure does to the bound assets.
    role_id TEXT NOT NULL REFERENCES slot_roles (id),
    -- Fewest assets a completed procedure binds.
    minimum_count INTEGER NOT NULL DEFAULT 1 CHECK (minimum_count >= 0),
    -- Most assets a procedure binds. NULL leaves the number unbounded.
    maximum_count INTEGER CHECK (maximum_count >= 1 AND maximum_count >= minimum_count),
    -- Whether a run left with fewer assets than `minimum_count`, once some
    -- failed, fails as a whole. Otherwise its performer binds another asset
    -- or goes on with fewer and a note.
    shortfall_fails BOOLEAN NOT NULL DEFAULT TRUE,
    -- Namespace of `placed_into_slot_id`.
    placed_into_slot_namespace_id UUID,
    -- Slot whose assets hold this slot's assets once the procedure completes.
    placed_into_slot_id UUID CHECK ((placed_into_slot_namespace_id, placed_into_slot_id) <> (namespace_id, id)),
    CHECK ((placed_into_slot_namespace_id IS NULL) = (placed_into_slot_id IS NULL)),
    -- Namespace of `retrieved_from_slot_id`.
    retrieved_from_slot_namespace_id UUID,
    -- Slot whose assets held this slot's assets until the procedure took them out.
    retrieved_from_slot_id UUID CHECK ((retrieved_from_slot_namespace_id, retrieved_from_slot_id) <> (namespace_id, id)),
    CHECK ((retrieved_from_slot_namespace_id IS NULL) = (retrieved_from_slot_id IS NULL)),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id, asset_model_organization_namespace_id, asset_model_organization_id),
    UNIQUE (procedure_template_namespace_id, procedure_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, placed_into_slot_namespace_id, placed_into_slot_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id, organization_namespace_id, organization_id),
    FOREIGN KEY (placed_into_slot_namespace_id, placed_into_slot_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    FOREIGN KEY (retrieved_from_slot_namespace_id, retrieved_from_slot_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Archive state of the row named by `asset_model_id`.
    asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_archived, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `asset_model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON procedure_template_slots (asset_model_namespace_id, asset_model_id);
-- Supports lookups by `role_id` and the foreign key check from `slot_roles`.
CREATE INDEX ON procedure_template_slots (role_id);
-- Supports lookups by `placed_into_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slots (placed_into_slot_namespace_id, placed_into_slot_id);
-- Supports lookups by `retrieved_from_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slots (retrieved_from_slot_namespace_id, retrieved_from_slot_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slots');

-- A step runs a published child template inside a parent template, one of
-- its alternatives. The same child may run in several steps of one parent,
-- told apart by the step name. Steps with equal `position` may run in
-- parallel. A step with a flow slot partitions the assets the parent binds
-- there among its runs, and decides per asset whether a repeated step runs
-- again.
CREATE TABLE procedure_template_steps (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the step.
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template the step belongs to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Name, unique within the parent template.
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    -- What the step achieves within the parent.
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    -- Suggested order of the step. A predecessor sits at a strictly lower position.
    position INTEGER NOT NULL CHECK (position >= 0),
    -- An optional step may be left without a completed procedure.
    optional BOOLEAN NOT NULL DEFAULT FALSE,
    -- Namespace of `flow_slot_id`.
    flow_slot_namespace_id UUID,
    -- Parent slot whose assets flow through the step, each bound by one run
    -- of the step at a time, and up to the bound child slot's maximum per run.
    flow_slot_id UUID,
    CHECK ((flow_slot_namespace_id IS NULL) = (flow_slot_id IS NULL)),
    -- Whether every asset runs the step again until a decision says done.
    repeated BOOLEAN NOT NULL DEFAULT FALSE,
    -- SQL boolean expression over the step's decision variables, true when
    -- an asset runs the step again. The device evaluates it and proposes the
    -- decision.
    decision_expression TEXT CHECK (decision_expression <> '' AND length(decision_expression) <= 8192),
    CHECK (decision_expression IS NULL OR repeated),
    -- Whether the performer may decide otherwise than the expression proposes.
    decision_overridable BOOLEAN NOT NULL DEFAULT TRUE,
    -- Whether a run starts only once every asset of the batch closed at the
    -- predecessor steps, instead of each asset as it arrives.
    waits_for_batch BOOLEAN NOT NULL DEFAULT TRUE,
    -- Whether the parent completes only once the step closed.
    blocking BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (parent_template_namespace_id, parent_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id),
    FOREIGN KEY (flow_slot_namespace_id, flow_slot_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `flow_slot_id` and `parent_template_id`, and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_steps (flow_slot_namespace_id, flow_slot_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_steps');

-- A child template a step may run. A run of the step runs one alternative,
-- the first in `position` order whose expression holds, or the one its
-- performer chooses. The last alternative carries no expression.
CREATE TABLE procedure_template_step_alternatives (
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step offering the alternative.
    step_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template the step belongs to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Namespace of `child_template_id`.
    child_template_namespace_id UUID NOT NULL,
    -- Template the alternative runs.
    child_template_id UUID NOT NULL,
    -- Namespace of `child_template_organization_id`.
    child_template_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `child_template_id`.
    child_template_organization_id UUID NOT NULL,
    FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    -- Order in which the alternatives' expressions are tried.
    position INTEGER NOT NULL CHECK (position >= 0),
    -- SQL boolean expression over the step's decision variables choosing this
    -- alternative when it holds.
    expression TEXT CHECK (expression <> '' AND length(expression) <= 8192),
    PRIMARY KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id),
    CHECK ((parent_template_namespace_id, parent_template_id) <> (child_template_namespace_id, child_template_id)),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    -- Archive state of the row named by `child_template_id`.
    child_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_archived, child_template_organization_namespace_id, child_template_organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_alternatives (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_step_alternatives (parent_template_namespace_id, parent_template_id);
-- Supports lookups by `child_template_id` and `child_template_archived`, and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedure_template_step_alternatives (child_template_namespace_id, child_template_id, child_template_archived);
INSERT INTO table_names (id) VALUES ('procedure_template_step_alternatives');

-- The successor step starts only after the predecessor completes. A
-- predecessor sits at a strictly lower position, so the steps of a parent
-- form a DAG without a recursive check.
CREATE TABLE procedure_template_step_edges (
    -- Namespace of `predecessor_step_id`.
    predecessor_step_namespace_id UUID NOT NULL,
    -- Step that completes first.
    predecessor_step_id UUID NOT NULL,
    -- Namespace of `successor_step_id`.
    successor_step_namespace_id UUID NOT NULL,
    -- Step that starts after the predecessor completed.
    successor_step_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template both steps belong to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    -- Position of the predecessor, kept equal by the cascade.
    predecessor_position INTEGER NOT NULL,
    -- Position of the successor, kept equal by the cascade.
    successor_position INTEGER NOT NULL,
    PRIMARY KEY (predecessor_step_namespace_id, predecessor_step_id, parent_template_namespace_id, parent_template_id, successor_step_namespace_id, successor_step_id, organization_namespace_id, organization_id),
    CHECK (predecessor_position < successor_position),
    FOREIGN KEY (predecessor_step_namespace_id, predecessor_step_id, parent_template_namespace_id, parent_template_id, predecessor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id, successor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `successor_step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_template_step_edges (successor_step_namespace_id, successor_step_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_edges (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_step_edges (parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_edges');

-- Binds a slot of a step alternative's child template to a slot of the
-- parent template, so the child procedure must use the asset the parent
-- procedure binds there. Two steps bound to one parent slot share that
-- asset. The parent slot may narrow the child slot's model, and the pair of
-- roles must be admitted by `slot_role_pairs`. Publication admits one step
-- producing a parent slot and one consuming it, through one child slot of
-- each alternative.
CREATE TABLE procedure_template_slot_bindings (
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step whose child slot is bound.
    step_id UUID NOT NULL,
    -- Namespace of `child_slot_id`.
    child_slot_namespace_id UUID NOT NULL,
    -- Slot of the step's child template.
    child_slot_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template the step belongs to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Namespace of `child_template_id`.
    child_template_namespace_id UUID NOT NULL,
    -- Alternative of the step whose slot is bound.
    child_template_id UUID NOT NULL,
    -- Namespace of `child_template_organization_id`.
    child_template_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `child_template_id`.
    child_template_organization_id UUID NOT NULL,
    -- Namespace of `parent_slot_id`.
    parent_slot_namespace_id UUID NOT NULL,
    -- Slot of the parent template that fills the child slot.
    parent_slot_id UUID NOT NULL,
    -- Namespace of `child_asset_model_id`.
    child_asset_model_namespace_id UUID NOT NULL,
    -- Model of the child slot.
    child_asset_model_id UUID NOT NULL,
    -- Namespace of `parent_asset_model_id`.
    parent_asset_model_namespace_id UUID NOT NULL,
    -- Model of the parent slot, equal to or below the child slot's.
    parent_asset_model_id UUID NOT NULL,
    -- Namespace of `parent_asset_model_organization_id`.
    parent_asset_model_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `parent_asset_model_id`.
    parent_asset_model_organization_id UUID NOT NULL,
    -- Role of the child slot.
    child_role_id TEXT NOT NULL,
    -- Role of the parent slot.
    parent_role_id TEXT NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    PRIMARY KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_slot_namespace_id, child_slot_id, organization_namespace_id, organization_id),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_role_id, organization_namespace_id, organization_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id, asset_model_organization_namespace_id, asset_model_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (child_role_id, parent_role_id) REFERENCES slot_role_pairs (child_role_id, parent_role_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `parent_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slot_bindings (parent_slot_namespace_id, parent_slot_id);
-- Supports lookups by `child_role_id` and `parent_role_id`, and the foreign key check from `slot_role_pairs`.
CREATE INDEX ON procedure_template_slot_bindings (child_role_id, parent_role_id);
-- Supports lookups by `child_slot_id`, `child_template_id`, `child_asset_model_id` and `child_role_id`, and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slot_bindings (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_slot_bindings (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_slot_bindings (parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_asset_model_id` and `child_asset_model_id`, and the foreign key check from `asset_model_ancestors`.
CREATE INDEX ON procedure_template_slot_bindings (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id);
-- Supports lookups by `step_id`, `parent_template_id`, `child_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_slot_bindings (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slot_bindings');

-- Canonical units for generic numeric parameters.
CREATE TABLE quantity_kinds (
    -- Quantity name.
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    -- Symbol displayed beside a stored value.
    unit_symbol TEXT NOT NULL CHECK (unit_symbol <> '' AND length(unit_symbol) <= 63),
    -- UCUM code of the stored unit.
    ucum_code TEXT NOT NULL CHECK (ucum_code <> '' AND length(ucum_code) <= 63)
);
INSERT INTO quantity_kinds (id, unit_symbol, ucum_code) VALUES
    ('mass', 'kg', 'kg'), ('volume', 'L', 'L'), ('temperature', 'K', 'K'),
    ('pressure', 'Pa', 'Pa'), ('frequency', 'Hz', 'Hz'),
    ('rotational_speed', 'rpm', '{rpm}'), ('duration', 's', 's'), ('ratio', '%', '%'), ('length', 'm', 'm');
ALTER TABLE quantity_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE quantity_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY quantity_kinds_select ON quantity_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
REVOKE ALL ON quantity_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT ON quantity_kinds TO authenticated, bot_installation, delegated;

-- A named procedure value with an optional default in its quantity kind's unit.
CREATE TABLE procedure_template_parameters (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the parameter.
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the template.
    organization_id UUID NOT NULL,
    -- Namespace of `procedure_template_id`.
    procedure_template_namespace_id UUID NOT NULL,
    -- Template declaring the parameter.
    procedure_template_id UUID NOT NULL,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Name, unique within the template.
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    -- Free-text description of what the value means.
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    -- Kind of the value, `number`, `text` or `boolean`.
    value_kind_id TEXT NOT NULL REFERENCES parameter_value_kinds (id),
    -- Quantity kind fixing the canonical unit of a number.
    quantity_kind_id TEXT REFERENCES quantity_kinds (id),
    -- Whether a procedure completes only with a value recorded.
    required BOOLEAN NOT NULL DEFAULT FALSE,
    -- Whether a completed procedure still accepts the value, which arrives
    -- after the run, as a laboratory result does.
    fillable_after_close BOOLEAN NOT NULL DEFAULT FALSE,
    -- Default of a number parameter.
    default_number DOUBLE PRECISION CHECK (default_number > '-Infinity'::double precision AND default_number < 'Infinity'::double precision),
    -- Lowest admissible value before a procedure records a deviation.
    minimum_number DOUBLE PRECISION CONSTRAINT parameter_minimum_number_finite
        CHECK (minimum_number > '-Infinity'::double precision AND minimum_number < 'Infinity'::double precision),
    -- Highest admissible value before a procedure records a deviation.
    maximum_number DOUBLE PRECISION CONSTRAINT parameter_maximum_number_finite
        CHECK (maximum_number > '-Infinity'::double precision AND maximum_number < 'Infinity'::double precision),
    -- Default of a text parameter.
    default_text TEXT CHECK (default_text <> '' AND length(default_text) <= 8192),
    -- Default of a boolean parameter.
    default_boolean BOOLEAN,
    -- How the range binds a run, `strict` or `guideline`. A value outside a
    -- strict range needs its reason before the run completes, and one outside
    -- a guideline range is a deviation.
    range_enforcement_id TEXT NOT NULL DEFAULT 'guideline' REFERENCES range_enforcements (id),
    -- Percentage of the instructed value by which a recorded number may
    -- differ from it before the run records a deviation. Without one, any
    -- difference is a deviation.
    tolerance_percentage DOUBLE PRECISION CONSTRAINT parameter_tolerance_percentage CHECK (tolerance_percentage > 0.0 AND tolerance_percentage <= 100.0),
    CONSTRAINT parameter_quantity_kind CHECK ((quantity_kind_id IS NOT NULL) = (value_kind_id = 'number')),
    CONSTRAINT parameter_strict_range CHECK (range_enforcement_id = 'guideline' OR minimum_number IS NOT NULL OR maximum_number IS NOT NULL),
    CONSTRAINT parameter_tolerance_kind CHECK (tolerance_percentage IS NULL OR value_kind_id = 'number'),
    CONSTRAINT parameter_number_range_kind CHECK (value_kind_id = 'number' OR (minimum_number IS NULL AND maximum_number IS NULL)),
    CONSTRAINT parameter_number_range CHECK (minimum_number <= maximum_number),
    CONSTRAINT parameter_number_default_range CHECK (default_number >= minimum_number AND default_number <= maximum_number),
    CHECK (default_number IS NULL OR value_kind_id = 'number'),
    CHECK (default_text IS NULL OR value_kind_id = 'text'),
    CHECK (default_boolean IS NULL OR value_kind_id = 'boolean'),
    UNIQUE (procedure_template_namespace_id, procedure_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `value_kind_id` and the foreign key check from `parameter_value_kinds`.
CREATE INDEX ON procedure_template_parameters (value_kind_id);
-- Supports lookups by `quantity_kind_id` and the foreign key check from `quantity_kinds`.
CREATE INDEX ON procedure_template_parameters (quantity_kind_id);
-- Supports lookups by `range_enforcement_id` and the foreign key check from `range_enforcements`.
CREATE INDEX ON procedure_template_parameters (range_enforcement_id);
INSERT INTO table_names (id) VALUES ('procedure_template_parameters');

-- The value a parent template fixes for a parameter of a step alternative's
-- child template, replacing the child's default in that step.
CREATE TABLE procedure_template_step_parameters (
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step whose child parameter is fixed.
    step_id UUID NOT NULL,
    -- Namespace of `parameter_id`.
    parameter_namespace_id UUID NOT NULL,
    -- Parameter of the step's child template.
    parameter_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template the step belongs to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Namespace of `child_template_id`.
    child_template_namespace_id UUID NOT NULL,
    -- Alternative of the step declaring the parameter.
    child_template_id UUID NOT NULL,
    -- Namespace of `child_template_organization_id`.
    child_template_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `child_template_id`.
    child_template_organization_id UUID NOT NULL,
    -- Kind of the parameter's value.
    value_kind_id TEXT NOT NULL,
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    -- Value of a number parameter.
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    -- Value of a text parameter.
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    -- Value of a boolean parameter.
    boolean_value BOOLEAN,
    PRIMARY KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parameter_namespace_id, parameter_id, organization_namespace_id, organization_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id),
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_parameters (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_step_parameters (parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parameter_id`, `child_template_id` and `value_kind_id`, and the foreign key check from `procedure_template_parameters`.
CREATE INDEX ON procedure_template_step_parameters (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id);
-- Supports lookups by `step_id`, `parent_template_id`, `child_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_step_parameters (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_parameters');

-- A named reading of a source step used by a deciding step's expressions.
CREATE TABLE procedure_template_decision_variables (
    -- Namespace this row's identifier lives in.
    namespace_id UUID NOT NULL,
    -- Identifier of the variable.
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    -- Namespace of `organization_id`.
    organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the parent template.
    organization_id UUID NOT NULL,
    -- Namespace of `step_id`.
    step_namespace_id UUID NOT NULL,
    -- Step whose decisions read the variable.
    step_id UUID NOT NULL,
    -- Namespace of `parent_template_id`.
    parent_template_namespace_id UUID NOT NULL,
    -- Template both steps belong to.
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    -- Name the expressions use, unique within the step.
    name TEXT NOT NULL CHECK ((name ~ '^[a-z_][a-z0-9_]*$') AND length(name) <= 63),
    -- Kind of the source value.
    value_kind_id TEXT NOT NULL REFERENCES parameter_value_kinds (id),
    -- Namespace of `source_step_id`.
    source_step_namespace_id UUID NOT NULL,
    -- Step whose run records the value.
    source_step_id UUID NOT NULL,
    -- Namespace of `source_template_id`.
    source_template_namespace_id UUID NOT NULL,
    -- Alternative of the source step supplying the reading.
    source_template_id UUID NOT NULL,
    -- Namespace of `source_template_organization_id`.
    source_template_organization_namespace_id UUID NOT NULL,
    -- connetto organization owning the row named by `source_template_id`.
    source_template_organization_id UUID NOT NULL,
    -- Namespace of `parameter_id`.
    parameter_namespace_id UUID,
    -- Parameter whose recorded value the variable reads.
    parameter_id UUID,
    -- Column of the source alternative's run.
    reading_column_name TEXT CHECK ((reading_column_name ~ '^[a-z_][a-z0-9_]*$') AND length(reading_column_name) <= 63),
    -- Namespace of `source_slot_id`.
    source_slot_namespace_id UUID,
    -- Slot whose bound asset supplies the property.
    source_slot_id UUID,
    -- Column of the bound asset.
    asset_column_name TEXT CHECK ((asset_column_name ~ '^[a-z_][a-z0-9_]*$') AND length(asset_column_name) <= 63),
    CHECK ((parameter_namespace_id IS NULL) = (parameter_id IS NULL)),
    CHECK ((source_slot_namespace_id IS NULL) = (source_slot_id IS NULL)),
    CHECK ((source_slot_id IS NULL) = (asset_column_name IS NULL)),
    CHECK ((parameter_id IS NOT NULL AND reading_column_name IS NULL AND asset_column_name IS NULL)
        OR (parameter_id IS NULL AND reading_column_name IS NOT NULL AND asset_column_name IS NULL)
        OR (parameter_id IS NULL AND reading_column_name IS NULL AND asset_column_name IS NOT NULL)),
    FOREIGN KEY (source_slot_namespace_id, source_slot_id, source_template_namespace_id, source_template_id, source_template_organization_namespace_id, source_template_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_slot_namespace_id, source_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slot_bindings (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_slot_namespace_id, child_slot_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, step_namespace_id, step_id, value_kind_id),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_template_namespace_id, source_template_id, organization_namespace_id, organization_id, source_template_organization_namespace_id, source_template_organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, source_template_namespace_id, source_template_id, value_kind_id, source_template_organization_namespace_id, source_template_organization_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    -- Archive state inherited from this resource.
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
-- Supports lookups by `step_id`, `parent_template_id` and `organization_id`, and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_template_decision_variables (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `source_step_id`, `parent_template_id`, `source_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_decision_variables (source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_template_namespace_id, source_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `parameter_id`, `source_template_id` and `value_kind_id`, and the foreign key check from `procedure_template_parameters`.
CREATE INDEX ON procedure_template_decision_variables (parameter_namespace_id, parameter_id, source_template_namespace_id, source_template_id, value_kind_id);
-- Supports lookups by `source_slot_id`, `source_template_id` and `organization_id`, and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_decision_variables (source_slot_namespace_id, source_slot_id, source_template_namespace_id, source_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `source_step_id`, `parent_template_id` and `source_slot_id`, and the foreign key check from `procedure_template_slot_bindings`.
CREATE INDEX ON procedure_template_decision_variables (source_step_namespace_id, source_step_id, parent_template_namespace_id, parent_template_id, source_slot_namespace_id, source_slot_id, organization_namespace_id, organization_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_decision_variables (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_decision_variables (parent_template_namespace_id, parent_template_id);
-- Supports lookups by `value_kind_id` and the foreign key check from `parameter_value_kinds`.
CREATE INDEX ON procedure_template_decision_variables (value_kind_id);
INSERT INTO table_names (id) VALUES ('procedure_template_decision_variables');

-- Resolves a reading column on the instance table or one of its ancestors.
CREATE FUNCTION decision_reading_column(model_table public.table_kind, column_name TEXT, completed_reading BOOLEAN)
RETURNS TABLE (table_name TEXT, value_kind_id TEXT, required BOOLEAN)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT path.ancestor_table_name_id::text,
        CASE attribute.atttypid
            WHEN 'int2'::regtype THEN 'number' WHEN 'int4'::regtype THEN 'number' WHEN 'int8'::regtype THEN 'number'
            WHEN 'float4'::regtype THEN 'number' WHEN 'float8'::regtype THEN 'number' WHEN 'numeric'::regtype THEN 'number'
            WHEN 'text'::regtype THEN 'text' WHEN 'varchar'::regtype THEN 'text' WHEN 'bpchar'::regtype THEN 'text'
            WHEN 'bool'::regtype THEN 'boolean'
        END,
        attribute.attnotnull OR (completed_reading AND EXISTS (
            SELECT 1 FROM pg_catalog.pg_constraint required_value
            WHERE required_value.conrelid = attribute.attrelid AND required_value.contype = 'c' AND required_value.convalidated
              AND pg_catalog.pg_get_expr(required_value.conbin, required_value.conrelid)
                = format('((status_id <> ''completed''::text) OR (%I IS NOT NULL))', column_name)))
    FROM public.table_name_ancestors path
    JOIN pg_catalog.pg_namespace schema ON schema.nspname = 'public'
    JOIN pg_catalog.pg_class relation ON relation.relnamespace = schema.oid AND relation.relname = path.ancestor_table_name_id::text
    JOIN pg_catalog.pg_attribute attribute ON attribute.attrelid = relation.oid AND attribute.attname = column_name
        AND attribute.attnum > 0 AND NOT attribute.attisdropped
    WHERE path.descendant_table_name_id = public.instance_table_name(model_table)
    ORDER BY (SELECT count(*) FROM public.table_name_ancestors ancestors WHERE ancestors.descendant_table_name_id = path.ancestor_table_name_id) DESC,
        path.ancestor_table_name_id
    LIMIT 1
$$;
ALTER FUNCTION decision_reading_column(public.table_kind, TEXT, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION decision_reading_column(public.table_kind, TEXT, BOOLEAN) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION decision_reading_column(public.table_kind, TEXT, BOOLEAN) TO authenticated, bot_installation, delegated;

-- Requires a template to record something (slots, steps, parameters or the
-- value its typed table holds), executable steps, complete and ordered slot
-- effects, and decisions reading required values of steps that precede them,
-- before publication.
CREATE FUNCTION require_publishable_procedure_template(template_namespace_id UUID, template_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    has_steps BOOLEAN := EXISTS (SELECT 1 FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id));
BEGIN
    IF NOT has_steps
        AND NOT EXISTS (SELECT 1 FROM public.procedure_template_slots slot WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (template_namespace_id, template_id))
        AND NOT EXISTS (SELECT 1 FROM public.procedure_template_parameters parameter WHERE (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (template_namespace_id, template_id))
        AND EXISTS (SELECT 1 FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (template_namespace_id, template_id) AND template.table_name_id = 'procedure_templates'::public.table_kind) THEN
        RAISE EXCEPTION 'procedure template % records nothing, having no slots, steps, parameters or typed value', template_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slots slot
        WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (template_namespace_id, template_id)
          AND ((slot.role_id IN ('produced', 'intermediate') AND (has_steps OR slot.role_id = 'intermediate') AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings binding
                  WHERE (binding.parent_slot_namespace_id, binding.parent_slot_id) = (slot.namespace_id, slot.id) AND binding.child_role_id = 'produced'))
            OR (slot.role_id IN ('consumed', 'intermediate') AND (has_steps OR slot.role_id = 'intermediate') AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings binding
                  WHERE (binding.parent_slot_namespace_id, binding.parent_slot_id) = (slot.namespace_id, slot.id) AND binding.child_role_id = 'consumed')))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a slot that no step produces or consumes as declared', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_template_step_alternatives alternative WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step without an alternative', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id) AND alternative.expression IS NOT NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_step_alternatives later
              WHERE (later.step_namespace_id, later.step_id) = (alternative.step_namespace_id, alternative.step_id) AND later.position > alternative.position)
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step whose last alternative carries an expression', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings bound
              WHERE (bound.step_namespace_id, bound.step_id, bound.organization_namespace_id, bound.organization_id)
                  = (alternative.step_namespace_id, alternative.step_id, alternative.organization_namespace_id, alternative.organization_id)
                AND NOT EXISTS (
                    SELECT 1 FROM public.procedure_template_slot_bindings binding
                    WHERE (binding.step_namespace_id, binding.step_id) = (alternative.step_namespace_id, alternative.step_id)
                      AND (binding.child_template_namespace_id, binding.child_template_id) = (alternative.child_template_namespace_id, alternative.child_template_id)
                      AND (binding.parent_slot_namespace_id, binding.parent_slot_id) = (bound.parent_slot_namespace_id, bound.parent_slot_id)))
    ) THEN
        RAISE EXCEPTION 'procedure template % has an alternative that does not bind every slot its step binds', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND step.flow_slot_id IS NULL
          AND (step.repeated OR (SELECT count(*) FROM public.procedure_template_step_alternatives alternative WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)) > 1)
    ) THEN
        RAISE EXCEPTION 'procedure template % has an alternative or repeated step without a flow slot', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND step.flow_slot_id IS NOT NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings binding
              WHERE (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id) AND (binding.parent_slot_namespace_id, binding.parent_slot_id) = (step.flow_slot_namespace_id, step.flow_slot_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % flows a step over a slot the step does not bind', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        JOIN public.procedure_templates child ON (child.namespace_id, child.id) = (alternative.child_template_namespace_id, alternative.child_template_id)
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id) AND child.state_id <> 'published'
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step whose template is not published', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_slots child ON (child.namespace_id, child.id) = (binding.child_slot_namespace_id, binding.child_slot_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
          AND child.minimum_count > parent.maximum_count
    ) THEN
        RAISE EXCEPTION 'procedure template % binds a child slot requiring more assets than the parent supplies', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id) AND binding.child_role_id IN ('produced', 'consumed')
          AND step.optional AND parent.minimum_count > 0
    ) THEN
        RAISE EXCEPTION 'procedure template % has an optional step fulfilling a required slot', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
        JOIN public.procedure_template_slots child ON (child.namespace_id, child.id) = (binding.child_slot_namespace_id, binding.child_slot_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id) AND binding.child_role_id IN ('produced', 'consumed')
          AND (step.flow_slot_namespace_id, step.flow_slot_id) IS DISTINCT FROM (parent.namespace_id, parent.id)
          AND child.maximum_count IS NOT NULL
          AND (parent.maximum_count IS NULL OR child.maximum_count < parent.maximum_count)
    ) THEN
        RAISE EXCEPTION 'procedure template % has a fulfilling child slot with insufficient capacity', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings effect
        WHERE (effect.parent_template_namespace_id, effect.parent_template_id) = (template_namespace_id, template_id) AND effect.child_role_id IN ('produced', 'consumed')
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings other
              WHERE (other.parent_slot_namespace_id, other.parent_slot_id) = (effect.parent_slot_namespace_id, effect.parent_slot_id) AND other.child_role_id = effect.child_role_id
                AND ((other.step_namespace_id, other.step_id) <> (effect.step_namespace_id, effect.step_id)
                  OR ((other.child_template_namespace_id, other.child_template_id) = (effect.child_template_namespace_id, effect.child_template_id)
                    AND (other.child_slot_namespace_id, other.child_slot_id) <> (effect.child_slot_namespace_id, effect.child_slot_id))))
    ) THEN
        RAISE EXCEPTION 'procedure template % produces or consumes a slot through more than one step or child slot', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_decision_variables variable
        JOIN public.procedure_template_parameters parameter ON (parameter.namespace_id, parameter.id) = (variable.parameter_namespace_id, variable.parameter_id)
        WHERE (variable.parent_template_namespace_id, variable.parent_template_id) = (template_namespace_id, template_id) AND NOT parameter.required
    ) THEN
        RAISE EXCEPTION 'procedure template % has a decision variable whose reading is not required', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_decision_variables variable
        JOIN public.procedure_templates source ON (source.namespace_id, source.id) = (variable.source_template_namespace_id, variable.source_template_id)
        LEFT JOIN public.procedure_template_slots slot ON (slot.namespace_id, slot.id) = (variable.source_slot_namespace_id, variable.source_slot_id)
        LEFT JOIN public.asset_models model ON (model.namespace_id, model.id) = (slot.asset_model_namespace_id, slot.asset_model_id)
        LEFT JOIN LATERAL public.decision_reading_column(
            CASE WHEN variable.reading_column_name IS NOT NULL THEN source.table_name_id ELSE model.table_name_id END,
            coalesce(variable.reading_column_name, variable.asset_column_name), variable.reading_column_name IS NOT NULL) reading ON TRUE
        WHERE (variable.parent_template_namespace_id, variable.parent_template_id) = (template_namespace_id, template_id)
          AND variable.parameter_id IS NULL
          AND (reading.value_kind_id IS DISTINCT FROM variable.value_kind_id OR reading.required IS DISTINCT FROM TRUE
            OR (variable.source_slot_id IS NOT NULL AND slot.minimum_count = 0))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a decision column that is absent, optional or of another value kind', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_decision_variables variable
        JOIN public.procedure_template_slots slot ON (slot.namespace_id, slot.id) = (variable.source_slot_namespace_id, variable.source_slot_id)
        JOIN public.procedure_template_slot_bindings binding ON (binding.step_namespace_id, binding.step_id, binding.parent_template_namespace_id, binding.parent_template_id, binding.child_slot_namespace_id, binding.child_slot_id, binding.organization_namespace_id, binding.organization_id)
            = (variable.source_step_namespace_id, variable.source_step_id, variable.parent_template_namespace_id, variable.parent_template_id, variable.source_slot_namespace_id, variable.source_slot_id, variable.organization_namespace_id, variable.organization_id)
        JOIN public.procedure_template_steps deciding ON (deciding.namespace_id, deciding.id) = (variable.step_namespace_id, variable.step_id)
        WHERE (variable.parent_template_namespace_id, variable.parent_template_id) = (template_namespace_id, template_id)
          AND variable.source_slot_id IS NOT NULL
          AND slot.maximum_count IS DISTINCT FROM 1
          AND (binding.parent_slot_namespace_id, binding.parent_slot_id) IS DISTINCT FROM (deciding.flow_slot_namespace_id, deciding.flow_slot_id)
    ) THEN
        RAISE EXCEPTION 'procedure template % has a decision property without a single asset or the deciding flow binding', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        WITH RECURSIVE paths (predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id) AS (
            SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
            FROM public.procedure_template_step_edges edge WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
            UNION
            SELECT path.predecessor_step_namespace_id, path.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
            FROM paths path
            JOIN public.procedure_template_step_edges edge ON (edge.predecessor_step_namespace_id, edge.predecessor_step_id) = (path.successor_step_namespace_id, path.successor_step_id)
            WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
        )
        SELECT 1 FROM public.procedure_template_decision_variables variable
        JOIN public.procedure_template_steps deciding ON (deciding.namespace_id, deciding.id) = (variable.step_namespace_id, variable.step_id)
        WHERE (variable.parent_template_namespace_id, variable.parent_template_id) = (template_namespace_id, template_id)
          AND NOT ((variable.source_step_namespace_id, variable.source_step_id) = (deciding.namespace_id, deciding.id) AND deciding.repeated)
          AND NOT EXISTS (
              SELECT 1 FROM paths path
              WHERE (path.predecessor_step_namespace_id, path.predecessor_step_id) = (variable.source_step_namespace_id, variable.source_step_id)
                AND (path.successor_step_namespace_id, path.successor_step_id) = (deciding.namespace_id, deciding.id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a decision variable read from a step that does not precede the decision', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        WITH RECURSIVE paths (predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id) AS (
            SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
            FROM public.procedure_template_step_edges edge WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
            UNION
            SELECT path.predecessor_step_namespace_id, path.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
            FROM paths path
            JOIN public.procedure_template_step_edges edge ON (edge.predecessor_step_namespace_id, edge.predecessor_step_id) = (path.successor_step_namespace_id, path.successor_step_id)
            WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
        )
        SELECT 1 FROM public.procedure_template_slot_bindings effect
        WHERE (effect.parent_template_namespace_id, effect.parent_template_id) = (template_namespace_id, template_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings other
              WHERE (other.parent_slot_namespace_id, other.parent_slot_id) = (effect.parent_slot_namespace_id, effect.parent_slot_id)
                AND (other.step_namespace_id, other.step_id) <> (effect.step_namespace_id, effect.step_id)
                AND ((effect.child_role_id = 'produced' AND NOT EXISTS (
                    SELECT 1 FROM paths path
                    WHERE (path.predecessor_step_namespace_id, path.predecessor_step_id) = (effect.step_namespace_id, effect.step_id) AND (path.successor_step_namespace_id, path.successor_step_id) = (other.step_namespace_id, other.step_id)))
                  OR (effect.child_role_id = 'consumed' AND NOT EXISTS (
                    SELECT 1 FROM paths path
                    WHERE (path.predecessor_step_namespace_id, path.predecessor_step_id) = (other.step_namespace_id, other.step_id) AND (path.successor_step_namespace_id, path.successor_step_id) = (effect.step_namespace_id, effect.step_id))))
          )
    ) THEN
        RAISE EXCEPTION 'procedure template % has unordered production or consumption', template_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_publishable_procedure_template(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_publishable_procedure_template(UUID, UUID) FROM PUBLIC;

-- Guards the life of a template. It is inserted as a draft whose previous
-- version, if any, is no draft, goes only from draft to published to
-- deprecated, is published only when publishable, and once no draft keeps its
-- name, description and instruction.
CREATE FUNCTION guard_procedure_template() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        PERFORM public.require_table_path(NEW.table_name_id, NEW.id, TG_TABLE_NAME::public.table_kind);
        IF NEW.state_id <> 'draft' THEN
            RAISE EXCEPTION 'procedure template % must be inserted as draft', NEW.id USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.previous_version_id IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM public.procedure_templates previous
            WHERE (previous.namespace_id, previous.id) = (NEW.previous_version_namespace_id, NEW.previous_version_id) AND previous.state_id <> 'draft'
        ) THEN
            RAISE EXCEPTION 'procedure template % follows a version that is not published', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN NEW;
    END IF;
    IF NOT ((OLD.state_id = NEW.state_id)
        OR (OLD.state_id = 'draft' AND NEW.state_id = 'published')
        OR (OLD.state_id = 'published' AND NEW.state_id = 'deprecated')) THEN
        RAISE EXCEPTION 'procedure template % cannot go from % to %', NEW.id, OLD.state_id, NEW.state_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF OLD.state_id <> 'draft' AND (NEW.name IS DISTINCT FROM OLD.name
        OR NEW.description IS DISTINCT FROM OLD.description
        OR NEW.instruction IS DISTINCT FROM OLD.instruction) THEN
        RAISE EXCEPTION 'procedure template % is %, so it cannot change', NEW.id, OLD.state_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF OLD.state_id = 'draft' AND NEW.state_id = 'published' THEN
        PERFORM public.lock_procedure_template(NEW.namespace_id, NEW.id);
        PERFORM public.require_publishable_procedure_template(NEW.namespace_id, NEW.id);
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template() FROM PUBLIC;
-- Rejects a template inserted or changed against its draft, published, deprecated lifecycle.
CREATE TRIGGER procedure_templates_guard AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, name, description, instruction, state_id, version, previous_version_namespace_id, previous_version_id, previous_version ON procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template();

-- Locks a template row, so a change to the template's definition and its
-- publication run one after the other.
CREATE FUNCTION lock_procedure_template(locked_template_namespace_id UUID, locked_template_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM template.id FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (locked_template_namespace_id, locked_template_id) FOR NO KEY UPDATE;
END;
$$;
REVOKE ALL ON procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT, UPDATE (id) ON procedure_templates TO aps_writer;
REVOKE ALL ON procedure_template_slots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_steps FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_step_alternatives FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_step_edges FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_slot_bindings FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_step_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON procedure_template_decision_variables FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT ON procedure_template_slots, procedure_template_steps, procedure_template_step_alternatives, procedure_template_step_edges, procedure_template_slot_bindings,
    procedure_template_parameters, procedure_template_step_parameters, procedure_template_decision_variables TO aps_writer;
ALTER FUNCTION lock_procedure_template(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_procedure_template(UUID, UUID) FROM PUBLIC;

-- Rejects a change to a row that belongs to a template which is not a draft.
-- A row whose template is gone is being removed by a cascade and passes.
CREATE FUNCTION require_draft_procedure_template(template_namespace_id UUID, template_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure_template(template_namespace_id, template_id);
    IF EXISTS (SELECT 1 FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (template_namespace_id, template_id) AND template.state_id <> 'draft') THEN
        RAISE EXCEPTION 'procedure template % is not a draft, so its definition cannot change', template_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_draft_procedure_template(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_draft_procedure_template(UUID, UUID) FROM PUBLIC;

-- Guards a typed template subtype, whose `id` is the template id, and keeps
-- its table on the path of the template's `table_name_id`.
CREATE FUNCTION guard_procedure_template_subtype() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.require_draft_procedure_template(OLD.namespace_id, OLD.id);
        RETURN OLD;
    END IF;
    IF TG_OP = 'INSERT' THEN
        PERFORM public.require_table_path(
            (SELECT template.table_name_id FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (NEW.namespace_id, NEW.id)), NEW.id, TG_TABLE_NAME::public.table_kind);
    END IF;
    PERFORM public.require_draft_procedure_template(NEW.namespace_id, NEW.id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_subtype() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_subtype() FROM PUBLIC;


-- Guards a row whose `procedure_template_id` names the template it belongs to.
CREATE FUNCTION guard_procedure_template_member() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.require_draft_procedure_template(OLD.procedure_template_namespace_id, OLD.procedure_template_id);
        RETURN OLD;
    END IF;
    PERFORM public.require_draft_procedure_template(NEW.procedure_template_namespace_id, NEW.procedure_template_id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_member() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_member() FROM PUBLIC;
-- Rejects a slot added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_slots_guard AFTER INSERT OR DELETE ON procedure_template_slots
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a changed slot of a template that is not a draft.
CREATE TRIGGER procedure_template_slots_guard_update AFTER UPDATE OF namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, description, asset_model_namespace_id, asset_model_id, role_id, minimum_count, maximum_count, shortfall_fails, placed_into_slot_namespace_id, placed_into_slot_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id ON procedure_template_slots
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR (OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)
        OR OLD.role_id IS DISTINCT FROM NEW.role_id
        OR OLD.minimum_count IS DISTINCT FROM NEW.minimum_count
        OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count
        OR OLD.shortfall_fails IS DISTINCT FROM NEW.shortfall_fails
        OR (OLD.placed_into_slot_namespace_id, OLD.placed_into_slot_id) IS DISTINCT FROM (NEW.placed_into_slot_namespace_id, NEW.placed_into_slot_id)
        OR (OLD.retrieved_from_slot_namespace_id, OLD.retrieved_from_slot_id) IS DISTINCT FROM (NEW.retrieved_from_slot_namespace_id, NEW.retrieved_from_slot_id)) EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a parameter added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_parameters_guard AFTER INSERT OR DELETE ON procedure_template_parameters
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a changed parameter of a template that is not a draft.
CREATE TRIGGER procedure_template_parameters_guard_update AFTER UPDATE OF namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, description, value_kind_id, quantity_kind_id, required, fillable_after_close, default_number, minimum_number, maximum_number, default_text, default_boolean, range_enforcement_id, tolerance_percentage ON procedure_template_parameters
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.quantity_kind_id IS DISTINCT FROM NEW.quantity_kind_id
        OR OLD.required IS DISTINCT FROM NEW.required
        OR OLD.fillable_after_close IS DISTINCT FROM NEW.fillable_after_close
        OR OLD.default_number IS DISTINCT FROM NEW.default_number
        OR OLD.minimum_number IS DISTINCT FROM NEW.minimum_number
        OR OLD.maximum_number IS DISTINCT FROM NEW.maximum_number
        OR OLD.default_text IS DISTINCT FROM NEW.default_text
        OR OLD.default_boolean IS DISTINCT FROM NEW.default_boolean
        OR OLD.range_enforcement_id IS DISTINCT FROM NEW.range_enforcement_id
        OR OLD.tolerance_percentage IS DISTINCT FROM NEW.tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_member();

-- An alternative's child must be published when the alternative is added.
-- Published templates never change, so no template can become its own
-- ancestor.
CREATE FUNCTION guard_procedure_template_step_alternative() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.require_draft_procedure_template(OLD.parent_template_namespace_id, OLD.parent_template_id);
        RETURN OLD;
    END IF;
    PERFORM public.require_draft_procedure_template(NEW.parent_template_namespace_id, NEW.parent_template_id);
    IF (TG_OP = 'INSERT' OR (NEW.child_template_namespace_id, NEW.child_template_id) IS DISTINCT FROM (OLD.child_template_namespace_id, OLD.child_template_id)) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_templates child
        WHERE (child.namespace_id, child.id) = (NEW.child_template_namespace_id, NEW.child_template_id) AND child.state_id = 'published'
    ) THEN
        RAISE EXCEPTION 'step % runs template %, which is not published', NEW.step_id, NEW.child_template_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_step_alternative() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_step_alternative() FROM PUBLIC;
-- Rejects an alternative added to or removed from a published template.
CREATE TRIGGER procedure_template_step_alternatives_guard AFTER INSERT OR DELETE ON procedure_template_step_alternatives
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_alternative();
-- Rejects a changed alternative of a published template.
CREATE TRIGGER procedure_template_step_alternatives_guard_update AFTER UPDATE OF step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, position, expression ON procedure_template_step_alternatives
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR OLD.position IS DISTINCT FROM NEW.position
        OR OLD.expression IS DISTINCT FROM NEW.expression) EXECUTE FUNCTION guard_procedure_template_step_alternative();

-- Guards a row whose `parent_template_id` names the template it belongs to.
CREATE FUNCTION guard_procedure_template_step_relation() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.require_draft_procedure_template(OLD.parent_template_namespace_id, OLD.parent_template_id);
        RETURN OLD;
    END IF;
    PERFORM public.require_draft_procedure_template(NEW.parent_template_namespace_id, NEW.parent_template_id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_step_relation() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_step_relation() FROM PUBLIC;
-- Rejects a step added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_steps_guard AFTER INSERT OR DELETE ON procedure_template_steps
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed step of a template that is not a draft.
CREATE TRIGGER procedure_template_steps_guard_update AFTER UPDATE OF namespace_id, id, parent_template_namespace_id, parent_template_id, name, description, position, optional, flow_slot_namespace_id, flow_slot_id, repeated, decision_expression, decision_overridable, waits_for_batch, blocking ON procedure_template_steps
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR OLD.position IS DISTINCT FROM NEW.position
        OR OLD.optional IS DISTINCT FROM NEW.optional
        OR (OLD.flow_slot_namespace_id, OLD.flow_slot_id) IS DISTINCT FROM (NEW.flow_slot_namespace_id, NEW.flow_slot_id)
        OR OLD.repeated IS DISTINCT FROM NEW.repeated
        OR OLD.decision_expression IS DISTINCT FROM NEW.decision_expression
        OR OLD.decision_overridable IS DISTINCT FROM NEW.decision_overridable
        OR OLD.waits_for_batch IS DISTINCT FROM NEW.waits_for_batch
        OR OLD.blocking IS DISTINCT FROM NEW.blocking) EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a decision variable added to or removed from a published template.
CREATE TRIGGER procedure_template_decision_variables_guard AFTER INSERT OR DELETE ON procedure_template_decision_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed decision variable of a published template.
CREATE TRIGGER procedure_template_decision_variables_guard_update AFTER UPDATE OF namespace_id, id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, name, value_kind_id, source_step_namespace_id, source_step_id, source_template_namespace_id, source_template_id, parameter_namespace_id, parameter_id ON procedure_template_decision_variables
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR (OLD.source_step_namespace_id, OLD.source_step_id) IS DISTINCT FROM (NEW.source_step_namespace_id, NEW.source_step_id)
        OR (OLD.source_template_namespace_id, OLD.source_template_id) IS DISTINCT FROM (NEW.source_template_namespace_id, NEW.source_template_id)
        OR (OLD.parameter_namespace_id, OLD.parameter_id) IS DISTINCT FROM (NEW.parameter_namespace_id, NEW.parameter_id)) EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a step edge added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_step_edges_guard AFTER INSERT OR DELETE ON procedure_template_step_edges
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed step edge of a template that is not a draft.
CREATE TRIGGER procedure_template_step_edges_guard_update AFTER UPDATE OF predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id, predecessor_position, successor_position ON procedure_template_step_edges
    FOR EACH ROW WHEN ((OLD.predecessor_step_namespace_id, OLD.predecessor_step_id) IS DISTINCT FROM (NEW.predecessor_step_namespace_id, NEW.predecessor_step_id)
        OR (OLD.successor_step_namespace_id, OLD.successor_step_id) IS DISTINCT FROM (NEW.successor_step_namespace_id, NEW.successor_step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR OLD.predecessor_position IS DISTINCT FROM NEW.predecessor_position
        OR OLD.successor_position IS DISTINCT FROM NEW.successor_position) EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a slot binding added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_slot_bindings_guard AFTER INSERT OR DELETE ON procedure_template_slot_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed slot binding of a template that is not a draft.
CREATE TRIGGER procedure_template_slot_bindings_guard_update AFTER UPDATE OF step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id, parent_asset_model_id, child_role_id, parent_role_id ON procedure_template_slot_bindings
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.child_slot_namespace_id, OLD.child_slot_id) IS DISTINCT FROM (NEW.child_slot_namespace_id, NEW.child_slot_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR (OLD.parent_slot_namespace_id, OLD.parent_slot_id) IS DISTINCT FROM (NEW.parent_slot_namespace_id, NEW.parent_slot_id)
        OR (OLD.child_asset_model_namespace_id, OLD.child_asset_model_id) IS DISTINCT FROM (NEW.child_asset_model_namespace_id, NEW.child_asset_model_id)
        OR (OLD.parent_asset_model_namespace_id, OLD.parent_asset_model_id) IS DISTINCT FROM (NEW.parent_asset_model_namespace_id, NEW.parent_asset_model_id)
        OR OLD.child_role_id IS DISTINCT FROM NEW.child_role_id
        OR OLD.parent_role_id IS DISTINCT FROM NEW.parent_role_id) EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a step parameter added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_step_parameters_guard AFTER INSERT OR DELETE ON procedure_template_step_parameters
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed step parameter of a template that is not a draft.
CREATE TRIGGER procedure_template_step_parameters_guard_update AFTER UPDATE OF step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, value_kind_id, number_value, text_value, boolean_value ON procedure_template_step_parameters
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.parameter_namespace_id, OLD.parameter_id) IS DISTINCT FROM (NEW.parameter_namespace_id, NEW.parameter_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.number_value IS DISTINCT FROM NEW.number_value
        OR OLD.text_value IS DISTINCT FROM NEW.text_value
        OR OLD.boolean_value IS DISTINCT FROM NEW.boolean_value) EXECUTE FUNCTION guard_procedure_template_step_relation();

-- Lists the templates the caller reads, which are those connetto grants the
-- caller and, transitively, the templates their steps run, through steps
-- outside the organizations blocking the caller and within the caller's read
-- scope.
CREATE FUNCTION readable_templates() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE readable (namespace_id, id) AS (
        SELECT template.namespace_id, template.id FROM public.procedure_templates template
        WHERE ((template.organization_namespace_id, template.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
              OR (template.namespace_id, template.id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
          AND NOT ((template.organization_namespace_id, template.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
          AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
        UNION
        SELECT alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative
        JOIN readable ON (readable.namespace_id, readable.id) = (alternative.parent_template_namespace_id, alternative.parent_template_id)
        WHERE NOT ((alternative.organization_namespace_id, alternative.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
          AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    )
    SELECT readable.namespace_id, readable.id FROM readable
$$;
ALTER FUNCTION readable_templates() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION readable_templates() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION readable_templates() TO authenticated, bot_installation, delegated;

GRANT SELECT, INSERT, UPDATE (name, description, instruction, state_id) ON procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_templates_select ON procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (namespace_id, id) IN (SELECT * FROM public.readable_templates())
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_templates_insert ON procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (previous_version_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (previous_version_namespace_id, previous_version_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))));
CREATE POLICY procedure_templates_update ON procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_templates_archived_insert ON procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT previous_version_archived);
CREATE POLICY procedure_templates_archived_update ON procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_templates_blocked_select ON procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_templates_blocked_insert ON procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_templates_blocked_update ON procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (name, description, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count, shortfall_fails, placed_into_slot_namespace_id, placed_into_slot_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id), DELETE
    ON procedure_template_slots TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_slots ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_slots FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_slots_select ON procedure_template_slots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_slots_insert ON procedure_template_slots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_slots_update ON procedure_template_slots FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_slots_delete ON procedure_template_slots FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_slots_archived_insert ON procedure_template_slots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT asset_model_archived);
CREATE POLICY procedure_template_slots_archived_update ON procedure_template_slots AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived)
    WITH CHECK (NOT archived AND NOT asset_model_archived);
CREATE POLICY procedure_template_slots_archived_delete ON procedure_template_slots AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_slots_blocked ON procedure_template_slots AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (name, description, position, optional, flow_slot_namespace_id, flow_slot_id, repeated, decision_expression, decision_overridable, waits_for_batch, blocking), DELETE
    ON procedure_template_steps TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_steps ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_steps FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_steps_select ON procedure_template_steps FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_steps_insert ON procedure_template_steps FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_update ON procedure_template_steps FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_delete ON procedure_template_steps FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_archived_insert ON procedure_template_steps AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_steps_archived_update ON procedure_template_steps AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_steps_archived_delete ON procedure_template_steps AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_steps_blocked ON procedure_template_steps AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (position, expression), DELETE ON procedure_template_step_alternatives TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_step_alternatives ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_step_alternatives FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_step_alternatives_select ON procedure_template_step_alternatives FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_step_alternatives_insert ON procedure_template_step_alternatives FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((child_template_organization_namespace_id, child_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (child_template_namespace_id, child_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template));
CREATE POLICY procedure_template_step_alternatives_update ON procedure_template_step_alternatives FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_alternatives_delete ON procedure_template_step_alternatives FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_alternatives_archived_insert ON procedure_template_step_alternatives AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT child_template_archived);
CREATE POLICY procedure_template_step_alternatives_archived_update ON procedure_template_step_alternatives AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_alternatives_archived_delete ON procedure_template_step_alternatives AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_step_alternatives_blocked ON procedure_template_step_alternatives AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (name), DELETE ON procedure_template_decision_variables TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_decision_variables ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_decision_variables FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_decision_variables_select ON procedure_template_decision_variables FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_decision_variables_insert ON procedure_template_decision_variables FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((source_template_organization_namespace_id, source_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (source_template_namespace_id, source_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_decision_variables_update ON procedure_template_decision_variables FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_decision_variables_delete ON procedure_template_decision_variables FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_decision_variables_archived_insert ON procedure_template_decision_variables AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_decision_variables_archived_update ON procedure_template_decision_variables AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_decision_variables_archived_delete ON procedure_template_decision_variables AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_decision_variables_blocked ON procedure_template_decision_variables AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_step_edges TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_step_edges ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_step_edges FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_step_edges_select ON procedure_template_step_edges FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_step_edges_insert ON procedure_template_step_edges FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_edges_delete ON procedure_template_step_edges FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_edges_archived_insert ON procedure_template_step_edges AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_edges_archived_delete ON procedure_template_step_edges AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_step_edges_blocked_select ON procedure_template_step_edges AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_step_edges_blocked_insert ON procedure_template_step_edges AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_step_edges_blocked_delete ON procedure_template_step_edges AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_slot_bindings TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_slot_bindings ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_slot_bindings FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_slot_bindings_select ON procedure_template_slot_bindings FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_slot_bindings_insert ON procedure_template_slot_bindings FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((child_template_organization_namespace_id, child_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (child_template_namespace_id, child_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((parent_asset_model_organization_namespace_id, parent_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_asset_model_namespace_id, parent_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_slot_bindings_delete ON procedure_template_slot_bindings FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_slot_bindings_archived_insert ON procedure_template_slot_bindings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_slot_bindings_archived_delete ON procedure_template_slot_bindings AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_slot_bindings_blocked ON procedure_template_slot_bindings AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (name, description, value_kind_id, quantity_kind_id, required, fillable_after_close, default_number, minimum_number, maximum_number, default_text, default_boolean, range_enforcement_id, tolerance_percentage), DELETE
    ON procedure_template_parameters TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_parameters ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_parameters FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_parameters_select ON procedure_template_parameters FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_parameters_insert ON procedure_template_parameters FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_parameters_update ON procedure_template_parameters FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_parameters_delete ON procedure_template_parameters FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_parameters_archived_insert ON procedure_template_parameters AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_parameters_archived_update ON procedure_template_parameters AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_parameters_archived_delete ON procedure_template_parameters AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_parameters_blocked ON procedure_template_parameters AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (number_value, text_value, boolean_value), DELETE ON procedure_template_step_parameters TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_step_parameters ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_step_parameters FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_step_parameters_select ON procedure_template_step_parameters FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_step_parameters_insert ON procedure_template_step_parameters FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((child_template_organization_namespace_id, child_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (child_template_namespace_id, child_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_parameters_update ON procedure_template_step_parameters FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_parameters_delete ON procedure_template_step_parameters FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_parameters_archived_insert ON procedure_template_step_parameters AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_parameters_archived_update ON procedure_template_step_parameters AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_parameters_archived_delete ON procedure_template_step_parameters AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_step_parameters_blocked ON procedure_template_step_parameters AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER procedure_templates_audit AFTER INSERT OR DELETE ON procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER procedure_templates_update_audit AFTER UPDATE ON procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_slots` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_slots_audit AFTER INSERT OR DELETE ON procedure_template_slots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_slots` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_slots_update_audit AFTER UPDATE ON procedure_template_slots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_steps` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_steps_audit AFTER INSERT OR DELETE ON procedure_template_steps
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_steps` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_steps_update_audit AFTER UPDATE ON procedure_template_steps
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted alternative in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_alternatives_audit AFTER INSERT OR DELETE ON procedure_template_step_alternatives
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed alternative in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_alternatives_update_audit AFTER UPDATE ON procedure_template_step_alternatives
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted decision variable in connetto's `audit_events`.
CREATE TRIGGER procedure_template_decision_variables_audit AFTER INSERT OR DELETE ON procedure_template_decision_variables
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed decision variable in connetto's `audit_events`.
CREATE TRIGGER procedure_template_decision_variables_update_audit AFTER UPDATE ON procedure_template_decision_variables
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_step_edges` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_edges_audit AFTER INSERT OR DELETE ON procedure_template_step_edges
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_step_edges` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_edges_update_audit AFTER UPDATE ON procedure_template_step_edges
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_slot_bindings` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_slot_bindings_audit AFTER INSERT OR DELETE ON procedure_template_slot_bindings
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_slot_bindings` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_slot_bindings_update_audit AFTER UPDATE ON procedure_template_slot_bindings
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_parameters` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_parameters_audit AFTER INSERT OR DELETE ON procedure_template_parameters
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_parameters` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_parameters_update_audit AFTER UPDATE ON procedure_template_parameters
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_step_parameters` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_parameters_audit AFTER INSERT OR DELETE ON procedure_template_step_parameters
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_step_parameters` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_parameters_update_audit AFTER UPDATE ON procedure_template_step_parameters
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Clears the archive flag a row copied from its previous asset model.
CREATE FUNCTION reset_asset_model_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.asset_model_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_asset_model_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_asset_model_archived() FROM PUBLIC;
-- Lets a slot that names another asset model start from that model's state.
CREATE TRIGGER procedure_template_slots_asset_model_archive_reset BEFORE UPDATE OF asset_model_namespace_id, asset_model_id ON procedure_template_slots
    FOR EACH ROW WHEN ((OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)) EXECUTE FUNCTION reset_asset_model_archived();
