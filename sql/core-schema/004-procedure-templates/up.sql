CREATE TABLE procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    instruction TEXT CHECK (instruction <> '' AND length(instruction) <= 65536),
    state_id TEXT NOT NULL DEFAULT 'draft' REFERENCES procedure_template_states (id),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    previous_version_namespace_id UUID,
    previous_version_id UUID,
    CHECK ((previous_version_namespace_id IS NULL) = (previous_version_id IS NULL)),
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
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    previous_version_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (previous_version_namespace_id, previous_version_id, previous_version_archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_templates IS 'A procedure template is the blueprint of a procedure. It declares the slots its assets fill, and, when composite, the steps it runs as other templates. Only a `draft` changes. Publishing freezes it, and a new version is a new draft naming the published one as `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_templates.id IS 'Identifier of the connetto `resource` of kind `''ownable''` this template extends.';
COMMENT ON COLUMN procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_templates.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN procedure_templates.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN procedure_templates.project_id IS 'connetto project holding the template.';
COMMENT ON COLUMN procedure_templates.table_name_id IS 'Most concrete APS table holding this template.';
COMMENT ON COLUMN procedure_templates.name IS 'Name shared by every version of the template, unique per version within the project.';
COMMENT ON COLUMN procedure_templates.description IS 'Free-text description of what the procedure achieves.';
COMMENT ON COLUMN procedure_templates.instruction IS 'Instruction a person follows to perform the procedure.';
COMMENT ON COLUMN procedure_templates.state_id IS 'Lifecycle state, `draft`, `published` or `deprecated`.';
COMMENT ON COLUMN procedure_templates.version IS 'Version number, one more than the previous version''s.';
COMMENT ON COLUMN procedure_templates.previous_version_namespace_id IS 'Namespace of `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.previous_version_id IS 'Published version this draft revises, absent on the first version.';
COMMENT ON COLUMN procedure_templates.previous_version IS 'Version number of `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_templates.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN procedure_templates.previous_version_archived IS 'Archive state of the row named by `previous_version_id`.';
CREATE INDEX ON procedure_templates (previous_version_namespace_id, previous_version_id);
CREATE INDEX ON procedure_templates (state_id);
CREATE INDEX ON procedure_templates (table_name_id);
INSERT INTO table_names (id) VALUES ('procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedure_templates', 'procedure_templates');

CREATE TABLE procedure_template_slots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    asset_model_namespace_id UUID NOT NULL,
    asset_model_id UUID NOT NULL,
    asset_model_organization_namespace_id UUID NOT NULL,
    asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id),
    role_id TEXT NOT NULL REFERENCES slot_roles (id),
    minimum_count INTEGER NOT NULL DEFAULT 1 CHECK (minimum_count >= 0),
    maximum_count INTEGER CHECK (maximum_count >= 1 AND maximum_count >= minimum_count),
    placed_into_slot_namespace_id UUID,
    placed_into_slot_id UUID CHECK ((placed_into_slot_namespace_id, placed_into_slot_id) <> (namespace_id, id)),
    CHECK ((placed_into_slot_namespace_id IS NULL) = (placed_into_slot_id IS NULL)),
    retrieved_from_slot_namespace_id UUID,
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
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_archived, asset_model_organization_namespace_id, asset_model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_slots IS 'A slot is a place in the procedure that assets fill, typed by the most general admissible asset model and by the role the assets play. A slot may name another slot of its template whose assets end up holding its assets, and another whose assets held them until the procedure took them out.';
COMMENT ON COLUMN procedure_template_slots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_slots.id IS 'Identifier of the slot.';
COMMENT ON COLUMN procedure_template_slots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_slots.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_slots.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_slots.procedure_template_id IS 'Template declaring the slot.';
COMMENT ON COLUMN procedure_template_slots.name IS 'Name, unique within the template.';
COMMENT ON COLUMN procedure_template_slots.description IS 'Free-text description of what fills the slot.';
COMMENT ON COLUMN procedure_template_slots.asset_model_namespace_id IS 'Namespace of `asset_model_id`.';
COMMENT ON COLUMN procedure_template_slots.asset_model_id IS 'Most general model the bound assets may have.';
COMMENT ON COLUMN procedure_template_slots.asset_model_organization_namespace_id IS 'Namespace of `asset_model_organization_id`.';
COMMENT ON COLUMN procedure_template_slots.asset_model_organization_id IS 'connetto organization owning the row named by `asset_model_id`.';
COMMENT ON COLUMN procedure_template_slots.role_id IS 'What the procedure does to the bound assets.';
COMMENT ON COLUMN procedure_template_slots.minimum_count IS 'Fewest assets a completed procedure binds.';
COMMENT ON COLUMN procedure_template_slots.maximum_count IS 'Most assets a procedure binds. NULL leaves the number unbounded.';
COMMENT ON COLUMN procedure_template_slots.placed_into_slot_namespace_id IS 'Namespace of `placed_into_slot_id`.';
COMMENT ON COLUMN procedure_template_slots.placed_into_slot_id IS 'Slot whose assets hold this slot''s assets once the procedure completes.';
COMMENT ON COLUMN procedure_template_slots.retrieved_from_slot_namespace_id IS 'Namespace of `retrieved_from_slot_id`.';
COMMENT ON COLUMN procedure_template_slots.retrieved_from_slot_id IS 'Slot whose assets held this slot''s assets until the procedure took them out.';
COMMENT ON COLUMN procedure_template_slots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_template_slots.asset_model_archived IS 'Archive state of the row named by `asset_model_id`.';
CREATE INDEX ON procedure_template_slots (asset_model_namespace_id, asset_model_id);
CREATE INDEX ON procedure_template_slots (role_id);
CREATE INDEX ON procedure_template_slots (placed_into_slot_namespace_id, placed_into_slot_id);
CREATE INDEX ON procedure_template_slots (retrieved_from_slot_namespace_id, retrieved_from_slot_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slots');

CREATE TABLE procedure_template_steps (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    child_template_organization_namespace_id UUID NOT NULL,
    child_template_organization_id UUID NOT NULL,
    FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    position INTEGER NOT NULL CHECK (position >= 0),
    optional BOOLEAN NOT NULL DEFAULT FALSE,
    repeat_slot_namespace_id UUID,
    repeat_slot_id UUID,
    CHECK ((repeat_slot_namespace_id IS NULL) = (repeat_slot_id IS NULL)),
    CHECK ((parent_template_namespace_id, parent_template_id) <> (child_template_namespace_id, child_template_id)),
    UNIQUE (parent_template_namespace_id, parent_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id),
    FOREIGN KEY (repeat_slot_namespace_id, repeat_slot_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    child_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_archived, child_template_organization_namespace_id, child_template_organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_steps IS 'A step runs a published child template inside a parent template. The same child may run in several steps of one parent, told apart by the step name. Steps with equal `position` may run in parallel. A step with a repeat slot runs once for every asset the parent procedure binds to that slot.';
COMMENT ON COLUMN procedure_template_steps.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_steps.id IS 'Identifier of the step.';
COMMENT ON COLUMN procedure_template_steps.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_steps.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_steps.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_steps.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_steps.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_steps.child_template_id IS 'Template the step runs.';
COMMENT ON COLUMN procedure_template_steps.child_template_organization_namespace_id IS 'Namespace of `child_template_organization_id`.';
COMMENT ON COLUMN procedure_template_steps.child_template_organization_id IS 'connetto organization owning the row named by `child_template_id`.';
COMMENT ON COLUMN procedure_template_steps.name IS 'Name, unique within the parent template.';
COMMENT ON COLUMN procedure_template_steps.description IS 'What the step achieves within the parent.';
COMMENT ON COLUMN procedure_template_steps.position IS 'Order of the step. A predecessor sits at a strictly lower position.';
COMMENT ON COLUMN procedure_template_steps.optional IS 'An optional step may be left without a completed procedure.';
COMMENT ON COLUMN procedure_template_steps.repeat_slot_namespace_id IS 'Namespace of `repeat_slot_id`.';
COMMENT ON COLUMN procedure_template_steps.repeat_slot_id IS 'Parent slot whose every bound asset gets its own run of the step.';
COMMENT ON COLUMN procedure_template_steps.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_template_steps.child_template_archived IS 'Archive state of the row named by `child_template_id`.';
CREATE INDEX ON procedure_template_steps (child_template_namespace_id, child_template_id);
CREATE INDEX ON procedure_template_steps (repeat_slot_namespace_id, repeat_slot_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_steps');

CREATE TABLE procedure_template_step_edges (
    predecessor_step_namespace_id UUID NOT NULL,
    predecessor_step_id UUID NOT NULL,
    successor_step_namespace_id UUID NOT NULL,
    successor_step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    predecessor_position INTEGER NOT NULL,
    successor_position INTEGER NOT NULL,
    PRIMARY KEY (predecessor_step_namespace_id, predecessor_step_id, parent_template_namespace_id, parent_template_id, successor_step_namespace_id, successor_step_id, organization_namespace_id, organization_id),
    CHECK (predecessor_position < successor_position),
    FOREIGN KEY (predecessor_step_namespace_id, predecessor_step_id, parent_template_namespace_id, parent_template_id, predecessor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id, successor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_edges IS 'The successor step starts only after the predecessor completes. A predecessor sits at a strictly lower position, so the steps of a parent form a DAG without a recursive check.';
COMMENT ON COLUMN procedure_template_step_edges.predecessor_step_namespace_id IS 'Namespace of `predecessor_step_id`.';
COMMENT ON COLUMN procedure_template_step_edges.predecessor_step_id IS 'Step that completes first.';
COMMENT ON COLUMN procedure_template_step_edges.successor_step_namespace_id IS 'Namespace of `successor_step_id`.';
COMMENT ON COLUMN procedure_template_step_edges.successor_step_id IS 'Step that starts after the predecessor completed.';
COMMENT ON COLUMN procedure_template_step_edges.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_step_edges.parent_template_id IS 'Template both steps belong to.';
COMMENT ON COLUMN procedure_template_step_edges.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_step_edges.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_step_edges.predecessor_position IS 'Position of the predecessor, kept equal by the cascade.';
COMMENT ON COLUMN procedure_template_step_edges.successor_position IS 'Position of the successor, kept equal by the cascade.';
COMMENT ON COLUMN procedure_template_step_edges.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON procedure_template_step_edges (successor_step_namespace_id, successor_step_id);
CREATE INDEX ON procedure_template_step_edges (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_step_edges (parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_edges');

CREATE TABLE procedure_template_slot_bindings (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    child_slot_namespace_id UUID NOT NULL,
    child_slot_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    child_template_organization_namespace_id UUID NOT NULL,
    child_template_organization_id UUID NOT NULL,
    parent_slot_namespace_id UUID NOT NULL,
    parent_slot_id UUID NOT NULL,
    child_asset_model_namespace_id UUID NOT NULL,
    child_asset_model_id UUID NOT NULL,
    parent_asset_model_namespace_id UUID NOT NULL,
    parent_asset_model_id UUID NOT NULL,
    parent_asset_model_organization_namespace_id UUID NOT NULL,
    parent_asset_model_organization_id UUID NOT NULL,
    child_role_id TEXT NOT NULL,
    parent_role_id TEXT NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    PRIMARY KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_slot_namespace_id, child_slot_id, organization_namespace_id, organization_id),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_role_id, organization_namespace_id, organization_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id, asset_model_organization_namespace_id, asset_model_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (child_role_id, parent_role_id) REFERENCES slot_role_pairs (child_role_id, parent_role_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_slot_bindings IS 'Binds a slot of a step''s child template to a slot of the parent template, so the child procedure must use the asset the parent procedure binds there. Two steps bound to one parent slot share that asset. The parent slot may narrow the child slot''s model, and the pair of roles must be admitted by `slot_role_pairs`. A parent slot is produced by at most one child slot and consumed by at most one.';
COMMENT ON COLUMN procedure_template_slot_bindings.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.step_id IS 'Step whose child slot is bound.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_slot_namespace_id IS 'Namespace of `child_slot_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_slot_id IS 'Slot of the step''s child template.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_id IS 'Template the step runs.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_organization_namespace_id IS 'Namespace of `child_template_organization_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_organization_id IS 'connetto organization owning the row named by `child_template_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_slot_namespace_id IS 'Namespace of `parent_slot_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_slot_id IS 'Slot of the parent template that fills the child slot.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_asset_model_namespace_id IS 'Namespace of `child_asset_model_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_asset_model_id IS 'Model of the child slot.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_asset_model_namespace_id IS 'Namespace of `parent_asset_model_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_asset_model_id IS 'Model of the parent slot, equal to or below the child slot''s.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_asset_model_organization_namespace_id IS 'Namespace of `parent_asset_model_organization_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_asset_model_organization_id IS 'connetto organization owning the row named by `parent_asset_model_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_role_id IS 'Role of the child slot.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_role_id IS 'Role of the parent slot.';
COMMENT ON COLUMN procedure_template_slot_bindings.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_slot_bindings.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON procedure_template_slot_bindings (parent_slot_namespace_id, parent_slot_id);
CREATE UNIQUE INDEX procedure_template_slot_bindings_produced_once ON procedure_template_slot_bindings (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
    WHERE child_role_id = 'produced';
CREATE UNIQUE INDEX procedure_template_slot_bindings_consumed_once ON procedure_template_slot_bindings (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
    WHERE child_role_id = 'consumed';
CREATE INDEX ON procedure_template_slot_bindings (child_role_id, parent_role_id);
CREATE INDEX ON procedure_template_slot_bindings (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id);
CREATE INDEX ON procedure_template_slot_bindings (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_slot_bindings (parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_slot_bindings (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slot_bindings');

CREATE TABLE quantity_kinds (
    id TEXT PRIMARY KEY CHECK (id <> '' AND length(id) <= 63),
    unit_symbol TEXT NOT NULL CHECK (unit_symbol <> '' AND length(unit_symbol) <= 63),
    ucum_code TEXT NOT NULL CHECK (ucum_code <> '' AND length(ucum_code) <= 63)
);
COMMENT ON TABLE quantity_kinds IS 'Canonical units for generic numeric parameters.';
COMMENT ON COLUMN quantity_kinds.id IS 'Quantity name.';
COMMENT ON COLUMN quantity_kinds.unit_symbol IS 'Symbol displayed beside a stored value.';
COMMENT ON COLUMN quantity_kinds.ucum_code IS 'UCUM code of the stored unit.';
INSERT INTO quantity_kinds (id, unit_symbol, ucum_code) VALUES
    ('mass', 'kg', 'kg'), ('volume', 'L', 'L'), ('temperature', 'K', 'K'),
    ('pressure', 'Pa', 'Pa'), ('frequency', 'Hz', 'Hz'),
    ('rotational_speed', 'rpm', '{rpm}'), ('duration', 's', 's'), ('ratio', '%', '%');
ALTER TABLE quantity_kinds ENABLE ROW LEVEL SECURITY;
ALTER TABLE quantity_kinds FORCE ROW LEVEL SECURITY;
CREATE POLICY quantity_kinds_select ON quantity_kinds FOR SELECT TO authenticated, bot_installation, delegated USING (true);
REVOKE ALL ON quantity_kinds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON quantity_kinds TO authenticated, bot_installation, delegated;

CREATE TABLE procedure_template_parameters (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    value_kind_id TEXT NOT NULL REFERENCES parameter_value_kinds (id),
    quantity_kind_id TEXT REFERENCES quantity_kinds (id),
    required BOOLEAN NOT NULL DEFAULT FALSE,
    default_number DOUBLE PRECISION CHECK (default_number > '-Infinity'::double precision AND default_number < 'Infinity'::double precision),
    minimum_number DOUBLE PRECISION CONSTRAINT parameter_minimum_number_finite
        CHECK (minimum_number > '-Infinity'::double precision AND minimum_number < 'Infinity'::double precision),
    maximum_number DOUBLE PRECISION CONSTRAINT parameter_maximum_number_finite
        CHECK (maximum_number > '-Infinity'::double precision AND maximum_number < 'Infinity'::double precision),
    default_text TEXT CHECK (default_text <> '' AND length(default_text) <= 8192),
    default_boolean BOOLEAN,
    CONSTRAINT parameter_quantity_kind CHECK ((quantity_kind_id IS NOT NULL) = (value_kind_id = 'number')),
    CONSTRAINT parameter_number_range_kind CHECK (value_kind_id = 'number' OR (minimum_number IS NULL AND maximum_number IS NULL)),
    CONSTRAINT parameter_number_range CHECK (minimum_number <= maximum_number),
    CONSTRAINT parameter_number_default_range CHECK (default_number >= minimum_number AND default_number <= maximum_number),
    CHECK (default_number IS NULL OR value_kind_id = 'number'),
    CHECK (default_text IS NULL OR value_kind_id = 'text'),
    CHECK (default_boolean IS NULL OR value_kind_id = 'boolean'),
    UNIQUE (procedure_template_namespace_id, procedure_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_parameters IS 'A named procedure value with an optional default in its quantity kind''s unit.';
COMMENT ON COLUMN procedure_template_parameters.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_parameters.id IS 'Identifier of the parameter.';
COMMENT ON COLUMN procedure_template_parameters.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_parameters.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_parameters.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_parameters.procedure_template_id IS 'Template declaring the parameter.';
COMMENT ON COLUMN procedure_template_parameters.name IS 'Name, unique within the template.';
COMMENT ON COLUMN procedure_template_parameters.description IS 'Free-text description of what the value means.';
COMMENT ON COLUMN procedure_template_parameters.value_kind_id IS 'Kind of the value, `number`, `text` or `boolean`.';
COMMENT ON COLUMN procedure_template_parameters.quantity_kind_id IS 'Quantity kind fixing the canonical unit of a number.';
COMMENT ON COLUMN procedure_template_parameters.required IS 'Whether a procedure completes only with a value recorded.';
COMMENT ON COLUMN procedure_template_parameters.default_number IS 'Default of a number parameter.';
COMMENT ON COLUMN procedure_template_parameters.minimum_number IS 'Lowest admissible value before a procedure records a deviation.';
COMMENT ON COLUMN procedure_template_parameters.maximum_number IS 'Highest admissible value before a procedure records a deviation.';
COMMENT ON COLUMN procedure_template_parameters.default_text IS 'Default of a text parameter.';
COMMENT ON COLUMN procedure_template_parameters.default_boolean IS 'Default of a boolean parameter.';
COMMENT ON COLUMN procedure_template_parameters.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON procedure_template_parameters (value_kind_id);
CREATE INDEX ON procedure_template_parameters (quantity_kind_id);
INSERT INTO table_names (id) VALUES ('procedure_template_parameters');

CREATE TABLE procedure_template_step_parameters (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parameter_namespace_id UUID NOT NULL,
    parameter_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    child_template_organization_namespace_id UUID NOT NULL,
    child_template_organization_id UUID NOT NULL,
    value_kind_id TEXT NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    number_value DOUBLE PRECISION CHECK (number_value > '-Infinity'::double precision AND number_value < 'Infinity'::double precision),
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 8192),
    boolean_value BOOLEAN,
    PRIMARY KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parameter_namespace_id, parameter_id, organization_namespace_id, organization_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_parameters IS 'The value a parent template fixes for a parameter of a step''s child template, replacing the child''s default in that step.';
COMMENT ON COLUMN procedure_template_step_parameters.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.step_id IS 'Step whose child parameter is fixed.';
COMMENT ON COLUMN procedure_template_step_parameters.parameter_namespace_id IS 'Namespace of `parameter_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.parameter_id IS 'Parameter of the step''s child template.';
COMMENT ON COLUMN procedure_template_step_parameters.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_id IS 'Template the step runs.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_organization_namespace_id IS 'Namespace of `child_template_organization_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_organization_id IS 'connetto organization owning the row named by `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.value_kind_id IS 'Kind of the parameter''s value.';
COMMENT ON COLUMN procedure_template_step_parameters.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_step_parameters.number_value IS 'Value of a number parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.text_value IS 'Value of a text parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.boolean_value IS 'Value of a boolean parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON procedure_template_step_parameters (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_step_parameters (parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_step_parameters (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_parameters');

-- Requires executable steps and complete, ordered slot effects before publication.
CREATE FUNCTION require_publishable_procedure_template(template_namespace_id UUID, template_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    has_steps BOOLEAN := EXISTS (SELECT 1 FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id));
BEGIN
    IF NOT has_steps AND NOT EXISTS (SELECT 1 FROM public.procedure_template_slots slot WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (template_namespace_id, template_id)) THEN
        RAISE EXCEPTION 'procedure template % has neither slots nor steps', template_id USING ERRCODE = 'check_violation';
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
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND step.repeat_slot_id IS NOT NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings binding
              WHERE (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id) AND (binding.parent_slot_namespace_id, binding.parent_slot_id) = (step.repeat_slot_namespace_id, step.repeat_slot_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % repeats a step over a slot the step does not bind', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        JOIN public.procedure_templates child ON (child.namespace_id, child.id) = (step.child_template_namespace_id, step.child_template_id)
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND child.state_id <> 'published'
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step whose template is not published', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
        JOIN public.procedure_template_slots child ON (child.namespace_id, child.id) = (binding.child_slot_namespace_id, binding.child_slot_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
          AND child.minimum_count > CASE WHEN (step.repeat_slot_namespace_id, step.repeat_slot_id) = (parent.namespace_id, parent.id) THEN 1 ELSE parent.maximum_count END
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
        JOIN public.procedure_template_slots child ON (child.namespace_id, child.id) = (binding.child_slot_namespace_id, binding.child_slot_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id) AND binding.child_role_id IN ('produced', 'consumed')
          AND child.maximum_count IS NOT NULL
          AND (parent.maximum_count IS NULL OR child.maximum_count < parent.maximum_count)
    ) THEN
        RAISE EXCEPTION 'procedure template % has a fulfilling child slot with insufficient capacity', template_id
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
REVOKE ALL ON procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT, UPDATE (id) ON procedure_templates TO aps_writer;
REVOKE ALL ON procedure_template_slots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_template_steps FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_template_step_edges FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_template_slot_bindings FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_template_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
REVOKE ALL ON procedure_template_step_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON procedure_template_slots, procedure_template_steps, procedure_template_step_edges, procedure_template_slot_bindings,
    procedure_template_parameters, procedure_template_step_parameters TO aps_writer;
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
CREATE TRIGGER procedure_template_slots_guard AFTER INSERT OR DELETE ON procedure_template_slots
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
CREATE TRIGGER procedure_template_slots_guard_update AFTER UPDATE OF namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, description, asset_model_namespace_id, asset_model_id, role_id, minimum_count, maximum_count, placed_into_slot_namespace_id, placed_into_slot_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id ON procedure_template_slots
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR (OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)
        OR OLD.role_id IS DISTINCT FROM NEW.role_id
        OR OLD.minimum_count IS DISTINCT FROM NEW.minimum_count
        OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count
        OR (OLD.placed_into_slot_namespace_id, OLD.placed_into_slot_id) IS DISTINCT FROM (NEW.placed_into_slot_namespace_id, NEW.placed_into_slot_id)
        OR (OLD.retrieved_from_slot_namespace_id, OLD.retrieved_from_slot_id) IS DISTINCT FROM (NEW.retrieved_from_slot_namespace_id, NEW.retrieved_from_slot_id)) EXECUTE FUNCTION guard_procedure_template_member();
CREATE TRIGGER procedure_template_parameters_guard AFTER INSERT OR DELETE ON procedure_template_parameters
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
CREATE TRIGGER procedure_template_parameters_guard_update AFTER UPDATE OF namespace_id, id, procedure_template_namespace_id, procedure_template_id, name, description, value_kind_id, quantity_kind_id, required, default_number, minimum_number, maximum_number, default_text, default_boolean ON procedure_template_parameters
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.quantity_kind_id IS DISTINCT FROM NEW.quantity_kind_id
        OR OLD.required IS DISTINCT FROM NEW.required
        OR OLD.default_number IS DISTINCT FROM NEW.default_number
        OR OLD.minimum_number IS DISTINCT FROM NEW.minimum_number
        OR OLD.maximum_number IS DISTINCT FROM NEW.maximum_number
        OR OLD.default_text IS DISTINCT FROM NEW.default_text
        OR OLD.default_boolean IS DISTINCT FROM NEW.default_boolean) EXECUTE FUNCTION guard_procedure_template_member();

-- A step's child must be published when the step is added. Published
-- templates never change, so no template can become its own ancestor.
CREATE FUNCTION guard_procedure_template_step() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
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
        RAISE EXCEPTION 'step % runs template %, which is not published', NEW.id, NEW.child_template_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_step() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_step() FROM PUBLIC;
CREATE TRIGGER procedure_template_steps_guard AFTER INSERT OR DELETE ON procedure_template_steps
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step();
CREATE TRIGGER procedure_template_steps_guard_update AFTER UPDATE OF namespace_id, id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, name, description, position, optional, repeat_slot_namespace_id, repeat_slot_id ON procedure_template_steps
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR OLD.position IS DISTINCT FROM NEW.position
        OR OLD.optional IS DISTINCT FROM NEW.optional
        OR (OLD.repeat_slot_namespace_id, OLD.repeat_slot_id) IS DISTINCT FROM (NEW.repeat_slot_namespace_id, NEW.repeat_slot_id)) EXECUTE FUNCTION guard_procedure_template_step();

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
CREATE TRIGGER procedure_template_step_edges_guard AFTER INSERT OR DELETE ON procedure_template_step_edges
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
CREATE TRIGGER procedure_template_step_edges_guard_update AFTER UPDATE OF predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id, predecessor_position, successor_position ON procedure_template_step_edges
    FOR EACH ROW WHEN ((OLD.predecessor_step_namespace_id, OLD.predecessor_step_id) IS DISTINCT FROM (NEW.predecessor_step_namespace_id, NEW.predecessor_step_id)
        OR (OLD.successor_step_namespace_id, OLD.successor_step_id) IS DISTINCT FROM (NEW.successor_step_namespace_id, NEW.successor_step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR OLD.predecessor_position IS DISTINCT FROM NEW.predecessor_position
        OR OLD.successor_position IS DISTINCT FROM NEW.successor_position) EXECUTE FUNCTION guard_procedure_template_step_relation();
CREATE TRIGGER procedure_template_slot_bindings_guard AFTER INSERT OR DELETE ON procedure_template_slot_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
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
CREATE TRIGGER procedure_template_step_parameters_guard AFTER INSERT OR DELETE ON procedure_template_step_parameters
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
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
        SELECT step.child_template_namespace_id, step.child_template_id FROM public.procedure_template_steps step
        JOIN readable ON (readable.namespace_id, readable.id) = (step.parent_template_namespace_id, step.parent_template_id)
        WHERE NOT ((step.organization_namespace_id, step.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
          AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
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

GRANT SELECT, INSERT, UPDATE (name, description, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count, placed_into_slot_namespace_id, placed_into_slot_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id), DELETE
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

GRANT SELECT, INSERT, UPDATE (name, description, position, optional, repeat_slot_namespace_id, repeat_slot_id), DELETE ON procedure_template_steps TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_steps ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_steps FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_steps_select ON procedure_template_steps FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_steps_insert ON procedure_template_steps FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((child_template_organization_namespace_id, child_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (child_template_namespace_id, child_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_update ON procedure_template_steps FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_delete ON procedure_template_steps FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_steps_archived_insert ON procedure_template_steps AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT child_template_archived);
CREATE POLICY procedure_template_steps_archived_update ON procedure_template_steps AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_steps_archived_delete ON procedure_template_steps AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_steps_blocked ON procedure_template_steps AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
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

GRANT SELECT, INSERT, UPDATE (name, description, value_kind_id, quantity_kind_id, required, default_number, minimum_number, maximum_number, default_text, default_boolean), DELETE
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
CREATE TRIGGER procedure_templates_update_audit AFTER UPDATE ON procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_slots_audit AFTER INSERT OR DELETE ON procedure_template_slots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_slots_update_audit AFTER UPDATE ON procedure_template_slots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_steps_audit AFTER INSERT OR DELETE ON procedure_template_steps
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_steps_update_audit AFTER UPDATE ON procedure_template_steps
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_step_edges_audit AFTER INSERT OR DELETE ON procedure_template_step_edges
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_step_edges_update_audit AFTER UPDATE ON procedure_template_step_edges
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_slot_bindings_audit AFTER INSERT OR DELETE ON procedure_template_slot_bindings
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_slot_bindings_update_audit AFTER UPDATE ON procedure_template_slot_bindings
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_parameters_audit AFTER INSERT OR DELETE ON procedure_template_parameters
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_parameters_update_audit AFTER UPDATE ON procedure_template_parameters
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_step_parameters_audit AFTER INSERT OR DELETE ON procedure_template_step_parameters
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER procedure_template_step_parameters_update_audit AFTER UPDATE ON procedure_template_step_parameters
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

CREATE FUNCTION reset_asset_model_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.asset_model_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_asset_model_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_asset_model_archived() FROM PUBLIC;
CREATE TRIGGER procedure_template_slots_asset_model_archive_reset BEFORE UPDATE OF asset_model_namespace_id, asset_model_id ON procedure_template_slots
    FOR EACH ROW WHEN ((OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)) EXECUTE FUNCTION reset_asset_model_archived();
