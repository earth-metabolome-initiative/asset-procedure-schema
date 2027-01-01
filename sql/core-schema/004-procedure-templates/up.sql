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
    is_published BOOLEAN NOT NULL GENERATED ALWAYS AS (state_id <> 'draft') STORED,
    CONSTRAINT procedure_templates_published_key UNIQUE (namespace_id, id, organization_namespace_id, organization_id, is_published),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    previous_version_namespace_id UUID,
    previous_version_id UUID,
    CHECK ((previous_version_namespace_id IS NULL) = (previous_version_id IS NULL)),
    previous_version INTEGER,
    CHECK ((previous_version_id IS NULL) = (version = 1)),
    CHECK ((previous_version_id IS NULL) = (previous_version IS NULL)),
    CHECK (version = previous_version + 1),
    first_version_namespace_id UUID NOT NULL,
    first_version_id UUID NOT NULL,
    CONSTRAINT procedure_templates_first_version_itself CHECK (
        previous_version_id IS NOT NULL OR kind <> 'ownable'::authz.resource_kind
        OR (first_version_namespace_id, first_version_id) = (namespace_id, id)),
    FOREIGN KEY (first_version_namespace_id, first_version_id, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id, name, version, organization_namespace_id, organization_id),
    FOREIGN KEY (previous_version_namespace_id, previous_version_id, project_namespace_id, project_id, name, previous_version, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, project_namespace_id, project_id, name, version, organization_namespace_id, organization_id),
    live_namespace_id UUID NOT NULL,
    live_id UUID NOT NULL,
    live_kind authz.resource_kind NOT NULL GENERATED ALWAYS AS ('ownable'::authz.resource_kind) STORED,
    CONSTRAINT procedure_templates_live_identity CHECK ((kind = 'ownable'::authz.resource_kind) = ((live_namespace_id, live_id) = (namespace_id, id))),
    CONSTRAINT procedure_templates_live_fkey FOREIGN KEY (live_namespace_id, live_id, live_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, live_namespace_id, live_id, project_namespace_id, project_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable'
        CHECK (kind IN ('ownable'::authz.resource_kind, 'fork'::authz.resource_kind, 'savepoint'::authz.resource_kind, 'proposal'::authz.resource_kind,
            'revision'::authz.resource_kind)),
    UNIQUE (namespace_id, id, kind, organization_namespace_id, organization_id),
    previous_version_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (previous_version_namespace_id, previous_version_id, previous_version_archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_templates IS 'A procedure template is the blueprint of a procedure. It declares the slots its assets fill, and, when composite, the steps it runs as other templates. Only a `draft` changes. Publishing freezes it, and a new version is a new draft naming the published one as `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_templates.id IS 'Identifier of the connetto `resource` this template or template copy extends.';
COMMENT ON COLUMN procedure_templates.live_namespace_id IS 'Namespace of `live_id`.';
COMMENT ON COLUMN procedure_templates.live_id IS 'Live template this row copies, the row itself for a live template.';
COMMENT ON COLUMN procedure_templates.live_kind IS 'Constant `ownable`, the resource kind of `live_id`.';
COMMENT ON COLUMN procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_templates.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN procedure_templates.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN procedure_templates.project_id IS 'connetto project holding the live template.';
COMMENT ON COLUMN procedure_templates.table_name_id IS 'Most concrete APS table holding this template.';
COMMENT ON COLUMN procedure_templates.name IS 'Name shared by every version of the template, unique per version among the live templates of the project.';
COMMENT ON COLUMN procedure_templates.description IS 'Free-text description of what the procedure achieves.';
COMMENT ON COLUMN procedure_templates.instruction IS 'Instruction a person follows to perform the procedure.';
COMMENT ON COLUMN procedure_templates.state_id IS 'Lifecycle state, `draft`, `published` or `deprecated`.';
COMMENT ON COLUMN procedure_templates.is_published IS 'Whether this template has been published.';
COMMENT ON COLUMN procedure_templates.version IS 'Version number, one more than the previous version''s.';
COMMENT ON COLUMN procedure_templates.previous_version_namespace_id IS 'Namespace of `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.previous_version_id IS 'Published version this draft revises, absent on the first version.';
COMMENT ON COLUMN procedure_templates.previous_version IS 'Version number of `previous_version_id`.';
COMMENT ON COLUMN procedure_templates.first_version_namespace_id IS 'Namespace of `first_version_id`.';
COMMENT ON COLUMN procedure_templates.first_version_id IS 'First version of the template, the template itself on a first version.';
COMMENT ON COLUMN procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_templates.kind IS 'Resource kind, `ownable` for a live template and the copy kind for a fork, savepoint, proposal or revision.';
COMMENT ON COLUMN procedure_templates.previous_version_archived IS 'Archive state of the row named by `previous_version_id`.';
-- Supports lookups by `previous_version_id` and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedure_templates (previous_version_namespace_id, previous_version_id);
-- Supports lookups by `first_version_id` and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedure_templates (first_version_namespace_id, first_version_id, organization_namespace_id, organization_id);
-- Supports lookups by `state_id` and the foreign key check from `procedure_template_states`.
CREATE INDEX ON procedure_templates (state_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON procedure_templates (table_name_id);
-- Holds the name of each version unique within its project among live templates, which copies repeat.
CREATE UNIQUE INDEX procedure_templates_live_name ON procedure_templates (project_namespace_id, project_id, name, version, organization_namespace_id, organization_id)
    WHERE kind = 'ownable'::authz.resource_kind;
-- Supports listing the copies of a live template and the foreign key check of `live_id`.
CREATE INDEX ON procedure_templates (live_namespace_id, live_id, organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedure_templates', 'procedure_templates');

CREATE TABLE procedure_template_variables (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('procedure_template_variables'::public.table_kind) STORED,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_variables_declaration_owner_fkey
        FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id)
        ON UPDATE CASCADE ON DELETE CASCADE,
    CONSTRAINT procedure_template_variables_declaration_table_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, table_name_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_variables_declaration_archived_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, archived)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    direction_id TEXT NOT NULL REFERENCES variable_directions (id),
    fillable_after_close BOOLEAN NOT NULL DEFAULT FALSE,
    previous_of_variable_namespace_id UUID,
    previous_of_variable_id UUID,
    CHECK ((previous_of_variable_namespace_id IS NULL) = (previous_of_variable_id IS NULL)),
    CONSTRAINT procedure_template_variables_previous_of_variable_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, previous_of_variable_namespace_id, previous_of_variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_variables_template_name_key
        UNIQUE (procedure_template_namespace_id, procedure_template_id, name, organization_namespace_id, organization_id),
    CONSTRAINT procedure_template_variables_direction_key
        UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, direction_id)
);
COMMENT ON TABLE procedure_template_variables IS 'A variable of a template, which each run of the template holds under its name.';
COMMENT ON COLUMN procedure_template_variables.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_variables.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_variables.id IS 'Identifier of the declaration this row specialises.';
COMMENT ON COLUMN procedure_template_variables.table_name_id IS 'Constant `procedure_template_variables`, the table of this row.';
COMMENT ON COLUMN procedure_template_variables.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_variables.procedure_template_id IS 'Template declaring the variable, which owns the declaration.';
COMMENT ON COLUMN procedure_template_variables.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_variables.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_variables.archived IS 'Archive state copied from the declaration this row specialises.';
COMMENT ON COLUMN procedure_template_variables.name IS 'Name of the variable, which the rules of the template read.';
COMMENT ON COLUMN procedure_template_variables.description IS 'What the variable holds.';
COMMENT ON COLUMN procedure_template_variables.direction_id IS 'Whether the variable is an input, an output or local.';
COMMENT ON COLUMN procedure_template_variables.fillable_after_close IS 'Whether the variable may be written once its run closed.';
COMMENT ON COLUMN procedure_template_variables.previous_of_variable_namespace_id IS 'Namespace of `previous_of_variable_id`.';
COMMENT ON COLUMN procedure_template_variables.previous_of_variable_id IS 'Variable of the template whose value on the pass before this variable holds on each pass of a repeated step.';
-- Supports the foreign key check from `variable_directions`.
CREATE INDEX ON procedure_template_variables (direction_id);
-- Supports lookups by `previous_of_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_variables (previous_of_variable_namespace_id, previous_of_variable_id, procedure_template_namespace_id, procedure_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_variables');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES
    ('procedure_template_variables', 'value_declarations'), ('procedure_template_variables', 'procedure_template_variables');

CREATE FUNCTION check_previous_variable() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    root JSONB := to_jsonb(NEW);
    template_namespace_id UUID := coalesce(root ->> 'procedure_template_namespace_id', root ->> 'owner_namespace_id')::uuid;
    template_id UUID := coalesce(root ->> 'procedure_template_id', root ->> 'owner_id')::uuid;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_variables variable
        JOIN public.procedure_template_variables previous
          ON (previous.procedure_template_namespace_id, previous.procedure_template_id, previous.namespace_id, previous.id)
           = (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.previous_of_variable_namespace_id, variable.previous_of_variable_id)
        JOIN public.value_declarations declaration
          ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
           = (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
        JOIN public.value_declarations previous_declaration
          ON (previous_declaration.owner_namespace_id, previous_declaration.owner_id, previous_declaration.namespace_id, previous_declaration.id)
           = (previous.procedure_template_namespace_id, previous.procedure_template_id, previous.namespace_id, previous.id)
        WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
          AND ((variable.namespace_id, variable.id) = (NEW.namespace_id, NEW.id)
            OR (previous.namespace_id, previous.id) = (NEW.namespace_id, NEW.id))
          AND declaration.value_kind_id <> previous_declaration.value_kind_id
    ) THEN
        RAISE EXCEPTION 'previous variable kind differs' USING ERRCODE = '23514';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_variables variable
        JOIN public.procedure_template_variables previous
          ON (previous.procedure_template_namespace_id, previous.procedure_template_id, previous.namespace_id, previous.id)
           = (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.previous_of_variable_namespace_id, variable.previous_of_variable_id)
        WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
          AND ((variable.namespace_id, variable.id) = (NEW.namespace_id, NEW.id)
            OR (previous.namespace_id, previous.id) = (NEW.namespace_id, NEW.id))
          AND (previous.direction_id = 'input' OR (variable.namespace_id, variable.id) = (previous.namespace_id, previous.id))
    ) THEN
        RAISE EXCEPTION 'previous variable is an input or itself' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;
REVOKE EXECUTE ON FUNCTION check_previous_variable() FROM PUBLIC;
CREATE TRIGGER procedure_template_variables_previous
    AFTER INSERT OR UPDATE ON procedure_template_variables
    FOR EACH ROW EXECUTE FUNCTION check_previous_variable();
CREATE TRIGGER value_declarations_previous
    AFTER UPDATE OF value_kind_id ON value_declarations
    FOR EACH ROW EXECUTE FUNCTION check_previous_variable();

CREATE TABLE procedure_template_rules (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    expression TEXT NOT NULL CHECK (expression <> '' AND length(expression) <= 8192),
    UNIQUE (procedure_template_namespace_id, procedure_template_id, namespace_id, id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_rules IS 'A rule of a template, a boolean expression read in the frame of a run of that template.';
COMMENT ON COLUMN procedure_template_rules.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_rules.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_rules.id IS 'Identifier of the rule.';
COMMENT ON COLUMN procedure_template_rules.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_rules.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_rules.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_rules.procedure_template_id IS 'Template whose frame the rule reads.';
COMMENT ON COLUMN procedure_template_rules.expression IS 'Text of the rule.';
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_rules (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_slots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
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
    maximum_bounded BOOLEAN NOT NULL GENERATED ALWAYS AS (maximum_count IS NOT NULL) STORED,
    CONSTRAINT procedure_template_slots_limits_key
        UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, minimum_count, maximum_bounded),
    CONSTRAINT procedure_template_slots_maximum_key
        UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, maximum_count),
    shortfall_fails BOOLEAN NOT NULL DEFAULT TRUE,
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
COMMENT ON COLUMN procedure_template_slots.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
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
COMMENT ON COLUMN procedure_template_slots.maximum_bounded IS 'Whether `maximum_count` bounds the number of assets.';
COMMENT ON COLUMN procedure_template_slots.shortfall_fails IS 'Whether a run left with fewer assets than `minimum_count`, once some failed, fails as a whole. Otherwise its performer binds another asset or goes on with fewer and a note.';
COMMENT ON COLUMN procedure_template_slots.placed_into_slot_namespace_id IS 'Namespace of `placed_into_slot_id`.';
COMMENT ON COLUMN procedure_template_slots.placed_into_slot_id IS 'Slot whose assets hold this slot''s assets once the procedure completes.';
COMMENT ON COLUMN procedure_template_slots.retrieved_from_slot_namespace_id IS 'Namespace of `retrieved_from_slot_id`.';
COMMENT ON COLUMN procedure_template_slots.retrieved_from_slot_id IS 'Slot whose assets held this slot''s assets until the procedure took them out.';
COMMENT ON COLUMN procedure_template_slots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_template_slots.asset_model_archived IS 'Archive state of the row named by `asset_model_id`.';
-- Supports lookups by `asset_model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON procedure_template_slots (asset_model_namespace_id, asset_model_id);
-- Supports lookups by `role_id` and the foreign key check from `slot_roles`.
CREATE INDEX ON procedure_template_slots (role_id);
-- Supports lookups by `placed_into_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slots (placed_into_slot_namespace_id, placed_into_slot_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `retrieved_from_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slots (retrieved_from_slot_namespace_id, retrieved_from_slot_id, procedure_template_namespace_id, procedure_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slots');

CREATE TABLE procedure_template_steps (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    position INTEGER NOT NULL CHECK (position >= 0),
    optional BOOLEAN NOT NULL DEFAULT FALSE,
    flow_slot_namespace_id UUID,
    flow_slot_id UUID,
    CHECK ((flow_slot_namespace_id IS NULL) = (flow_slot_id IS NULL)),
    for_each_variable_namespace_id UUID,
    for_each_variable_id UUID,
    CHECK ((for_each_variable_namespace_id IS NULL) = (for_each_variable_id IS NULL)),
    CONSTRAINT procedure_template_steps_one_sample_source CHECK (flow_slot_id IS NULL OR for_each_variable_id IS NULL),
    for_each_variable_value_kind_id TEXT GENERATED ALWAYS AS (CASE WHEN for_each_variable_id IS NOT NULL THEN 'asset_collection' END) STORED,
    for_each_variable_storage_id public.value_storage GENERATED ALWAYS AS (CASE WHEN for_each_variable_id IS NOT NULL THEN 'asset_collection'::public.value_storage END) STORED,
    CONSTRAINT procedure_template_steps_for_each_variable_fkey FOREIGN KEY (parent_template_namespace_id, parent_template_id, for_each_variable_namespace_id, for_each_variable_id, for_each_variable_value_kind_id, for_each_variable_storage_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id) DEFERRABLE INITIALLY DEFERRED,
    repeated BOOLEAN NOT NULL DEFAULT FALSE,
    decision_rule_namespace_id UUID,
    decision_rule_id UUID,
    CHECK ((decision_rule_namespace_id IS NULL) = (decision_rule_id IS NULL)),
    CONSTRAINT procedure_template_steps_decision_rule_repeated CHECK (decision_rule_id IS NULL OR repeated),
    CONSTRAINT procedure_template_steps_decision_rule_fkey FOREIGN KEY (decision_rule_namespace_id, decision_rule_id, parent_template_namespace_id, parent_template_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_template_rules (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    failure_rule_namespace_id UUID,
    failure_rule_id UUID,
    CHECK ((failure_rule_namespace_id IS NULL) = (failure_rule_id IS NULL)),
    CONSTRAINT procedure_template_steps_failure_rule_for_each CHECK (failure_rule_id IS NULL OR for_each_variable_id IS NOT NULL),
    CONSTRAINT procedure_template_steps_failure_rule_fkey FOREIGN KEY (failure_rule_namespace_id, failure_rule_id, parent_template_namespace_id, parent_template_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_template_rules (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    decision_overridable BOOLEAN NOT NULL DEFAULT TRUE,
    waits_for_batch BOOLEAN NOT NULL DEFAULT TRUE,
    blocking BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (parent_template_namespace_id, parent_template_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, for_each_variable_value_kind_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id),
    FOREIGN KEY (flow_slot_namespace_id, flow_slot_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_steps IS 'A step runs a published child template inside a parent template, one of its alternatives. The same child may run in several steps of one parent, told apart by the step name. Steps with equal `position` may run in parallel. A step with a flow slot partitions the assets the parent binds there among its runs, and decides per asset whether a repeated step runs again.';
COMMENT ON COLUMN procedure_template_steps.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_steps.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_steps.id IS 'Identifier of the step.';
COMMENT ON COLUMN procedure_template_steps.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_steps.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_steps.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_steps.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_steps.name IS 'Name, unique within the parent template.';
COMMENT ON COLUMN procedure_template_steps.description IS 'What the step achieves within the parent.';
COMMENT ON COLUMN procedure_template_steps.position IS 'Suggested order of the step. A predecessor sits at a strictly lower position.';
COMMENT ON COLUMN procedure_template_steps.optional IS 'An optional step may be left without a completed procedure.';
COMMENT ON COLUMN procedure_template_steps.flow_slot_namespace_id IS 'Namespace of `flow_slot_id`.';
COMMENT ON COLUMN procedure_template_steps.flow_slot_id IS 'Parent slot whose assets flow through the step, each bound by one run of the step at a time, and up to the bound child slot''s maximum per run.';
COMMENT ON COLUMN procedure_template_steps.for_each_variable_namespace_id IS 'Namespace of `for_each_variable_id`.';
COMMENT ON COLUMN procedure_template_steps.for_each_variable_id IS 'Collection variable of the parent template whose assets run the step, one sample or one load per run.';
COMMENT ON COLUMN procedure_template_steps.for_each_variable_value_kind_id IS 'Kind of `for_each_variable_id`, `asset_collection` where it is named.';
COMMENT ON COLUMN procedure_template_steps.for_each_variable_storage_id IS 'Storage of `for_each_variable_id`, `asset_collection` where it is named.';
COMMENT ON COLUMN procedure_template_steps.repeated IS 'Whether every asset runs the step again until a decision says done.';
COMMENT ON COLUMN procedure_template_steps.decision_rule_namespace_id IS 'Namespace of `decision_rule_id`.';
COMMENT ON COLUMN procedure_template_steps.decision_rule_id IS 'Rule true when an asset runs the step again. The device evaluates it and proposes the decision.';
COMMENT ON COLUMN procedure_template_steps.failure_rule_namespace_id IS 'Namespace of `failure_rule_id`.';
COMMENT ON COLUMN procedure_template_steps.failure_rule_id IS 'Rule true when a sample ready at the step fails there. The device evaluates it and proposes the failure decision.';
COMMENT ON COLUMN procedure_template_steps.decision_overridable IS 'Whether the performer may decide otherwise than the rule proposes.';
COMMENT ON COLUMN procedure_template_steps.waits_for_batch IS 'Whether a run starts only once every asset of the batch closed at the predecessor steps, instead of each asset as it arrives.';
COMMENT ON COLUMN procedure_template_steps.blocking IS 'Whether the parent completes only once the step closed.';
COMMENT ON COLUMN procedure_template_steps.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `flow_slot_id` and `parent_template_id`, and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_steps (flow_slot_namespace_id, flow_slot_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `for_each_variable_id` and the foreign key check from `value_declarations`.
CREATE INDEX ON procedure_template_steps (for_each_variable_namespace_id, for_each_variable_id, parent_template_namespace_id, parent_template_id);
-- Supports the foreign key check from `procedure_template_rules` of `decision_rule_id`.
CREATE INDEX ON procedure_template_steps (decision_rule_namespace_id, decision_rule_id, parent_template_namespace_id, parent_template_id);
-- Supports the foreign key check from `procedure_template_rules` of `failure_rule_id`.
CREATE INDEX ON procedure_template_steps (failure_rule_namespace_id, failure_rule_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_steps');

CREATE TABLE procedure_template_step_alternatives (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    child_template_organization_namespace_id UUID NOT NULL,
    child_template_organization_id UUID NOT NULL,
    child_template_is_published BOOLEAN NOT NULL GENERATED ALWAYS AS (TRUE) STORED,
    CONSTRAINT procedure_template_step_alternatives_child_published_fkey
        FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, child_template_is_published)
        REFERENCES procedure_templates (namespace_id, id, organization_namespace_id, organization_id, is_published),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    rule_namespace_id UUID,
    rule_id UUID,
    CONSTRAINT procedure_template_step_alternatives_rule_pair CHECK ((rule_namespace_id IS NULL) = (rule_id IS NULL)),
    CONSTRAINT procedure_template_step_alternatives_rule_fkey FOREIGN KEY (rule_namespace_id, rule_id, parent_template_namespace_id, parent_template_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_template_rules (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, child_template_namespace_id, child_template_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id),
    UNIQUE (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id),
    CHECK ((parent_template_namespace_id, parent_template_id) <> (child_template_namespace_id, child_template_id)),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    child_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (child_template_namespace_id, child_template_id, child_template_archived, child_template_organization_namespace_id, child_template_organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_alternatives IS 'A child template a step may run. A run of the step runs one alternative, the first in `position` order whose rule holds, or the one its performer chooses. The last alternative carries no rule.';
COMMENT ON COLUMN procedure_template_step_alternatives.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_step_alternatives.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.step_id IS 'Step offering the alternative.';
COMMENT ON COLUMN procedure_template_step_alternatives.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_id IS 'Template the alternative runs.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_is_published IS 'Requires a callee that has been published.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_organization_namespace_id IS 'Namespace of `child_template_organization_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_organization_id IS 'connetto organization owning the row named by `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_step_alternatives.position IS 'Order in which the alternatives'' rules are tried.';
COMMENT ON COLUMN procedure_template_step_alternatives.rule_namespace_id IS 'Namespace of `rule_id`.';
COMMENT ON COLUMN procedure_template_step_alternatives.rule_id IS 'Rule choosing this alternative when it holds.';
COMMENT ON COLUMN procedure_template_step_alternatives.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedure_template_step_alternatives.child_template_archived IS 'Archive state of the row named by `child_template_id`.';
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_alternatives (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `child_template_id` and `child_template_archived`, and the foreign key check from `procedure_templates`.
CREATE INDEX ON procedure_template_step_alternatives (child_template_namespace_id, child_template_id, child_template_archived);
-- Supports the foreign key check from `procedure_template_rules`.
CREATE INDEX ON procedure_template_step_alternatives (rule_namespace_id, rule_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_alternatives');

CREATE TABLE procedure_template_step_edges (
    predecessor_step_namespace_id UUID NOT NULL,
    predecessor_step_id UUID NOT NULL,
    successor_step_namespace_id UUID NOT NULL,
    successor_step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    predecessor_position INTEGER NOT NULL,
    successor_position INTEGER NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id, successor_step_id),
    CONSTRAINT procedure_template_step_edges_position_order CHECK (predecessor_position < successor_position),
    FOREIGN KEY (predecessor_step_namespace_id, predecessor_step_id, parent_template_namespace_id, parent_template_id, predecessor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id, successor_position, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, position, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_edges IS 'The successor step starts only after the predecessor completes. A predecessor sits at a strictly lower position, so the steps of a parent form a DAG without a recursive check.';
COMMENT ON COLUMN procedure_template_step_edges.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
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
-- Supports lookups by `successor_step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_template_step_edges (successor_step_namespace_id, successor_step_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_edges (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_edges');

CREATE TABLE procedure_template_step_time_limits (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    from_step_namespace_id UUID NOT NULL,
    from_step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, from_step_namespace_id, from_step_id),
    step_value_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('asset_collection') STORED,
    CONSTRAINT procedure_template_step_time_limits_for_each FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, step_value_kind_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, for_each_variable_value_kind_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_step_time_limits_from_step_fkey FOREIGN KEY (from_step_namespace_id, from_step_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    duration_variable_namespace_id UUID NOT NULL,
    duration_variable_id UUID NOT NULL,
    CONSTRAINT procedure_template_step_time_limits_duration_variable_fkey FOREIGN KEY (parent_template_namespace_id, parent_template_id, duration_variable_namespace_id, duration_variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_time_limits IS 'How long after an earlier step a sample may start a step. A passed limit proposes the failure of the sample and refuses nothing.';
COMMENT ON COLUMN procedure_template_step_time_limits.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_step_time_limits.step_id IS 'Step whose start is limited, one that iterates samples.';
COMMENT ON COLUMN procedure_template_step_time_limits.from_step_namespace_id IS 'Namespace of `from_step_id`.';
COMMENT ON COLUMN procedure_template_step_time_limits.from_step_id IS 'Earlier step whose completed run starts the clock of a sample.';
COMMENT ON COLUMN procedure_template_step_time_limits.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_step_time_limits.parent_template_id IS 'Template both steps and the duration belong to.';
COMMENT ON COLUMN procedure_template_step_time_limits.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_step_time_limits.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_step_time_limits.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_step_time_limits.step_value_kind_id IS 'Value kind the limited step iterates, always a collection of assets.';
COMMENT ON COLUMN procedure_template_step_time_limits.duration_variable_namespace_id IS 'Namespace of `duration_variable_id`.';
COMMENT ON COLUMN procedure_template_step_time_limits.duration_variable_id IS 'Variable holding the duration, a number of the quantity kind `duration`.';
COMMENT ON COLUMN procedure_template_step_time_limits.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_template_step_time_limits (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `from_step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_template_step_time_limits (from_step_namespace_id, from_step_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `duration_variable_id` and the foreign key check from `value_declarations`.
CREATE INDEX ON procedure_template_step_time_limits (duration_variable_namespace_id, duration_variable_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_time_limits (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_time_limits');

CREATE TABLE procedure_template_slot_bindings (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    child_slot_namespace_id UUID NOT NULL,
    child_slot_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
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
    child_minimum_count INTEGER NOT NULL,
    child_maximum_count INTEGER,
    child_maximum_bounded BOOLEAN NOT NULL GENERATED ALWAYS AS (child_maximum_count IS NOT NULL) STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, child_slot_namespace_id, child_slot_id),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id),
    CONSTRAINT procedure_template_slot_bindings_child_limits_fkey FOREIGN KEY (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id,
        child_template_organization_namespace_id, child_template_organization_id, child_minimum_count, child_maximum_bounded)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id,
            minimum_count, maximum_bounded),
    CONSTRAINT procedure_template_slot_bindings_child_maximum_fkey FOREIGN KEY (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id,
        child_template_organization_namespace_id, child_template_organization_id, child_maximum_count)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id,
            maximum_count),
    FOREIGN KEY (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id, parent_asset_model_namespace_id, parent_asset_model_id, parent_role_id, organization_namespace_id, organization_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id, asset_model_organization_namespace_id, asset_model_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_organization_namespace_id, parent_asset_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (child_role_id, parent_role_id) REFERENCES slot_role_pairs (child_role_id, parent_role_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_slot_bindings IS 'Binds a slot of a step alternative''s child template to a slot of the parent template, so the child procedure must use the asset the parent procedure binds there. Two steps bound to one parent slot share that asset. The parent slot may narrow the child slot''s model, and the pair of roles must be admitted by `slot_role_pairs`. Publication admits one step producing a parent slot and one consuming it, through one child slot of each alternative.';
COMMENT ON COLUMN procedure_template_slot_bindings.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_slot_bindings.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.step_id IS 'Step whose child slot is bound.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_slot_namespace_id IS 'Namespace of `child_slot_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_slot_id IS 'Slot of the step''s child template.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_template_id IS 'Alternative of the step whose slot is bound.';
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
COMMENT ON COLUMN procedure_template_slot_bindings.child_minimum_count IS 'Fewest assets the child slot binds, copied from it.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_maximum_count IS 'Most assets the child slot binds, copied from it. NULL leaves the number unbounded.';
COMMENT ON COLUMN procedure_template_slot_bindings.child_maximum_bounded IS 'Whether `child_maximum_count` bounds the number of assets.';
COMMENT ON COLUMN procedure_template_slot_bindings.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_slot_bindings.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_slot_bindings.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `parent_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slot_bindings (parent_slot_namespace_id, parent_slot_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `child_role_id` and `parent_role_id`, and the foreign key check from `slot_role_pairs`.
CREATE INDEX ON procedure_template_slot_bindings (child_role_id, parent_role_id);
-- Supports lookups by `child_slot_id`, `child_template_id`, `child_asset_model_id` and `child_role_id`, and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_template_slot_bindings (child_slot_namespace_id, child_slot_id, child_template_namespace_id, child_template_id, child_asset_model_namespace_id, child_asset_model_id, child_role_id);
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_slot_bindings (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parent_asset_model_id` and `child_asset_model_id`, and the foreign key check from `asset_model_ancestors`.
CREATE INDEX ON procedure_template_slot_bindings (parent_asset_model_namespace_id, parent_asset_model_id, child_asset_model_namespace_id, child_asset_model_id);
-- Supports lookups by `step_id`, `parent_template_id`, `child_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_slot_bindings (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedure_template_slot_bindings');

CREATE TABLE procedure_template_parameters (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    value_kind_id TEXT NOT NULL REFERENCES parameter_value_kinds (id),
    quantity_kind_id TEXT REFERENCES quantity_kinds (id),
    required BOOLEAN NOT NULL DEFAULT FALSE,
    fillable_after_close BOOLEAN NOT NULL DEFAULT FALSE,
    default_number DOUBLE PRECISION CHECK (default_number > '-Infinity'::double precision AND default_number < 'Infinity'::double precision),
    minimum_number DOUBLE PRECISION CONSTRAINT parameter_minimum_number_finite
        CHECK (minimum_number > '-Infinity'::double precision AND minimum_number < 'Infinity'::double precision),
    maximum_number DOUBLE PRECISION CONSTRAINT parameter_maximum_number_finite
        CHECK (maximum_number > '-Infinity'::double precision AND maximum_number < 'Infinity'::double precision),
    default_text TEXT CHECK (default_text <> '' AND length(default_text) <= 8192),
    default_boolean BOOLEAN,
    range_enforcement_id TEXT NOT NULL DEFAULT 'guideline' REFERENCES range_enforcements (id),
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
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_parameters IS 'A named procedure value with an optional default in its quantity kind''s unit.';
COMMENT ON COLUMN procedure_template_parameters.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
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
COMMENT ON COLUMN procedure_template_parameters.fillable_after_close IS 'Whether a completed procedure still accepts the value, which arrives after the run, as a laboratory result does.';
COMMENT ON COLUMN procedure_template_parameters.default_number IS 'Default of a number parameter.';
COMMENT ON COLUMN procedure_template_parameters.minimum_number IS 'Lowest admissible value before a procedure records a deviation.';
COMMENT ON COLUMN procedure_template_parameters.maximum_number IS 'Highest admissible value before a procedure records a deviation.';
COMMENT ON COLUMN procedure_template_parameters.default_text IS 'Default of a text parameter.';
COMMENT ON COLUMN procedure_template_parameters.default_boolean IS 'Default of a boolean parameter.';
COMMENT ON COLUMN procedure_template_parameters.range_enforcement_id IS 'How the range binds a run, `strict` or `guideline`. A value outside a strict range needs its reason before the run completes, and one outside a guideline range is a deviation.';
COMMENT ON COLUMN procedure_template_parameters.tolerance_percentage IS 'Percentage of the instructed value by which a recorded number may differ from it before the run records a deviation. Without one, any difference is a deviation.';
COMMENT ON COLUMN procedure_template_parameters.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `value_kind_id` and the foreign key check from `parameter_value_kinds`.
CREATE INDEX ON procedure_template_parameters (value_kind_id);
-- Supports lookups by `quantity_kind_id` and the foreign key check from `quantity_kinds`.
CREATE INDEX ON procedure_template_parameters (quantity_kind_id);
-- Supports lookups by `range_enforcement_id` and the foreign key check from `range_enforcements`.
CREATE INDEX ON procedure_template_parameters (range_enforcement_id);
INSERT INTO table_names (id) VALUES ('procedure_template_parameters');

CREATE TABLE procedure_template_step_parameters (
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parameter_namespace_id UUID NOT NULL,
    parameter_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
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
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, parameter_namespace_id, parameter_id),
    CHECK ((number_value IS NOT NULL) = (value_kind_id = 'number')),
    CHECK ((text_value IS NOT NULL) = (value_kind_id = 'text')),
    CHECK ((boolean_value IS NOT NULL) = (value_kind_id = 'boolean')),
    FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id, child_template_organization_namespace_id, child_template_organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id, child_template_organization_namespace_id, child_template_organization_id)
        REFERENCES procedure_template_parameters (namespace_id, id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, archived, organization_namespace_id, organization_id) REFERENCES procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_step_parameters IS 'The value a parent template fixes for a parameter of a step alternative''s child template, replacing the child''s default in that step.';
COMMENT ON COLUMN procedure_template_step_parameters.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_step_parameters.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.step_id IS 'Step whose child parameter is fixed.';
COMMENT ON COLUMN procedure_template_step_parameters.parameter_namespace_id IS 'Namespace of `parameter_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.parameter_id IS 'Parameter of the step''s child template.';
COMMENT ON COLUMN procedure_template_step_parameters.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_id IS 'Alternative of the step declaring the parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_organization_namespace_id IS 'Namespace of `child_template_organization_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.child_template_organization_id IS 'connetto organization owning the row named by `child_template_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.value_kind_id IS 'Kind of the parameter''s value.';
COMMENT ON COLUMN procedure_template_step_parameters.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_step_parameters.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_step_parameters.number_value IS 'Value of a number parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.text_value IS 'Value of a text parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.boolean_value IS 'Value of a boolean parameter.';
COMMENT ON COLUMN procedure_template_step_parameters.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `organization_id` and `parent_template_id`, and the foreign key check from `resources`.
CREATE INDEX ON procedure_template_step_parameters (organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `parameter_id`, `child_template_id` and `value_kind_id`, and the foreign key check from `procedure_template_parameters`.
CREATE INDEX ON procedure_template_step_parameters (parameter_namespace_id, parameter_id, child_template_namespace_id, child_template_id, value_kind_id);
-- Supports lookups by `step_id`, `parent_template_id`, `child_template_id` and `organization_id`, and the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_step_parameters (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedure_template_step_parameters');

CREATE TABLE procedure_template_property_variables (
    variable_namespace_id UUID NOT NULL,
    variable_id UUID NOT NULL,
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    PRIMARY KEY (resource_namespace_id, resource_id, variable_namespace_id, variable_id),
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (resource_namespace_id, resource_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    value_kind_id TEXT NOT NULL,
    unit_text TEXT NOT NULL DEFAULT '',
    CONSTRAINT procedure_template_property_variables_variable_fkey FOREIGN KEY (resource_namespace_id, resource_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id, value_kind_id, unit_text)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id, unit_text)
        ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    asset_variable_namespace_id UUID NOT NULL,
    asset_variable_id UUID NOT NULL,
    asset_variable_kind_id TEXT NOT NULL,
    CONSTRAINT procedure_template_property_variables_asset_variable_kind CHECK (asset_variable_kind_id IN ('asset', 'asset_model')),
    CONSTRAINT procedure_template_property_variables_asset_variable_fkey FOREIGN KEY (resource_namespace_id, resource_id, asset_variable_namespace_id, asset_variable_id, organization_namespace_id, organization_id, asset_variable_kind_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id) DEFERRABLE INITIALLY DEFERRED,
    property_model_namespace_id UUID NOT NULL,
    property_model_id UUID NOT NULL,
    property_namespace_id UUID NOT NULL,
    property_id UUID NOT NULL,
    CONSTRAINT procedure_template_property_variables_property_fkey FOREIGN KEY (property_model_namespace_id, property_model_id, property_namespace_id, property_id, value_kind_id, unit_text)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, unit_text) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_property_variables_property_declaration_fkey FOREIGN KEY (property_model_namespace_id, property_model_id, property_namespace_id, property_id)
        REFERENCES model_property_declarations (model_namespace_id, model_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    writes BOOLEAN NOT NULL DEFAULT FALSE,
    reading_direction_id TEXT GENERATED ALWAYS AS (CASE WHEN NOT writes THEN 'local' END) STORED,
    CONSTRAINT procedure_template_property_variables_reading_direction_fkey FOREIGN KEY (variable_namespace_id, variable_id, resource_namespace_id, resource_id, organization_namespace_id, organization_id, reading_direction_id)
        REFERENCES procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, direction_id) DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_property_variables IS 'A variable of a template that reads or writes a property of the model or the asset another variable of that template holds.';
COMMENT ON COLUMN procedure_template_property_variables.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_property_variables.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_template_property_variables.variable_id IS 'Variable reading or writing the property.';
COMMENT ON COLUMN procedure_template_property_variables.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN procedure_template_property_variables.resource_id IS 'Template owning both variables.';
COMMENT ON COLUMN procedure_template_property_variables.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_property_variables.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_property_variables.asset_variable_namespace_id IS 'Namespace of `asset_variable_id`.';
COMMENT ON COLUMN procedure_template_property_variables.asset_variable_id IS 'Variable holding the model or the asset whose property is read.';
COMMENT ON COLUMN procedure_template_property_variables.property_model_namespace_id IS 'Namespace of `property_model_id`.';
COMMENT ON COLUMN procedure_template_property_variables.property_model_id IS 'Model declaring the property `property_id`.';
COMMENT ON COLUMN procedure_template_property_variables.property_namespace_id IS 'Namespace of `property_id`.';
COMMENT ON COLUMN procedure_template_property_variables.property_id IS 'Property declaration the variable reads or writes.';
COMMENT ON COLUMN procedure_template_property_variables.writes IS 'Whether the run writes the property of its asset.';
COMMENT ON COLUMN procedure_template_property_variables.value_kind_id IS 'Kind of the variable and of the property.';
COMMENT ON COLUMN procedure_template_property_variables.unit_text IS 'Unit of the variable and of the property, empty where they name none.';
COMMENT ON COLUMN procedure_template_property_variables.asset_variable_kind_id IS 'Kind of `asset_variable_id`, copied from it.';
COMMENT ON COLUMN procedure_template_property_variables.reading_direction_id IS 'Constant `local` where the variable reads the property.';
-- Supports lookups by `asset_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_property_variables (asset_variable_namespace_id, asset_variable_id, resource_namespace_id, resource_id);
-- Supports lookups by `property_id` and the foreign key check from `model_property_declarations`.
CREATE INDEX ON procedure_template_property_variables (property_model_namespace_id, property_model_id, property_namespace_id, property_id);
-- Supports lookups by `resource_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_property_variables (resource_namespace_id, resource_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_call_bindings (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    child_template_organization_namespace_id UUID NOT NULL,
    child_template_organization_id UUID NOT NULL,
    CONSTRAINT procedure_template_call_bindings_alternative_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
        child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id,
        organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
            child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id,
            organization_id) DEFERRABLE INITIALLY DEFERRED,
    child_variable_namespace_id UUID NOT NULL,
    child_variable_id UUID NOT NULL,
    child_value_kind_id TEXT NOT NULL,
    parent_value_kind_id TEXT NOT NULL,
    binds_element BOOLEAN NOT NULL GENERATED ALWAYS AS (child_value_kind_id = 'asset' AND parent_value_kind_id = 'asset_collection') STORED,
    batch_asset_model_namespace_id UUID,
    batch_asset_model_id UUID,
    batch_asset_model_organization_namespace_id UUID,
    batch_asset_model_organization_id UUID,
    element_asset_model_namespace_id UUID GENERATED ALWAYS AS (
        CASE WHEN child_value_kind_id = 'asset' AND parent_value_kind_id = 'asset_collection' THEN child_asset_model_namespace_id END) STORED,
    element_asset_model_id UUID GENERATED ALWAYS AS (
        CASE WHEN child_value_kind_id = 'asset' AND parent_value_kind_id = 'asset_collection' THEN child_asset_model_id END) STORED,
    CONSTRAINT procedure_template_call_bindings_batch_presence CHECK (
        binds_element = (batch_asset_model_namespace_id IS NOT NULL)
        AND binds_element = (batch_asset_model_id IS NOT NULL)
        AND binds_element = (batch_asset_model_organization_namespace_id IS NOT NULL)
        AND binds_element = (batch_asset_model_organization_id IS NOT NULL)
        AND (NOT binds_element OR child_has_asset_model)),
    CONSTRAINT procedure_template_call_bindings_child_kind_fkey
        FOREIGN KEY (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id, child_template_organization_namespace_id, child_template_organization_id, child_value_kind_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_call_bindings_parent_kind_fkey
        FOREIGN KEY (parent_template_namespace_id, parent_template_id, parent_variable_namespace_id, parent_variable_id, organization_namespace_id, organization_id, parent_value_kind_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_call_bindings_batch_model_fkey
        FOREIGN KEY (parent_template_namespace_id, parent_template_id, parent_variable_namespace_id, parent_variable_id, organization_namespace_id, organization_id, batch_asset_model_namespace_id, batch_asset_model_id, batch_asset_model_organization_namespace_id, batch_asset_model_organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id,
            asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_call_bindings_batch_ancestor_fkey
        FOREIGN KEY (batch_asset_model_namespace_id, batch_asset_model_id, element_asset_model_namespace_id, element_asset_model_id,
            batch_asset_model_organization_namespace_id, batch_asset_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id,
            organization_namespace_id, organization_id) MATCH FULL,
    child_has_asset_model BOOLEAN NOT NULL,
    child_has_role BOOLEAN NOT NULL,
    child_asset_model_namespace_id UUID,
    child_asset_model_id UUID,
    child_role_id TEXT,
    CONSTRAINT procedure_template_call_bindings_child_model_presence
        CHECK (child_has_asset_model = (child_asset_model_namespace_id IS NOT NULL) AND child_has_asset_model = (child_asset_model_id IS NOT NULL)),
    CONSTRAINT procedure_template_call_bindings_child_role_presence CHECK (child_has_role = (child_role_id IS NOT NULL)),
    CONSTRAINT procedure_template_call_bindings_child_presence_fkey
        FOREIGN KEY (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id, child_template_organization_namespace_id, child_template_organization_id, child_has_asset_model, child_has_role)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, has_asset_model, has_role)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_call_bindings_child_model_fkey
        FOREIGN KEY (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id, child_template_organization_namespace_id, child_template_organization_id, child_asset_model_namespace_id, child_asset_model_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, asset_model_namespace_id, asset_model_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_call_bindings_child_role_fkey
        FOREIGN KEY (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id, child_template_organization_namespace_id, child_template_organization_id, child_role_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, role_id)
        DEFERRABLE INITIALLY DEFERRED,
    child_direction_id TEXT NOT NULL,
    CONSTRAINT procedure_template_call_bindings_child_direction_fkey FOREIGN KEY (child_variable_namespace_id, child_variable_id, child_template_namespace_id, child_template_id,
        child_template_organization_namespace_id, child_template_organization_id, child_direction_id)
        REFERENCES procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id,
            direction_id) DEFERRABLE INITIALLY DEFERRED,
    child_empty_output_name TEXT CHECK (child_empty_output_name <> '' AND length(child_empty_output_name) <= 255),
    parent_variable_namespace_id UUID NOT NULL,
    parent_variable_id UUID NOT NULL,
    CONSTRAINT procedure_template_call_bindings_child_variable_key UNIQUE (step_namespace_id, step_id, child_variable_namespace_id, child_variable_id, parent_template_namespace_id,
        parent_template_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_call_bindings IS 'Binds a variable of a template a step calls to a variable of the template the step belongs to.';
COMMENT ON COLUMN procedure_template_call_bindings.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_call_bindings.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_call_bindings.id IS 'Identifier of the binding.';
COMMENT ON COLUMN procedure_template_call_bindings.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.organization_id IS 'connetto organization owning the parent template.';
COMMENT ON COLUMN procedure_template_call_bindings.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.step_id IS 'Step calling the template.';
COMMENT ON COLUMN procedure_template_call_bindings.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.parent_template_id IS 'Template the step belongs to.';
COMMENT ON COLUMN procedure_template_call_bindings.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.child_template_id IS 'Template the step calls, one of its alternatives.';
COMMENT ON COLUMN procedure_template_call_bindings.child_variable_namespace_id IS 'Namespace of `child_variable_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.child_variable_id IS 'Variable of the called template.';
COMMENT ON COLUMN procedure_template_call_bindings.child_direction_id IS 'Direction of `child_variable_id`, copied from it.';
COMMENT ON COLUMN procedure_template_call_bindings.child_empty_output_name IS 'Name of `child_variable_id` when it is an output that may end without a value, copied from the callee.';
COMMENT ON COLUMN procedure_template_call_bindings.child_value_kind_id IS 'Kind of the callee declaration.';
COMMENT ON COLUMN procedure_template_call_bindings.parent_value_kind_id IS 'Kind of the caller declaration.';
COMMENT ON COLUMN procedure_template_call_bindings.binds_element IS 'Whether this binding passes one collection element.';
COMMENT ON COLUMN procedure_template_call_bindings.element_asset_model_namespace_id IS 'Namespace of `element_asset_model_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.element_asset_model_id IS 'Callee model required by an element binding.';
COMMENT ON COLUMN procedure_template_call_bindings.batch_asset_model_namespace_id IS 'Namespace of `batch_asset_model_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.batch_asset_model_id IS 'Model of the collection an element binding iterates.';
COMMENT ON COLUMN procedure_template_call_bindings.batch_asset_model_organization_namespace_id IS 'Namespace of `batch_asset_model_organization_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.batch_asset_model_organization_id IS 'connetto organization owning `batch_asset_model_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.child_has_asset_model IS 'Whether the callee variable names an asset model.';
COMMENT ON COLUMN procedure_template_call_bindings.child_has_role IS 'Whether the callee variable names a role.';
COMMENT ON COLUMN procedure_template_call_bindings.child_asset_model_namespace_id IS 'Namespace of `child_asset_model_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.child_asset_model_id IS 'Asset model copied from the callee declaration.';
COMMENT ON COLUMN procedure_template_call_bindings.child_role_id IS 'Role copied from the callee declaration.';
COMMENT ON COLUMN procedure_template_call_bindings.parent_variable_namespace_id IS 'Namespace of `parent_variable_id`.';
COMMENT ON COLUMN procedure_template_call_bindings.parent_variable_id IS 'Variable of the template the step belongs to.';
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_call_bindings (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_call_bindings (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id);
-- Supports lookups by `child_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_call_bindings (child_variable_namespace_id, child_variable_id, child_template_namespace_id, child_template_id);
-- Supports lookups by `parent_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_call_bindings (parent_variable_namespace_id, parent_variable_id, parent_template_namespace_id, parent_template_id);
CREATE INDEX ON procedure_template_call_bindings (batch_asset_model_namespace_id, batch_asset_model_id, element_asset_model_namespace_id, element_asset_model_id);

CREATE TABLE procedure_template_rule_reads (
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    rule_namespace_id UUID NOT NULL,
    rule_id UUID NOT NULL,
    CONSTRAINT procedure_template_rule_reads_rule_fkey
        FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_rules (procedure_template_namespace_id, procedure_template_id, namespace_id, id, organization_namespace_id, organization_id)
        ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    CONSTRAINT procedure_template_rule_reads_rule_name_key
        UNIQUE (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, name, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_rule_reads IS 'A name a rule reads, a variable of the rule''s template or a built-in.';
COMMENT ON COLUMN procedure_template_rule_reads.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_rule_reads.id IS 'Identifier of the read.';
COMMENT ON COLUMN procedure_template_rule_reads.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_rule_reads.organization_id IS 'connetto organization owning the template of the rule.';
COMMENT ON COLUMN procedure_template_rule_reads.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_rule_reads.procedure_template_id IS 'Template of the rule, which owns the read.';
COMMENT ON COLUMN procedure_template_rule_reads.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_rule_reads.rule_namespace_id IS 'Namespace of `rule_id`.';
COMMENT ON COLUMN procedure_template_rule_reads.rule_id IS 'Rule reading the name.';
COMMENT ON COLUMN procedure_template_rule_reads.name IS 'Name as the text of the rule writes it.';
-- Supports the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_rule_reads (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_rule_number_pairs (
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    rule_namespace_id UUID NOT NULL,
    rule_id UUID NOT NULL,
    left_name TEXT NOT NULL CHECK (left_name <> '' AND length(left_name) <= 255),
    right_name TEXT NOT NULL CHECK (right_name <> '' AND length(right_name) <= 255),
    CONSTRAINT procedure_template_rule_number_pairs_left_name_fkey
        FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, left_name, organization_namespace_id, organization_id)
        REFERENCES procedure_template_rule_reads (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, name, organization_namespace_id,
            organization_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_rule_number_pairs_right_name_fkey
        FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, right_name, organization_namespace_id, organization_id)
        REFERENCES procedure_template_rule_reads (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, name, organization_namespace_id,
            organization_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_rule_number_pairs_rule_names_key
        UNIQUE (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, left_name, organization_namespace_id, organization_id, right_name)
);
COMMENT ON TABLE procedure_template_rule_number_pairs IS 'Two numbers a rule compares or adds, named once with the lesser name on the left.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.id IS 'Identifier of the pair.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.organization_id IS 'connetto organization owning the template of the rule.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.procedure_template_id IS 'Template of the rule, which owns the pair.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.rule_namespace_id IS 'Namespace of `rule_id`.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.rule_id IS 'Rule comparing or adding the two numbers.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.left_name IS 'Name of the first number.';
COMMENT ON COLUMN procedure_template_rule_number_pairs.right_name IS 'Name of the second number.';
-- Supports the foreign key check of `right_name`.
CREATE INDEX ON procedure_template_rule_number_pairs (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id, right_name,
    organization_namespace_id, organization_id);
-- Supports the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_rule_number_pairs (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_derived_variables (
    variable_namespace_id UUID NOT NULL,
    variable_id UUID NOT NULL,
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    PRIMARY KEY (resource_namespace_id, resource_id, variable_namespace_id, variable_id),
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (resource_namespace_id, resource_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_derived_variables_variable_fkey FOREIGN KEY (resource_namespace_id, resource_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id)
        ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    catalog_function_id TEXT NOT NULL,
    result_kind_id TEXT NOT NULL,
    CONSTRAINT procedure_template_derived_variables_result_kind_fkey FOREIGN KEY (catalog_function_id, result_kind_id)
        REFERENCES catalog_functions (id, result_kind_id),
    instructs_variable_namespace_id UUID,
    instructs_variable_id UUID,
    CHECK ((instructs_variable_namespace_id IS NULL) = (instructs_variable_id IS NULL)),
    instructs_direction_id TEXT GENERATED ALWAYS AS (CASE WHEN instructs_variable_id IS NOT NULL THEN 'input' END) STORED,
    CONSTRAINT procedure_template_derived_variables_instructs_variable_fkey FOREIGN KEY (instructs_variable_namespace_id, instructs_variable_id, resource_namespace_id, resource_id, organization_namespace_id, organization_id, instructs_direction_id)
        REFERENCES procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, direction_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_derived_variables_instructs_kind_fkey FOREIGN KEY (resource_namespace_id, resource_id, instructs_variable_namespace_id, instructs_variable_id, organization_namespace_id, organization_id, result_kind_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_derived_variables_instructs_variable_key UNIQUE (instructs_variable_namespace_id, instructs_variable_id, resource_namespace_id, resource_id,
        organization_namespace_id, organization_id),
    CONSTRAINT procedure_template_derived_variables_function_key UNIQUE (resource_namespace_id, resource_id, variable_namespace_id, variable_id, catalog_function_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_derived_variables IS 'A variable whose value a catalog function computes from other variables of its template.';
COMMENT ON COLUMN procedure_template_derived_variables.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_derived_variables.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_template_derived_variables.variable_id IS 'Variable holding the computed value.';
COMMENT ON COLUMN procedure_template_derived_variables.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN procedure_template_derived_variables.resource_id IS 'Template owning the variable.';
COMMENT ON COLUMN procedure_template_derived_variables.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_derived_variables.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_derived_variables.catalog_function_id IS 'Function computing the value.';
COMMENT ON COLUMN procedure_template_derived_variables.result_kind_id IS 'Kind the function computes, copied from it.';
COMMENT ON COLUMN procedure_template_derived_variables.instructs_direction_id IS 'Constant `input` where `instructs_variable_id` is present, its direction.';
COMMENT ON COLUMN procedure_template_derived_variables.instructs_variable_namespace_id IS 'Namespace of `instructs_variable_id`.';
COMMENT ON COLUMN procedure_template_derived_variables.instructs_variable_id IS 'Input of the template whose instructed value the computed value is.';
-- Supports the foreign key check from `catalog_functions`.
CREATE INDEX ON procedure_template_derived_variables (catalog_function_id);
-- Supports lookups by `resource_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_derived_variables (resource_namespace_id, resource_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_derived_arguments (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (resource_namespace_id, resource_id, namespace_id, id),
    derived_variable_namespace_id UUID NOT NULL,
    derived_variable_id UUID NOT NULL,
    catalog_function_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    CONSTRAINT procedure_template_derived_arguments_position_fkey FOREIGN KEY (catalog_function_id, position)
        REFERENCES catalog_function_parameters (catalog_function_id, position),
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    CONSTRAINT procedure_template_derived_arguments_position_key UNIQUE (derived_variable_namespace_id, derived_variable_id, resource_namespace_id, resource_id,
        organization_namespace_id, organization_id, position),
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (resource_namespace_id, resource_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    CONSTRAINT procedure_template_derived_arguments_derived_variable_fkey FOREIGN KEY (resource_namespace_id, resource_id, derived_variable_namespace_id, derived_variable_id,
        catalog_function_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_derived_variables (resource_namespace_id, resource_id, variable_namespace_id, variable_id, catalog_function_id, organization_namespace_id, organization_id)
        ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    argument_variable_namespace_id UUID NOT NULL,
    argument_variable_id UUID NOT NULL,
    CONSTRAINT procedure_template_derived_arguments_argument_variable_fkey FOREIGN KEY (resource_namespace_id, resource_id, argument_variable_namespace_id, argument_variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_derived_arguments IS 'A variable passed to the function of a derived variable at a position.';
COMMENT ON COLUMN procedure_template_derived_arguments.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_derived_arguments.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_derived_arguments.id IS 'Identifier of the argument.';
COMMENT ON COLUMN procedure_template_derived_arguments.derived_variable_namespace_id IS 'Namespace of `derived_variable_id`.';
COMMENT ON COLUMN procedure_template_derived_arguments.derived_variable_id IS 'Derived variable whose function takes the argument.';
COMMENT ON COLUMN procedure_template_derived_arguments.catalog_function_id IS 'Function of the derived variable, copied from it.';
COMMENT ON COLUMN procedure_template_derived_arguments.position IS 'Position of the parameter the argument fills.';
COMMENT ON COLUMN procedure_template_derived_arguments.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN procedure_template_derived_arguments.resource_id IS 'Template owning the derived variable and the argument.';
COMMENT ON COLUMN procedure_template_derived_arguments.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_derived_arguments.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_derived_arguments.argument_variable_namespace_id IS 'Namespace of `argument_variable_id`.';
COMMENT ON COLUMN procedure_template_derived_arguments.argument_variable_id IS 'Variable passed as the argument.';
-- Supports the foreign key check from `catalog_function_parameters`.
CREATE INDEX ON procedure_template_derived_arguments (catalog_function_id, position);
-- Supports lookups by `argument_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_derived_arguments (argument_variable_namespace_id, argument_variable_id, resource_namespace_id, resource_id);
-- Supports lookups by `resource_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_derived_arguments (resource_namespace_id, resource_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_constraints (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    catalog_function_id TEXT NOT NULL REFERENCES catalog_functions (id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, catalog_function_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_constraints IS 'A constraint catalog function a run of the template meets at completion.';
COMMENT ON COLUMN procedure_template_constraints.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_constraints.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_constraints.id IS 'Identifier of the constraint.';
COMMENT ON COLUMN procedure_template_constraints.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_constraints.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_constraints.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_constraints.procedure_template_id IS 'Template whose runs meet the constraint.';
COMMENT ON COLUMN procedure_template_constraints.catalog_function_id IS 'Function the runs meet.';
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_constraints (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports the foreign key check from `catalog_functions`.
CREATE INDEX ON procedure_template_constraints (catalog_function_id);

CREATE TABLE procedure_template_constraint_arguments (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    constraint_namespace_id UUID NOT NULL,
    constraint_id UUID NOT NULL,
    position INTEGER NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    UNIQUE (constraint_namespace_id, constraint_id, procedure_template_namespace_id, procedure_template_id, position, organization_namespace_id, organization_id),
    FOREIGN KEY (constraint_namespace_id, constraint_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_constraints (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    variable_namespace_id UUID,
    variable_id UUID,
    CHECK ((variable_namespace_id IS NULL) = (variable_id IS NULL)),
    CONSTRAINT procedure_template_constraint_arguments_variable_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    fixed BOOLEAN NOT NULL,
    CONSTRAINT procedure_template_constraint_arguments_one_source CHECK (fixed = (variable_id IS NULL)),
    UNIQUE (constraint_namespace_id, constraint_id, procedure_template_namespace_id, procedure_template_id, position, fixed, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_constraint_arguments IS 'An argument of a template constraint at a position, a variable of the template or a fixed value that `procedure_template_constraint_argument_values` holds.';
COMMENT ON COLUMN procedure_template_constraint_arguments.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_constraint_arguments.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_constraint_arguments.id IS 'Identifier of the argument.';
COMMENT ON COLUMN procedure_template_constraint_arguments.constraint_namespace_id IS 'Namespace of `constraint_id`.';
COMMENT ON COLUMN procedure_template_constraint_arguments.constraint_id IS 'Constraint taking the argument.';
COMMENT ON COLUMN procedure_template_constraint_arguments.position IS 'Position of the parameter the argument fills.';
COMMENT ON COLUMN procedure_template_constraint_arguments.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_constraint_arguments.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_constraint_arguments.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_constraint_arguments.procedure_template_id IS 'Template of the constraint.';
COMMENT ON COLUMN procedure_template_constraint_arguments.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_template_constraint_arguments.variable_id IS 'Variable passed as the argument, absent for a fixed value.';
COMMENT ON COLUMN procedure_template_constraint_arguments.fixed IS 'Whether the argument is a fixed value that `procedure_template_constraint_argument_values` holds.';
-- Supports lookups by `variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_constraint_arguments (variable_namespace_id, variable_id, procedure_template_namespace_id, procedure_template_id);

CREATE TABLE procedure_template_statements (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    step_namespace_id UUID,
    step_id UUID,
    CHECK ((step_namespace_id IS NULL) = (step_id IS NULL)),
    CONSTRAINT procedure_template_statements_step_fkey FOREIGN KEY (step_namespace_id, step_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    case_id TEXT NOT NULL REFERENCES step_cases (id),
    action_id TEXT NOT NULL REFERENCES statement_actions (id),
    CONSTRAINT procedure_template_statements_action_payload CHECK (
        (action_id = 'instruction') = (instruction IS NOT NULL)
        AND (action_id = 'step') = (statement_step_id IS NOT NULL)),
    instruction TEXT CHECK (instruction <> '' AND length(instruction) <= 65536),
    statement_step_namespace_id UUID,
    statement_step_id UUID,
    CHECK ((statement_step_namespace_id IS NULL) = (statement_step_id IS NULL)),
    CONSTRAINT procedure_template_statements_statement_step_fkey FOREIGN KEY (statement_step_namespace_id, statement_step_id, procedure_template_namespace_id, procedure_template_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_template_statements IS 'What a template does for the samples that fail a step, stated for one step or, without a step, for every step of the template.';
COMMENT ON COLUMN procedure_template_statements.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_statements.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_statements.id IS 'Identifier of the statement.';
COMMENT ON COLUMN procedure_template_statements.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_statements.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_statements.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_statements.procedure_template_id IS 'Template stating the statement.';
COMMENT ON COLUMN procedure_template_statements.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_statements.step_id IS 'Step the statement covers, absent on the statement of the whole template.';
COMMENT ON COLUMN procedure_template_statements.case_id IS 'Case the statement answers.';
COMMENT ON COLUMN procedure_template_statements.action_id IS 'What the statement does.';
COMMENT ON COLUMN procedure_template_statements.instruction IS 'Instruction a person follows under the action `instruction`.';
COMMENT ON COLUMN procedure_template_statements.statement_step_namespace_id IS 'Namespace of `statement_step_id`.';
COMMENT ON COLUMN procedure_template_statements.statement_step_id IS 'Step taking the samples under the action `step`.';
-- Holds one statement of the whole template per case.
CREATE UNIQUE INDEX procedure_template_statements_template_case_key ON procedure_template_statements
    (procedure_template_namespace_id, procedure_template_id, case_id, organization_namespace_id, organization_id) WHERE step_id IS NULL;
-- Holds one statement per step and case.
CREATE UNIQUE INDEX procedure_template_statements_step_case_key ON procedure_template_statements
    (step_namespace_id, step_id, case_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) WHERE step_id IS NOT NULL;
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_statements (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports the foreign key check from `step_cases`.
CREATE INDEX ON procedure_template_statements (case_id);
-- Supports the foreign key check from `statement_actions`.
CREATE INDEX ON procedure_template_statements (action_id);
-- Supports lookups by `statement_step_id` and its foreign key check.
CREATE INDEX ON procedure_template_statements (statement_step_namespace_id, statement_step_id, procedure_template_namespace_id, procedure_template_id);
-- Supports the foreign key check from `procedure_template_steps` of `step_id`.
CREATE INDEX ON procedure_template_statements (step_namespace_id, step_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_origin_requirements (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    input_variable_namespace_id UUID NOT NULL,
    input_variable_id UUID NOT NULL,
    input_value_kind_id TEXT NOT NULL,
    CONSTRAINT procedure_template_origin_requirements_no_collection CHECK (input_value_kind_id <> 'asset_collection'),
    CONSTRAINT procedure_template_origin_requirements_input_variable_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, input_variable_namespace_id, input_variable_id, organization_namespace_id, organization_id, input_value_kind_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id) DEFERRABLE INITIALLY DEFERRED,
    input_direction_id TEXT NOT NULL GENERATED ALWAYS AS ('input') STORED,
    CONSTRAINT procedure_template_origin_requirements_input_direction_fkey FOREIGN KEY (input_variable_namespace_id, input_variable_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, input_direction_id)
        REFERENCES procedure_template_variables (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id, direction_id) DEFERRABLE INITIALLY DEFERRED,
    required_template_namespace_id UUID NOT NULL,
    required_template_id UUID NOT NULL,
    required_template_organization_namespace_id UUID NOT NULL,
    required_template_organization_id UUID NOT NULL,
    required_variable_namespace_id UUID NOT NULL,
    required_variable_id UUID NOT NULL,
    CONSTRAINT procedure_template_origin_requirements_required_variable_fkey FOREIGN KEY (required_template_namespace_id, required_template_id, required_variable_namespace_id, required_variable_id, required_template_organization_namespace_id, required_template_organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    presence_id TEXT NOT NULL REFERENCES origin_presences (id),
    through_sources BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT procedure_template_origin_requirements_asset_only CHECK (
        input_value_kind_id = 'asset' OR (presence_id <> 'forbidden' AND NOT through_sources)),
    maximum_age INTEGER,
    CONSTRAINT procedure_template_origin_requirements_maximum_age CHECK (maximum_age IS NULL OR (maximum_age > 0 AND presence_id = 'required')),
    range_enforcement_id TEXT NOT NULL REFERENCES range_enforcements (id),
    hidden_variable_namespace_id UUID,
    hidden_variable_id UUID,
    CONSTRAINT procedure_template_origin_requirements_hidden_variable CHECK ((presence_id = 'hidden') = (hidden_variable_id IS NOT NULL)),
    CHECK ((hidden_variable_namespace_id IS NULL) = (hidden_variable_id IS NULL)),
    CONSTRAINT procedure_template_origin_requirements_hidden_variable_fkey FOREIGN KEY (required_template_namespace_id, required_template_id, hidden_variable_namespace_id, hidden_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_origin_requirements_presence_key UNIQUE (procedure_template_namespace_id, procedure_template_id, namespace_id, id, presence_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
        required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_origin_requirements IS 'Where an input of a template must or must not come from, a variable of another template, or for `hidden` the run whose value its recorders must not read.';
COMMENT ON COLUMN procedure_template_origin_requirements.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_origin_requirements.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_origin_requirements.id IS 'Identifier of the requirement.';
COMMENT ON COLUMN procedure_template_origin_requirements.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.organization_id IS 'connetto organization owning the requiring template.';
COMMENT ON COLUMN procedure_template_origin_requirements.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.procedure_template_id IS 'Template whose input the requirement constrains.';
COMMENT ON COLUMN procedure_template_origin_requirements.input_variable_namespace_id IS 'Namespace of `input_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.input_variable_id IS 'Input the requirement constrains.';
COMMENT ON COLUMN procedure_template_origin_requirements.input_value_kind_id IS 'Kind of `input_variable_id`, copied from it.';
COMMENT ON COLUMN procedure_template_origin_requirements.input_direction_id IS 'Constant `input`, the direction of `input_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_template_namespace_id IS 'Namespace of `required_template_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_template_id IS 'Template of the required variable, standing for every version sharing its first version.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_template_organization_namespace_id IS 'Namespace of `required_template_organization_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_template_organization_id IS 'connetto organization owning `required_template_id`, copied from it.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_variable_namespace_id IS 'Namespace of `required_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.required_variable_id IS 'Variable of the origin run.';
COMMENT ON COLUMN procedure_template_origin_requirements.presence_id IS 'Whether the origin is required, forbidden or hidden.';
COMMENT ON COLUMN procedure_template_origin_requirements.through_sources IS 'Whether the history reaches the assets the asset was made from.';
COMMENT ON COLUMN procedure_template_origin_requirements.maximum_age IS 'Longest time in seconds from the end of the origin run to the start of the requiring run.';
COMMENT ON COLUMN procedure_template_origin_requirements.range_enforcement_id IS 'Whether a run not meeting the requirement needs a reason or is a deviation.';
COMMENT ON COLUMN procedure_template_origin_requirements.hidden_variable_namespace_id IS 'Namespace of `hidden_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_requirements.hidden_variable_id IS 'Variable of the origin run its recorders must not read, under `hidden`.';
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_origin_requirements (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `input_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_origin_requirements (input_variable_namespace_id, input_variable_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `required_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_origin_requirements (required_variable_namespace_id, required_variable_id, required_template_namespace_id, required_template_id);
-- Supports lookups by `hidden_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_origin_requirements (hidden_variable_namespace_id, hidden_variable_id, required_template_namespace_id, required_template_id);
-- Supports the foreign key check from `origin_presences`.
CREATE INDEX ON procedure_template_origin_requirements (presence_id);
-- Supports the foreign key check from `range_enforcements`.
CREATE INDEX ON procedure_template_origin_requirements (range_enforcement_id);

CREATE TABLE procedure_template_origin_conditions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    requirement_namespace_id UUID NOT NULL,
    requirement_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    required_template_namespace_id UUID NOT NULL,
    required_template_id UUID NOT NULL,
    required_template_organization_namespace_id UUID NOT NULL,
    required_template_organization_id UUID NOT NULL,
    FOREIGN KEY (requirement_namespace_id, requirement_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
        required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_origin_requirements (namespace_id, id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id,
            required_template_id, required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    catalog_function_id TEXT NOT NULL REFERENCES catalog_functions (id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
        required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, catalog_function_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_origin_conditions IS 'A constraint catalog function the origin run of a requirement meets.';
COMMENT ON COLUMN procedure_template_origin_conditions.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_origin_conditions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_origin_conditions.id IS 'Identifier of the condition.';
COMMENT ON COLUMN procedure_template_origin_conditions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_origin_conditions.organization_id IS 'connetto organization owning the requiring template.';
COMMENT ON COLUMN procedure_template_origin_conditions.requirement_namespace_id IS 'Namespace of `requirement_id`.';
COMMENT ON COLUMN procedure_template_origin_conditions.requirement_id IS 'Requirement the condition narrows.';
COMMENT ON COLUMN procedure_template_origin_conditions.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_origin_conditions.procedure_template_id IS 'Requiring template.';
COMMENT ON COLUMN procedure_template_origin_conditions.required_template_namespace_id IS 'Namespace of `required_template_id`.';
COMMENT ON COLUMN procedure_template_origin_conditions.required_template_id IS 'Template of the required variable.';
COMMENT ON COLUMN procedure_template_origin_conditions.required_template_organization_namespace_id IS 'Namespace of `required_template_organization_id`.';
COMMENT ON COLUMN procedure_template_origin_conditions.required_template_organization_id IS 'connetto organization owning `required_template_id`, copied from it.';
COMMENT ON COLUMN procedure_template_origin_conditions.catalog_function_id IS 'Function the origin run meets.';
-- Supports lookups by `requirement_id` and the cascade from `procedure_template_origin_requirements`.
CREATE INDEX ON procedure_template_origin_conditions (requirement_namespace_id, requirement_id, procedure_template_namespace_id, procedure_template_id);
-- Supports the foreign key check from `catalog_functions`.
CREATE INDEX ON procedure_template_origin_conditions (catalog_function_id);

CREATE TABLE procedure_template_origin_condition_arguments (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    condition_namespace_id UUID NOT NULL,
    condition_id UUID NOT NULL,
    position INTEGER NOT NULL,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    UNIQUE (condition_namespace_id, condition_id, procedure_template_namespace_id, procedure_template_id, position, organization_namespace_id, organization_id),
    required_template_namespace_id UUID NOT NULL,
    required_template_id UUID NOT NULL,
    required_template_organization_namespace_id UUID NOT NULL,
    required_template_organization_id UUID NOT NULL,
    FOREIGN KEY (condition_namespace_id, condition_id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id, required_template_id,
        required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_origin_conditions (namespace_id, id, procedure_template_namespace_id, procedure_template_id, required_template_namespace_id,
            required_template_id, required_template_organization_namespace_id, required_template_organization_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    origin_variable_namespace_id UUID,
    origin_variable_id UUID,
    CHECK ((origin_variable_namespace_id IS NULL) = (origin_variable_id IS NULL)),
    CONSTRAINT procedure_template_origin_condition_arguments_origin_fkey FOREIGN KEY (required_template_namespace_id, required_template_id, origin_variable_namespace_id, origin_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    requiring_variable_namespace_id UUID,
    requiring_variable_id UUID,
    CHECK ((requiring_variable_namespace_id IS NULL) = (requiring_variable_id IS NULL)),
    CONSTRAINT procedure_template_origin_condition_arguments_requiring_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, requiring_variable_namespace_id, requiring_variable_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    fixed BOOLEAN NOT NULL,
    CONSTRAINT procedure_template_origin_condition_arguments_one_source CHECK (
        fixed = (origin_variable_id IS NULL AND requiring_variable_id IS NULL) AND (origin_variable_id IS NULL OR requiring_variable_id IS NULL)),
    UNIQUE (condition_namespace_id, condition_id, procedure_template_namespace_id, procedure_template_id, position, fixed, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_origin_condition_arguments IS 'An argument of an origin condition at a position, a variable of the origin run, a variable of the requiring template or a fixed value that `procedure_template_origin_condition_values` holds.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.id IS 'Identifier of the argument.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.condition_namespace_id IS 'Namespace of `condition_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.condition_id IS 'Condition taking the argument.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.position IS 'Position of the parameter the argument fills.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.organization_id IS 'connetto organization owning the requiring template.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.procedure_template_id IS 'Requiring template.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.required_template_namespace_id IS 'Namespace of `required_template_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.required_template_id IS 'Template of the required variable.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.required_template_organization_namespace_id IS 'Namespace of `required_template_organization_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.required_template_organization_id IS 'connetto organization owning `required_template_id`, copied from it.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.origin_variable_namespace_id IS 'Namespace of `origin_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.origin_variable_id IS 'Variable of the origin run passed as the argument.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.requiring_variable_namespace_id IS 'Namespace of `requiring_variable_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.requiring_variable_id IS 'Variable of the requiring template passed as the argument.';
COMMENT ON COLUMN procedure_template_origin_condition_arguments.fixed IS 'Whether the argument is a fixed value that `procedure_template_origin_condition_values` holds.';
-- Supports lookups by `origin_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_origin_condition_arguments (origin_variable_namespace_id, origin_variable_id, required_template_namespace_id, required_template_id);
-- Supports lookups by `requiring_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_origin_condition_arguments (requiring_variable_namespace_id, requiring_variable_id, procedure_template_namespace_id, procedure_template_id);

ALTER TABLE procedure_template_variables ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_variables FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rules FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_property_variables ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_property_variables FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_call_bindings ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_call_bindings FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rule_reads ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rule_reads FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rule_number_pairs ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_rule_number_pairs FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_derived_variables ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_derived_variables FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_derived_arguments ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_derived_arguments FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraints ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraints FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraint_arguments ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraint_arguments FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_statements ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_statements FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_requirements ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_requirements FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_conditions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_conditions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_condition_arguments ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_condition_arguments FORCE ROW LEVEL SECURITY;
REVOKE ALL ON procedure_template_variables, procedure_template_rules, procedure_template_property_variables,
    procedure_template_call_bindings, procedure_template_rule_reads, procedure_template_rule_number_pairs, procedure_template_derived_variables,
    procedure_template_derived_arguments, procedure_template_constraints, procedure_template_constraint_arguments, procedure_template_statements,
    procedure_template_origin_requirements, procedure_template_origin_conditions, procedure_template_origin_condition_arguments
    FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service,
    connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;

-- Requires a template to record something (variables, slots, steps, parameters or the
-- value its typed table holds), executable steps, and complete and ordered
-- slot effects before publication.
CREATE FUNCTION require_publishable_procedure_template(template_namespace_id UUID, template_id UUID, template_organization_namespace_id UUID,
    template_organization_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    has_steps BOOLEAN := EXISTS (SELECT 1 FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id));
    refusal TEXT;
    refused_count BIGINT;
    invalid_step UUID;
    covered_step_namespace_id UUID;
    covered_step_id UUID;
    covered_collection_namespace_id UUID;
    covered_collection_id UUID;
    statement_action_namespace_id UUID;
    statement_action_id UUID;
    statement_collection_namespace_id UUID;
    statement_collection_id UUID;
BEGIN
    -- Each rule a step reads, and whether that step has run by then.
    WITH RECURSIVE rule_uses AS (
        SELECT step.namespace_id AS step_namespace_id, step.id AS step_id, step.failure_rule_namespace_id AS rule_namespace_id,
            step.failure_rule_id AS rule_id, 'Failure rule' AS label, FALSE AS after_step
        FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
            AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
            AND step.failure_rule_id IS NOT NULL
        UNION ALL
        SELECT step.namespace_id, step.id, step.decision_rule_namespace_id, step.decision_rule_id, 'Decision rule', TRUE
        FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
            AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
            AND step.decision_rule_id IS NOT NULL
        UNION ALL
        SELECT alternative.step_namespace_id, alternative.step_id, alternative.rule_namespace_id, alternative.rule_id,
            'Condition of branch ' || alternative.position::TEXT, FALSE
        FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
            AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
            AND alternative.rule_id IS NOT NULL
    ),
    -- Each variable of the template with its declaration, and what gives it a value besides a step.
    frame AS (
        SELECT variable.namespace_id, variable.id, variable.name, variable.direction_id, variable.organization_namespace_id, variable.organization_id,
            declaration.value_kind_id, declaration.storage_id, declaration.quantity_kind_id, declaration.unit, declaration.nullable,
            declaration.default_float IS NOT NULL OR declaration.default_integer IS NOT NULL
                OR declaration.default_boolean IS NOT NULL OR declaration.default_text IS NOT NULL
                OR EXISTS (
                    SELECT 1 FROM public.declaration_choices choice
                    JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
                      AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
                    WHERE (choice.declaration_namespace_id, choice.declaration_id) = (declaration.namespace_id, declaration.id) AND choice.is_default
                      AND (choice.organization_namespace_id, choice.organization_id) = (template_organization_namespace_id, template_organization_id)
                      AND (choice.resource_namespace_id, choice.resource_id) = (template_namespace_id, template_id)) AS defaulted,
            EXISTS (
                SELECT 1 FROM public.procedure_template_derived_variables derived
                WHERE (derived.variable_namespace_id, derived.variable_id) = (variable.namespace_id, variable.id)
                  AND (derived.organization_namespace_id, derived.organization_id) = (template_organization_namespace_id, template_organization_id)
                  AND (derived.resource_namespace_id, derived.resource_id) = (template_namespace_id, template_id)) AS derived,
            EXISTS (
                SELECT 1 FROM public.procedure_template_property_variables property
                WHERE (property.variable_namespace_id, property.variable_id) = (variable.namespace_id, variable.id) AND NOT property.writes
                  AND (property.organization_namespace_id, property.organization_id) = (template_organization_namespace_id, template_organization_id)
                  AND (property.resource_namespace_id, property.resource_id) = (template_namespace_id, template_id)) AS reads_property
        FROM public.procedure_template_variables variable
        JOIN public.value_declarations declaration ON (declaration.namespace_id, declaration.id) = (variable.namespace_id, variable.id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (declaration.owner_namespace_id, declaration.owner_id) = (template_namespace_id, template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (template_organization_namespace_id, template_organization_id)
    ),
    uses AS (
        SELECT rule_use.rule_namespace_id, rule_use.rule_id, rule_use.step_namespace_id, rule_use.step_id, rule_use.after_step,
            step.for_each_variable_namespace_id, step.for_each_variable_id,
            rule_use.label || ' of step ' || step.name || ' of procedure template ' || template.name AS opening, step.name AS step_name, rule_use.label
        FROM rule_uses rule_use
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (rule_use.step_namespace_id, rule_use.step_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
    ),
    -- Each pair of steps whose first has closed when the second starts.
    precedences AS (
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
        FROM public.procedure_template_step_edges edge
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
          AND (edge.organization_namespace_id, edge.organization_id) = (template_organization_namespace_id, template_organization_id)
        UNION
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, precedence.successor_step_namespace_id, precedence.successor_step_id
        FROM precedences precedence
        JOIN public.procedure_template_step_edges edge ON (edge.successor_step_namespace_id, edge.successor_step_id)
            = (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id)
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
          AND (edge.organization_namespace_id, edge.organization_id) = (template_organization_namespace_id, template_organization_id)
    ),
    -- Each argument of a derived variable, with whether its parameter takes the values of a whole `for each`.
    arguments AS (
        SELECT derived.variable_namespace_id, derived.variable_id, argument.argument_variable_namespace_id, argument.argument_variable_id,
            coalesce((SELECT parameter.over_for_each FROM public.catalog_function_parameters parameter
                WHERE (parameter.catalog_function_id, parameter.position) = (derived.catalog_function_id, argument.position)), FALSE) AS over_for_each
        FROM public.procedure_template_derived_variables derived
        JOIN public.procedure_template_derived_arguments argument ON (argument.derived_variable_namespace_id, argument.derived_variable_id)
            = (derived.variable_namespace_id, derived.variable_id)
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (argument.resource_namespace_id, argument.resource_id) = (template_namespace_id, template_id)
        WHERE (derived.organization_namespace_id, derived.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (derived.resource_namespace_id, derived.resource_id) = (template_namespace_id, template_id)
    ),
    -- Each variable that needs a value, read by a rule or, with no step, as an output where the template ends.
    needs AS (
        SELECT use_row.step_name, use_row.label, use_row.opening, use_row.step_namespace_id, use_row.step_id, use_row.after_step,
            use_row.for_each_variable_namespace_id, use_row.for_each_variable_id, variable.name AS read_name, variable.derived AS read_derived,
            variable.namespace_id AS variable_namespace_id, variable.id AS variable_id, FALSE AS over_for_each, FALSE AS without_value
        FROM uses use_row
        JOIN public.procedure_template_rule_reads reading ON (reading.rule_namespace_id, reading.rule_id) = (use_row.rule_namespace_id, use_row.rule_id)
          AND (reading.organization_namespace_id, reading.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (reading.procedure_template_namespace_id, reading.procedure_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_rules rule ON (rule.namespace_id, rule.id) = (reading.rule_namespace_id, reading.rule_id)
          AND (rule.procedure_template_namespace_id, rule.procedure_template_id) = (template_namespace_id, template_id)
          AND (rule.organization_namespace_id, rule.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN frame variable ON (variable.name, variable.organization_namespace_id, variable.organization_id)
            = (reading.name, reading.organization_namespace_id, reading.organization_id)
        WHERE NOT variable.nullable AND NOT variable.defaulted
          AND variable.storage_id NOT IN ('point'::public.value_storage, 'uuid'::public.value_storage) AND variable.value_kind_id <> 'json'
        UNION
        SELECT NULL, NULL, 'procedure template ' || template.name, NULL, NULL, TRUE, NULL, NULL, variable.name, variable.derived,
            variable.namespace_id, variable.id, FALSE, FALSE
        FROM frame variable
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE variable.direction_id = 'output' AND NOT variable.nullable AND NOT variable.defaulted
        UNION
        -- A derived value needs its arguments. One over a `for each` is never sure, and a nullable one may have no value.
        SELECT need.step_name, need.label, need.opening, need.step_namespace_id, need.step_id, need.after_step, need.for_each_variable_namespace_id,
            need.for_each_variable_id, need.read_name, need.read_derived, argument_variable.namespace_id, argument_variable.id,
            argument.over_for_each, argument_variable.nullable AND NOT argument.over_for_each
        FROM needs need
        JOIN arguments argument ON (argument.variable_namespace_id, argument.variable_id) = (need.variable_namespace_id, need.variable_id)
        JOIN frame argument_variable ON (argument_variable.namespace_id, argument_variable.id)
            = (argument.argument_variable_namespace_id, argument.argument_variable_id)
        WHERE NOT need.over_for_each AND NOT need.without_value AND (argument.over_for_each OR NOT argument_variable.defaulted)
    ),
    -- The one step writing each variable, the first of its branches that leaves the variable unbound, and an output bound to it that may have no value.
    writers AS (
        SELECT written.parent_variable_namespace_id, written.parent_variable_id, step.namespace_id AS step_namespace_id, step.id AS step_id, step.name,
            step.optional, step.blocking, step.for_each_variable_namespace_id, step.for_each_variable_id,
            EXISTS (
                SELECT 1 FROM public.procedure_template_statements statement
                WHERE (statement.statement_step_namespace_id, statement.statement_step_id) = (step.namespace_id, step.id)
                  AND (statement.organization_namespace_id, statement.organization_id) = (template_organization_namespace_id, template_organization_id)
                  AND (statement.procedure_template_namespace_id, statement.procedure_template_id) = (template_namespace_id, template_id)) AS runs_in_case,
            (SELECT min(alternative.position) FROM public.procedure_template_step_alternatives alternative
             WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
               AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
               AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
               AND NOT EXISTS (
                   SELECT 1 FROM public.procedure_template_call_bindings bound
                   WHERE (bound.step_namespace_id, bound.step_id) = (step.namespace_id, step.id)
                     AND (bound.child_template_namespace_id, bound.child_template_id) = (alternative.child_template_namespace_id, alternative.child_template_id)
                     AND (bound.parent_variable_namespace_id, bound.parent_variable_id) = (written.parent_variable_namespace_id, written.parent_variable_id)
                     AND (bound.organization_namespace_id, bound.organization_id) = (template_organization_namespace_id, template_organization_id)
                     AND (bound.parent_template_namespace_id, bound.parent_template_id) = (template_namespace_id, template_id)
                     AND bound.child_direction_id = 'output')) AS unbound_position,
            (SELECT min(bound.child_empty_output_name) FROM public.procedure_template_call_bindings bound
             WHERE (bound.step_namespace_id, bound.step_id) = (step.namespace_id, step.id)
               AND (bound.parent_variable_namespace_id, bound.parent_variable_id) = (written.parent_variable_namespace_id, written.parent_variable_id)
               AND (bound.organization_namespace_id, bound.organization_id) = (template_organization_namespace_id, template_organization_id)
               AND (bound.parent_template_namespace_id, bound.parent_template_id) = (template_namespace_id, template_id)) AS nullable_output
        FROM (SELECT DISTINCT binding.parent_variable_namespace_id, binding.parent_variable_id, binding.step_namespace_id, binding.step_id
              FROM public.procedure_template_call_bindings binding
              WHERE (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
                AND binding.child_direction_id = 'output') written
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (written.step_namespace_id, written.step_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
    ),
    -- The path on which each needed variable has no value, `NULL` when it has one on every path.
    verdicts AS (
        SELECT need.step_name, need.label, need.opening, need.step_id, need.read_name, need.read_derived, variable.name AS needed_name, CASE
                WHEN need.without_value THEN 'where its argument ' || variable.name || ' has no value'
                WHEN need.over_for_each THEN coalesce('where the for each of step ' || writer.name || ' is empty', 'from the start of the template')
                WHEN variable.direction_id = 'input' OR variable.derived OR variable.reads_property THEN NULL
                -- The run itself records an output no step writes, by the time it ends.
                WHEN writer.step_id IS NULL THEN CASE WHEN need.step_id IS NOT NULL OR variable.direction_id <> 'output' THEN 'from the start of the template' END
                WHEN writer.unbound_position IS NOT NULL AND need.after_step
                    AND (writer.step_namespace_id, writer.step_id) IS NOT DISTINCT FROM (need.step_namespace_id, need.step_id)
                    THEN 'that takes branch ' || writer.unbound_position::TEXT || ' of step ' || writer.name
                WHEN need.after_step AND (writer.step_namespace_id, writer.step_id) IS NOT DISTINCT FROM (need.step_namespace_id, need.step_id)
                    THEN 'where output ' || writer.nullable_output || ' of step ' || writer.name || ' has no value'
                WHEN writer.runs_in_case THEN 'that never meets the case of statement step ' || writer.name
                WHEN need.step_id IS NOT NULL AND NOT EXISTS (
                        SELECT 1 FROM precedences precedence
                        WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (writer.step_namespace_id, writer.step_id)
                          AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (need.step_namespace_id, need.step_id))
                    THEN 'that reaches the rule before step ' || writer.name
                WHEN writer.optional THEN 'that skips optional step ' || writer.name
                WHEN NOT writer.blocking THEN 'that leaves non-blocking step ' || writer.name || ' open'
                WHEN writer.unbound_position IS NOT NULL THEN 'that takes branch ' || writer.unbound_position::TEXT || ' of step ' || writer.name
                WHEN writer.for_each_variable_id IS NOT NULL AND (writer.for_each_variable_namespace_id, writer.for_each_variable_id)
                    IS DISTINCT FROM (need.for_each_variable_namespace_id, need.for_each_variable_id)
                    THEN 'where the for each of step ' || writer.name || ' is empty'
                ELSE 'where output ' || writer.nullable_output || ' of step ' || writer.name || ' has no value'
            END AS path
        FROM needs need
        JOIN frame variable ON (variable.namespace_id, variable.id) = (need.variable_namespace_id, need.variable_id)
        LEFT JOIN writers writer ON (writer.parent_variable_namespace_id, writer.parent_variable_id) = (variable.namespace_id, variable.id)
    ),
    refusals AS (
        SELECT verdict.step_id IS NULL AS at_end, verdict.step_name, verdict.label, verdict.read_name, verdict.needed_name, verdict.opening || CASE
                WHEN verdict.step_id IS NULL THEN ' leaves output ' || verdict.read_name || ' unwritten on the path '
                ELSE ' reads ' || verdict.read_name || ', which no step writes on the path '
            END || verdict.path || '. Give ' || verdict.read_name || ' a default or a nullable type' || CASE
                WHEN verdict.step_id IS NULL AND verdict.read_derived THEN '.'
                WHEN verdict.step_id IS NULL THEN ', or bind it on that path.'
                WHEN verdict.read_derived THEN ', or move the rule.'
                ELSE ', bind it on that path, or move the rule.'
            END AS message
        FROM verdicts verdict
        WHERE verdict.path IS NOT NULL
        UNION ALL
        SELECT FALSE, use_row.step_name, use_row.label, reading.name, reading.name, use_row.opening || ' reads ' || reading.name || CASE
                WHEN variable.name IS NULL THEN ', which the template does not declare'
                ELSE ', whose kind no rule reads'
            END
        FROM uses use_row
        JOIN public.procedure_template_rule_reads reading ON (reading.rule_namespace_id, reading.rule_id) = (use_row.rule_namespace_id, use_row.rule_id)
          AND (reading.organization_namespace_id, reading.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (reading.procedure_template_namespace_id, reading.procedure_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_rules rule ON (rule.namespace_id, rule.id) = (reading.rule_namespace_id, reading.rule_id)
          AND (rule.procedure_template_namespace_id, rule.procedure_template_id) = (template_namespace_id, template_id)
          AND (rule.organization_namespace_id, rule.organization_id) = (template_organization_namespace_id, template_organization_id)
        LEFT JOIN frame variable ON (variable.name, variable.organization_namespace_id, variable.organization_id)
            = (reading.name, reading.organization_namespace_id, reading.organization_id)
        WHERE (variable.name IS NULL AND reading.name NOT IN ('iteration', 'now'))
            OR variable.storage_id IN ('point'::public.value_storage, 'uuid'::public.value_storage) OR variable.value_kind_id = 'json'
        UNION ALL
        SELECT FALSE, use_row.step_name, use_row.label, pair.left_name, pair.right_name, use_row.opening || ' compares ' || pair.left_name || ' in '
                || coalesce(left_variable.unit, CASE WHEN left_variable.value_kind_id = 'number' THEN '1' ELSE left_variable.value_kind_id END)
                || ' with ' || pair.right_name || ' in '
                || coalesce(right_variable.unit, CASE WHEN right_variable.value_kind_id = 'number' THEN '1' ELSE right_variable.value_kind_id END)
        FROM uses use_row
        JOIN public.procedure_template_rule_number_pairs pair ON (pair.rule_namespace_id, pair.rule_id) = (use_row.rule_namespace_id, use_row.rule_id)
          AND (pair.organization_namespace_id, pair.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (pair.procedure_template_namespace_id, pair.procedure_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_rules rule ON (rule.namespace_id, rule.id) = (pair.rule_namespace_id, pair.rule_id)
          AND (rule.procedure_template_namespace_id, rule.procedure_template_id) = (template_namespace_id, template_id)
          AND (rule.organization_namespace_id, rule.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN frame left_variable ON (left_variable.name, left_variable.organization_namespace_id, left_variable.organization_id)
            = (pair.left_name, pair.organization_namespace_id, pair.organization_id)
        JOIN frame right_variable ON (right_variable.name, right_variable.organization_namespace_id, right_variable.organization_id)
            = (pair.right_name, pair.organization_namespace_id, pair.organization_id)
        WHERE left_variable.value_kind_id <> 'number' OR right_variable.value_kind_id <> 'number'
            OR public.ucum_is_same_unit(coalesce(left_variable.unit, '1'), coalesce(right_variable.unit, '1')) IS NOT TRUE
            OR left_variable.quantity_kind_id <> right_variable.quantity_kind_id
        UNION ALL
        SELECT FALSE, step.name, 'Time limit', variable.name, variable.name, CASE
                WHEN variable.quantity_kind_id IS DISTINCT FROM 'duration' THEN 'time limit takes a number of the quantity kind duration'
                ELSE 'procedure template ' || template_id::TEXT || ' has a time limit from a step that does not precede it'
            END
        FROM public.procedure_template_step_time_limits time_limit
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (time_limit.step_namespace_id, time_limit.step_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        JOIN frame variable ON (variable.namespace_id, variable.id) = (time_limit.duration_variable_namespace_id, time_limit.duration_variable_id)
        WHERE (time_limit.parent_template_namespace_id, time_limit.parent_template_id) = (template_namespace_id, template_id)
          AND (time_limit.organization_namespace_id, time_limit.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (variable.quantity_kind_id IS DISTINCT FROM 'duration' OR NOT EXISTS (
              SELECT 1 FROM precedences precedence
              WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (time_limit.from_step_namespace_id, time_limit.from_step_id)
                AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (time_limit.step_namespace_id, time_limit.step_id)))
    )
    SELECT refused.message INTO refusal
    FROM refusals refused
    ORDER BY refused.at_end, refused.step_name, refused.label, refused.read_name, refused.needed_name
    LIMIT 1;
    IF refusal IS NOT NULL THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    SELECT step.id INTO invalid_step
    FROM public.procedure_template_steps step
    JOIN public.procedure_template_step_alternatives alternative
      ON (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
     AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
     AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
    WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
      AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
      AND step.for_each_variable_id IS NOT NULL
      AND (SELECT count(*) FROM public.procedure_template_call_bindings binding
           WHERE (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id)
             AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
             AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
             AND (binding.child_template_namespace_id, binding.child_template_id) =
                 (alternative.child_template_namespace_id, alternative.child_template_id)
             AND (binding.parent_variable_namespace_id, binding.parent_variable_id) =
                 (step.for_each_variable_namespace_id, step.for_each_variable_id)
             AND binding.child_direction_id = 'input') <> 1
    ORDER BY step.id LIMIT 1;
    IF invalid_step IS NOT NULL THEN
        RAISE EXCEPTION 'procedure template % has a callee of step % that does not bind exactly one input to its collection',
            template_id, invalid_step USING ERRCODE = '23514';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        JOIN public.procedure_template_call_bindings binding
          ON (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id)
         AND (binding.parent_variable_namespace_id, binding.parent_variable_id) =
             (step.for_each_variable_namespace_id, step.for_each_variable_id)
         AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
        JOIN public.value_declarations batch
          ON (batch.namespace_id, batch.id) = (step.for_each_variable_namespace_id, step.for_each_variable_id)
         AND (batch.organization_namespace_id, batch.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (batch.owner_namespace_id, batch.owner_id) = (template_namespace_id, template_id)
        JOIN public.procedure_templates template
          ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
         AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND binding.child_direction_id = 'input'
          AND NOT EXISTS (SELECT 1 FROM public.slot_role_pairs pair WHERE pair.child_role_id = binding.child_role_id AND pair.parent_role_id = batch.role_id)
    ) THEN
        RAISE EXCEPTION 'binding roles are incompatible' USING ERRCODE = '23514';
    END IF;
    IF EXISTS (
        WITH RECURSIVE chains AS (
            SELECT variable.namespace_id, variable.id, holder.namespace_id AS holder_namespace_id, holder.id AS holder_id
            FROM public.procedure_template_variables variable
            JOIN public.value_declarations declaration
              ON (declaration.namespace_id, declaration.id) = (variable.namespace_id, variable.id)
             AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
             AND (declaration.owner_namespace_id, declaration.owner_id) = (template_namespace_id, template_id)
            JOIN public.value_declarations holder
              ON ((holder.namespace_id, holder.id) = (declaration.placed_into_declaration_namespace_id, declaration.placed_into_declaration_id)
                  OR (holder.namespace_id, holder.id) = (declaration.retrieved_from_declaration_namespace_id, declaration.retrieved_from_declaration_id))
             AND (holder.organization_namespace_id, holder.organization_id) = (template_organization_namespace_id, template_organization_id)
             AND (holder.owner_namespace_id, holder.owner_id) = (template_namespace_id, template_id)
            JOIN public.procedure_templates template
              ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
             AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
            WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
              AND (variable.organization_namespace_id, variable.organization_id) = (template_organization_namespace_id, template_organization_id)
            UNION
            SELECT chain.namespace_id, chain.id, holder.namespace_id, holder.id
            FROM chains chain
            JOIN public.value_declarations declaration
              ON (declaration.namespace_id, declaration.id) = (chain.holder_namespace_id, chain.holder_id)
             AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
             AND (declaration.owner_namespace_id, declaration.owner_id) = (template_namespace_id, template_id)
            JOIN public.value_declarations holder
              ON ((holder.namespace_id, holder.id) = (declaration.placed_into_declaration_namespace_id, declaration.placed_into_declaration_id)
                  OR (holder.namespace_id, holder.id) = (declaration.retrieved_from_declaration_namespace_id, declaration.retrieved_from_declaration_id))
             AND (holder.organization_namespace_id, holder.organization_id) = (template_organization_namespace_id, template_organization_id)
             AND (holder.owner_namespace_id, holder.owner_id) = (template_namespace_id, template_id)
            JOIN public.procedure_templates template
              ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
             AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        )
        SELECT 1 FROM chains chain WHERE (chain.namespace_id, chain.id) = (chain.holder_namespace_id, chain.holder_id)
    ) THEN
        RAISE EXCEPTION 'holder variable contains itself' USING ERRCODE = '23514';
    END IF;
    FOR covered_step_namespace_id, covered_step_id, covered_collection_namespace_id, covered_collection_id,
        statement_action_namespace_id, statement_action_id, statement_collection_namespace_id, statement_collection_id IN
        SELECT covered.namespace_id, covered.id, covered.for_each_variable_namespace_id, covered.for_each_variable_id,
            action.namespace_id AS action_namespace_id, action.id AS action_id,
            action.for_each_variable_namespace_id AS action_collection_namespace_id,
            action.for_each_variable_id AS action_collection_id
        FROM public.procedure_template_steps covered
        JOIN public.procedure_template_statements statement
          ON (statement.procedure_template_namespace_id, statement.procedure_template_id) = (template_namespace_id, template_id)
         AND (statement.organization_namespace_id, statement.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND ((statement.step_namespace_id, statement.step_id) = (covered.namespace_id, covered.id)
              OR (statement.step_id IS NULL AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_statements specific
                  WHERE (specific.step_namespace_id, specific.step_id) = (covered.namespace_id, covered.id)
                    AND (specific.organization_namespace_id, specific.organization_id) = (template_organization_namespace_id, template_organization_id)
                    AND (specific.procedure_template_namespace_id, specific.procedure_template_id) = (template_namespace_id, template_id)
                    AND specific.case_id = statement.case_id)))
        JOIN public.procedure_template_steps action
          ON (action.namespace_id, action.id) = (statement.statement_step_namespace_id, statement.statement_step_id)
         AND (action.organization_namespace_id, action.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (action.parent_template_namespace_id, action.parent_template_id) = (template_namespace_id, template_id)
        WHERE (covered.parent_template_namespace_id, covered.parent_template_id) = (template_namespace_id, template_id)
          AND (covered.organization_namespace_id, covered.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND statement.statement_step_id IS NOT NULL
        ORDER BY covered.id, action.id
    LOOP
        IF (covered_step_namespace_id, covered_step_id) = (statement_action_namespace_id, statement_action_id) THEN
            RAISE EXCEPTION 'procedure template % has statement step % covered by its own statement',
                template_id, statement_action_id USING ERRCODE = '23514';
        END IF;
        IF (covered_collection_namespace_id, covered_collection_id) IS DISTINCT FROM
           (statement_collection_namespace_id, statement_collection_id) THEN
            RAISE EXCEPTION 'procedure template % has statement step % iterating another collection than step %',
                template_id, statement_action_id, covered_step_id USING ERRCODE = '23514';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_step_edges edge
            WHERE ((edge.predecessor_step_namespace_id, edge.predecessor_step_id) = (statement_action_namespace_id, statement_action_id)
                OR (edge.successor_step_namespace_id, edge.successor_step_id) = (statement_action_namespace_id, statement_action_id))
              AND (edge.organization_namespace_id, edge.organization_id) = (template_organization_namespace_id, template_organization_id)
              AND (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
        ) THEN
            RAISE EXCEPTION 'procedure template % has statement step % with an edge',
                template_id, statement_action_id USING ERRCODE = '23514';
        END IF;
    END LOOP;
    SELECT 'procedure template ' || template.name || ' leaves the ' || step_case.id || ' case of step ' || step.name || ' unstated' INTO refusal
    FROM public.procedure_template_steps step
    CROSS JOIN public.step_cases step_case
    JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
      AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
    WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
      AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
      AND step.for_each_variable_id IS NOT NULL
      AND NOT EXISTS (
          SELECT 1 FROM public.procedure_template_statements statement
          WHERE (statement.procedure_template_namespace_id, statement.procedure_template_id) = (template_namespace_id, template_id)
            AND (statement.organization_namespace_id, statement.organization_id) = (template_organization_namespace_id, template_organization_id)
            AND statement.case_id = step_case.id
            AND (statement.step_id IS NULL OR (statement.step_namespace_id, statement.step_id) = (step.namespace_id, step.id)))
    ORDER BY step.position, step.name, step_case.id
    LIMIT 1;
    IF refusal IS NOT NULL THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    -- An output a callee holding one sample writes once per element of its own `for each`, itself or through a call below.
    WITH RECURSIVE element_calls AS (
        SELECT element.step_namespace_id, element.step_id, element.child_template_namespace_id, element.child_template_id
        FROM public.procedure_template_call_bindings element
        WHERE (element.parent_template_namespace_id, element.parent_template_id) = (template_namespace_id, template_id)
          AND (element.organization_namespace_id, element.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND element.binds_element
    ),
    bound_outputs AS (
        SELECT step.name AS step_name, child.name AS output_name, binding.child_template_namespace_id AS callee_namespace_id,
            binding.child_template_id AS callee_id, binding.child_variable_namespace_id AS variable_namespace_id,
            binding.child_variable_id AS variable_id, FALSE AS per_element
        FROM public.procedure_template_call_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_variables child ON (child.namespace_id, child.id) = (binding.child_variable_namespace_id, binding.child_variable_id)
          AND (child.procedure_template_namespace_id, child.procedure_template_id) = (binding.child_template_namespace_id, binding.child_template_id)
        JOIN element_calls element ON (element.step_namespace_id, element.step_id) = (step.namespace_id, step.id)
          AND (element.child_template_namespace_id, element.child_template_id) = (binding.child_template_namespace_id, binding.child_template_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
          AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND binding.child_direction_id = 'output' AND step.for_each_variable_id IS NOT NULL
        UNION
        SELECT bound.step_name, bound.output_name, inner_binding.child_template_namespace_id, inner_binding.child_template_id,
            inner_binding.child_variable_namespace_id, inner_binding.child_variable_id, inner_step.for_each_variable_id IS NOT NULL
        FROM bound_outputs bound
        JOIN public.procedure_template_call_bindings inner_binding
          ON (inner_binding.parent_template_namespace_id, inner_binding.parent_template_id) = (bound.callee_namespace_id, bound.callee_id)
         AND (inner_binding.parent_variable_namespace_id, inner_binding.parent_variable_id) = (bound.variable_namespace_id, bound.variable_id)
        JOIN public.procedure_template_steps inner_step
          ON (inner_step.namespace_id, inner_step.id) = (inner_binding.step_namespace_id, inner_binding.step_id)
         AND (inner_step.parent_template_namespace_id, inner_step.parent_template_id)
            = (inner_binding.parent_template_namespace_id, inner_binding.parent_template_id)
        WHERE inner_binding.child_direction_id = 'output'
    )
    SELECT count(*), max('procedure template ' || template.name || ' binds output ' || bound.output_name || ' of a callee of step ' || bound.step_name
        || ', which holds one value per element of an inner for each') INTO refused_count, refusal
    FROM bound_outputs bound
    JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
      AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
    WHERE bound.per_element;
    IF refused_count > 0 THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    -- The value of a variable an output fills belongs to the run of the callee, and a step iterates a collection of its own run.
    SELECT count(*), max('Step ' || step.name || ' of procedure template ' || template.name || ' iterates ' || variable.name
        || ', which an output of step ' || writer.name || ' fills, so no run of the template records it') INTO refused_count, refusal
    FROM public.procedure_template_steps step
    JOIN public.procedure_template_call_bindings binding
      ON (binding.parent_variable_namespace_id, binding.parent_variable_id) = (step.for_each_variable_namespace_id, step.for_each_variable_id)
     AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
     AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
     AND binding.child_direction_id = 'output'
    JOIN public.procedure_template_steps writer ON (writer.namespace_id, writer.id) = (binding.step_namespace_id, binding.step_id)
      AND (writer.parent_template_namespace_id, writer.parent_template_id) = (template_namespace_id, template_id)
      AND (writer.organization_namespace_id, writer.organization_id) = (template_organization_namespace_id, template_organization_id)
    JOIN public.procedure_template_variables variable ON (variable.namespace_id, variable.id) = (step.for_each_variable_namespace_id, step.for_each_variable_id)
      AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
      AND (variable.organization_namespace_id, variable.organization_id) = (template_organization_namespace_id, template_organization_id)
    JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
      AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
    WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
      AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id);
    IF refused_count > 0 THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    WITH RECURSIVE calls AS (
        SELECT step.name AS step_name, alternative.child_template_namespace_id, alternative.child_template_id, 1 AS depth
        FROM public.procedure_template_steps step
        JOIN public.procedure_template_step_alternatives alternative ON (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
          AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
          AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
        UNION
        SELECT caller.step_name, alternative.child_template_namespace_id, alternative.child_template_id, caller.depth + 1
        FROM calls caller
        JOIN public.procedure_template_step_alternatives alternative ON (alternative.parent_template_namespace_id, alternative.parent_template_id)
            = (caller.child_template_namespace_id, caller.child_template_id)
        WHERE caller.depth < 5
    )
    SELECT count(*), max('Step ' || caller.step_name || ' of procedure template ' || template.name
        || ' starts a chain of five calls, and a template calls at most four deep') INTO refused_count, refusal
    FROM calls caller
    JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
      AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
    WHERE caller.depth = 5;
    IF refused_count > 0 THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    IF NOT has_steps
        AND NOT EXISTS (SELECT 1 FROM public.procedure_template_variables variable WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (template_namespace_id, template_id)
            AND (variable.organization_namespace_id, variable.organization_id) = (template_organization_namespace_id, template_organization_id))
        AND NOT EXISTS (SELECT 1 FROM public.procedure_template_slots slot WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (template_namespace_id, template_id)
            AND (slot.organization_namespace_id, slot.organization_id) = (template_organization_namespace_id, template_organization_id))
        AND NOT EXISTS (SELECT 1 FROM public.procedure_template_parameters parameter WHERE (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (template_namespace_id, template_id)
            AND (parameter.organization_namespace_id, parameter.organization_id) = (template_organization_namespace_id, template_organization_id))
        AND EXISTS (SELECT 1 FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (template_namespace_id, template_id)
            AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
            AND template.table_name_id = 'procedure_templates'::public.table_kind) THEN
        RAISE EXCEPTION 'procedure template % records nothing, having no variable and no step', template_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_constraint_arguments argument
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id) AND argument.fixed
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_template_constraint_argument_values argument_value
              WHERE (argument_value.constraint_namespace_id, argument_value.constraint_id, argument_value.position)
                  = (argument.constraint_namespace_id, argument.constraint_id, argument.position)
                AND (argument_value.organization_namespace_id, argument_value.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (argument_value.procedure_template_namespace_id, argument_value.procedure_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a fixed constraint argument without a value', template_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_origin_condition_arguments argument
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id) AND argument.fixed
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_template_origin_condition_values condition_value
              WHERE (condition_value.condition_namespace_id, condition_value.condition_id, condition_value.position)
                  = (argument.condition_namespace_id, argument.condition_id, argument.position)
                AND (condition_value.organization_namespace_id, condition_value.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (condition_value.procedure_template_namespace_id, condition_value.procedure_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a fixed origin condition argument without a value', template_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slots slot
        WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (template_namespace_id, template_id)
          AND (slot.organization_namespace_id, slot.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND ((slot.role_id IN ('produced', 'intermediate') AND (has_steps OR slot.role_id = 'intermediate') AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings binding
                  WHERE (binding.parent_slot_namespace_id, binding.parent_slot_id) = (slot.namespace_id, slot.id) AND binding.child_role_id = 'produced'
                    AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
                    AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)))
            OR (slot.role_id IN ('consumed', 'intermediate') AND (has_steps OR slot.role_id = 'intermediate') AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_slot_bindings binding
                  WHERE (binding.parent_slot_namespace_id, binding.parent_slot_id) = (slot.namespace_id, slot.id) AND binding.child_role_id = 'consumed'
                    AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
                    AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id))))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a slot that no step produces or consumes as declared', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_template_step_alternatives alternative WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
              AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
              AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step without an alternative', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id) AND alternative.rule_id IS NOT NULL
          AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_step_alternatives later
              WHERE (later.step_namespace_id, later.step_id) = (alternative.step_namespace_id, alternative.step_id) AND later.position > alternative.position
                AND (later.organization_namespace_id, later.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (later.parent_template_namespace_id, later.parent_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step whose last alternative carries a rule', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id) AND alternative.rule_id IS NULL
          AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_step_alternatives later
              WHERE (later.step_namespace_id, later.step_id) = (alternative.step_namespace_id, alternative.step_id) AND later.position > alternative.position
                AND (later.organization_namespace_id, later.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (later.parent_template_namespace_id, later.parent_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % has a step whose alternative before the last carries no rule', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)
          AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings bound
              WHERE (bound.step_namespace_id, bound.step_id, bound.organization_namespace_id, bound.organization_id)
                  = (alternative.step_namespace_id, alternative.step_id, alternative.organization_namespace_id, alternative.organization_id)
                AND (bound.parent_template_namespace_id, bound.parent_template_id) = (template_namespace_id, template_id)
                AND NOT EXISTS (
                    SELECT 1 FROM public.procedure_template_slot_bindings binding
                    WHERE (binding.step_namespace_id, binding.step_id) = (alternative.step_namespace_id, alternative.step_id)
                      AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
                      AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
                      AND (binding.child_template_namespace_id, binding.child_template_id) = (alternative.child_template_namespace_id, alternative.child_template_id)
                      AND (binding.parent_slot_namespace_id, binding.parent_slot_id) = (bound.parent_slot_namespace_id, bound.parent_slot_id)))
    ) THEN
        RAISE EXCEPTION 'procedure template % has an alternative that does not bind every slot its step binds', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND step.flow_slot_id IS NULL AND step.for_each_variable_id IS NULL
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.repeated OR (SELECT count(*) FROM public.procedure_template_step_alternatives alternative WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
              AND (alternative.organization_namespace_id, alternative.organization_id) = (template_organization_namespace_id, template_organization_id)
              AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (template_namespace_id, template_id)) > 1)
    ) THEN
        RAISE EXCEPTION 'procedure template % has an alternative or repeated step without a collection', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id) AND step.flow_slot_id IS NOT NULL
          AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings binding
              WHERE (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id) AND (binding.parent_slot_namespace_id, binding.parent_slot_id) = (step.flow_slot_namespace_id, step.flow_slot_id)
                AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id))
    ) THEN
        RAISE EXCEPTION 'procedure template % flows a step over a slot the step does not bind', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
         AND (parent.organization_namespace_id, parent.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (parent.procedure_template_namespace_id, parent.procedure_template_id) = (template_namespace_id, template_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
          AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND binding.child_minimum_count > parent.maximum_count
    ) THEN
        RAISE EXCEPTION 'procedure template % binds a child slot requiring more assets than the parent supplies', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
         AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
         AND (parent.organization_namespace_id, parent.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (parent.procedure_template_namespace_id, parent.procedure_template_id) = (template_namespace_id, template_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id) AND binding.child_role_id IN ('produced', 'consumed')
          AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND step.optional AND parent.minimum_count > 0
    ) THEN
        RAISE EXCEPTION 'procedure template % has an optional step fulfilling a required slot', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings binding
        JOIN public.procedure_template_steps step ON (step.namespace_id, step.id) = (binding.step_namespace_id, binding.step_id)
         AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (step.parent_template_namespace_id, step.parent_template_id) = (template_namespace_id, template_id)
        JOIN public.procedure_template_slots parent ON (parent.namespace_id, parent.id) = (binding.parent_slot_namespace_id, binding.parent_slot_id)
         AND (parent.organization_namespace_id, parent.organization_id) = (template_organization_namespace_id, template_organization_id)
         AND (parent.procedure_template_namespace_id, parent.procedure_template_id) = (template_namespace_id, template_id)
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id) AND binding.child_role_id IN ('produced', 'consumed')
          AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND (step.flow_slot_namespace_id, step.flow_slot_id) IS DISTINCT FROM (parent.namespace_id, parent.id)
          AND binding.child_maximum_count IS NOT NULL
          AND (parent.maximum_count IS NULL OR binding.child_maximum_count < parent.maximum_count)
    ) THEN
        RAISE EXCEPTION 'procedure template % has a fulfilling child slot with insufficient capacity', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_slot_bindings effect
        WHERE (effect.parent_template_namespace_id, effect.parent_template_id) = (template_namespace_id, template_id) AND effect.child_role_id IN ('produced', 'consumed')
          AND (effect.organization_namespace_id, effect.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings other
              WHERE (other.parent_slot_namespace_id, other.parent_slot_id) = (effect.parent_slot_namespace_id, effect.parent_slot_id) AND other.child_role_id = effect.child_role_id
                AND (other.organization_namespace_id, other.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (other.parent_template_namespace_id, other.parent_template_id) = (template_namespace_id, template_id)
                AND ((other.step_namespace_id, other.step_id) <> (effect.step_namespace_id, effect.step_id)
                  OR ((other.child_template_namespace_id, other.child_template_id) = (effect.child_template_namespace_id, effect.child_template_id)
                    AND (other.child_slot_namespace_id, other.child_slot_id) <> (effect.child_slot_namespace_id, effect.child_slot_id))))
    ) THEN
        RAISE EXCEPTION 'procedure template % produces or consumes a slot through more than one step or child slot', template_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        WITH RECURSIVE paths (parent_template_namespace_id, parent_template_id, predecessor_step_namespace_id, predecessor_step_id, successor_step_namespace_id,
            successor_step_id) AS (
            SELECT edge.parent_template_namespace_id, edge.parent_template_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id,
                edge.successor_step_namespace_id, edge.successor_step_id
            FROM public.procedure_template_step_edges edge WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
                AND (edge.organization_namespace_id, edge.organization_id) = (template_organization_namespace_id, template_organization_id)
            UNION
            SELECT path.parent_template_namespace_id, path.parent_template_id, path.predecessor_step_namespace_id, path.predecessor_step_id,
                edge.successor_step_namespace_id, edge.successor_step_id
            FROM paths path
            JOIN public.procedure_template_step_edges edge
              ON (edge.parent_template_namespace_id, edge.parent_template_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id)
                = (path.parent_template_namespace_id, path.parent_template_id, path.successor_step_namespace_id, path.successor_step_id)
            WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (template_namespace_id, template_id)
              AND (edge.organization_namespace_id, edge.organization_id) = (template_organization_namespace_id, template_organization_id)
        )
        SELECT 1 FROM public.procedure_template_slot_bindings effect
        WHERE (effect.parent_template_namespace_id, effect.parent_template_id) = (template_namespace_id, template_id)
          AND (effect.organization_namespace_id, effect.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_slot_bindings other
              WHERE (other.parent_slot_namespace_id, other.parent_slot_id) = (effect.parent_slot_namespace_id, effect.parent_slot_id)
                AND (other.organization_namespace_id, other.organization_id) = (template_organization_namespace_id, template_organization_id)
                AND (other.parent_template_namespace_id, other.parent_template_id) = (template_namespace_id, template_id)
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
ALTER FUNCTION require_publishable_procedure_template(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
GRANT SELECT ON value_declarations, procedure_template_variables, procedure_template_rule_reads, procedure_template_call_bindings, procedure_template_statements, slot_role_pairs,
    declaration_choices, procedure_template_derived_variables, procedure_template_derived_arguments, procedure_template_property_variables, procedure_template_rule_number_pairs,
    procedure_template_rules, step_cases, catalog_function_parameters,
    procedure_template_constraint_arguments, procedure_template_origin_condition_arguments TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_publishable_procedure_template(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Requires each derived variable and constraint of a template to call a function of its use over arguments of the kinds,
-- the loops and the units the function takes, and each origin condition to have every argument its function takes.
CREATE FUNCTION require_fitting_function_calls(template_namespace_id UUID, template_id UUID, template_organization_namespace_id UUID,
    template_organization_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    refusal TEXT;
BEGIN
    WITH calls AS (
        SELECT 'derived' AS use_id, derived.variable_namespace_id AS namespace_id, derived.variable_id AS id, derived.catalog_function_id,
            variable.direction_id, declaration.value_kind_id AS result_kind_id, coalesce(declaration.unit, '1') AS result_unit, declaration.quantity_kind_id AS result_quantity_kind_id
        FROM public.procedure_template_derived_variables derived
        JOIN public.procedure_template_variables variable ON (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
            = (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (template_namespace_id, template_id, derived.variable_namespace_id, derived.variable_id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (derived.resource_namespace_id, derived.resource_id) = (template_namespace_id, template_id)
          AND (derived.organization_namespace_id, derived.organization_id) = (template_organization_namespace_id, template_organization_id)
        UNION ALL
        SELECT 'constraint', held.namespace_id, held.id, held.catalog_function_id, NULL, 'boolean', NULL, NULL
        FROM public.procedure_template_constraints held
        WHERE (held.procedure_template_namespace_id, held.procedure_template_id) = (template_namespace_id, template_id)
          AND (held.organization_namespace_id, held.organization_id) = (template_organization_namespace_id, template_organization_id)
    ),
    -- The declaration of the variable each argument names, none for a fixed value.
    named AS (
        SELECT argument.derived_variable_namespace_id AS call_namespace_id, argument.derived_variable_id AS call_id, argument.position, TRUE AS of_variable, argument.argument_variable_namespace_id AS variable_namespace_id, argument.argument_variable_id AS variable_id,
            declaration.value_kind_id, declaration.unit, declaration.quantity_kind_id
        FROM public.procedure_template_derived_arguments argument
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (template_namespace_id, template_id, argument.argument_variable_namespace_id, argument.argument_variable_id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (argument.resource_namespace_id, argument.resource_id) = (template_namespace_id, template_id)
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
        UNION ALL
        SELECT argument.constraint_namespace_id, argument.constraint_id, argument.position, TRUE, argument.variable_namespace_id, argument.variable_id,
            declaration.value_kind_id, declaration.unit, declaration.quantity_kind_id
        FROM public.procedure_template_constraint_arguments argument
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (template_namespace_id, template_id, argument.variable_namespace_id, argument.variable_id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (template_organization_namespace_id, template_organization_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
          AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
        WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id)
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND argument.variable_namespace_id IS NOT NULL
        UNION ALL
        SELECT argument.constraint_namespace_id, argument.constraint_id, argument.position, FALSE, NULL::UUID, NULL::UUID, NULL, NULL, NULL
        FROM public.procedure_template_constraint_arguments argument
        WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id)
          AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND argument.fixed
    ),
    -- Each argument with its parameter. A fixed value is in the unit of its parameter, in that of the argument it follows, or a bare number.
    filled AS (
        SELECT call.namespace_id AS call_namespace_id, call.id AS call_id, argument.position, parameter.position IS NOT NULL
                AND (NOT argument.of_variable OR argument.value_kind_id IS NOT DISTINCT FROM parameter.value_kind_id) AS fits,
            parameter.over_for_each, parameter.value_kind_id, parameter.unit_rule_id, parameter.unit_text, parameter.unit_position, parameter.ratio_scale,
            argument.of_variable, argument.variable_namespace_id, argument.variable_id, argument.quantity_kind_id,
            CASE WHEN argument.of_variable THEN coalesce(argument.unit, '1') WHEN parameter.unit_rule_id = 'unit' THEN parameter.unit_text
                WHEN parameter.unit_rule_id = 'any' THEN '1' END AS unit
        FROM calls call
        JOIN named argument ON (argument.call_namespace_id, argument.call_id) = (call.namespace_id, call.id)
        LEFT JOIN public.catalog_function_parameters parameter ON (parameter.catalog_function_id, parameter.position) = (call.catalog_function_id, argument.position)
    ),
    refusals AS (
        SELECT 1 AS rank, 'function has incompatible result or use' AS message
        FROM calls call
        JOIN public.catalog_functions function ON function.id = call.catalog_function_id
        WHERE function.use_id <> call.use_id OR function.result_kind_id <> call.result_kind_id
        UNION ALL
        SELECT 2, 'derived variable cannot be an input' FROM calls call WHERE call.direction_id = 'input'
        UNION ALL
        SELECT 3, 'function argument is incompatible' FROM filled argument WHERE NOT argument.fits
        UNION ALL
        SELECT 3, 'function argument is incompatible'
        FROM calls call
        JOIN public.catalog_function_parameters parameter ON parameter.catalog_function_id = call.catalog_function_id
        WHERE NOT EXISTS (
            SELECT 1 FROM named argument
            WHERE (argument.call_namespace_id, argument.call_id, argument.position) = (call.namespace_id, call.id, parameter.position))
        UNION ALL
        SELECT 3, 'function argument is incompatible'
        FROM public.procedure_template_origin_conditions condition
        JOIN public.catalog_functions function ON function.id = condition.catalog_function_id
        JOIN public.catalog_function_parameters parameter ON parameter.catalog_function_id = function.id
        WHERE (condition.procedure_template_namespace_id, condition.procedure_template_id) = (template_namespace_id, template_id)
          AND (condition.organization_namespace_id, condition.organization_id) = (template_organization_namespace_id, template_organization_id)
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_template_origin_condition_arguments argument
            WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id)
              AND (argument.organization_namespace_id, argument.organization_id) = (template_organization_namespace_id, template_organization_id)
              AND (argument.condition_namespace_id, argument.condition_id, argument.position) = (condition.namespace_id, condition.id, parameter.position))
        UNION ALL
        SELECT 4, 'aggregate argument is not a for each output'
        FROM filled argument
        WHERE argument.over_for_each AND NOT EXISTS (
            SELECT 1 FROM public.procedure_template_call_bindings binding
            JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
                = (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
              AND (step.organization_namespace_id, step.organization_id) = (template_organization_namespace_id, template_organization_id)
            JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (template_namespace_id, template_id)
              AND (template.organization_namespace_id, template.organization_id) = (template_organization_namespace_id, template_organization_id)
            WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (template_namespace_id, template_id)
              AND (binding.organization_namespace_id, binding.organization_id) = (template_organization_namespace_id, template_organization_id)
              AND (binding.parent_variable_namespace_id, binding.parent_variable_id) = (argument.variable_namespace_id, argument.variable_id)
              AND binding.child_direction_id = 'output' AND step.for_each_variable_id IS NOT NULL)
        UNION ALL
        SELECT 5, 'function argument units are incompatible'
        FROM filled argument
        LEFT JOIN filled followed ON (followed.call_namespace_id, followed.call_id, followed.position) = (argument.call_namespace_id, argument.call_id, argument.unit_position)
        WHERE argument.value_kind_id = 'number' AND argument.of_variable
          AND ((argument.ratio_scale AND public.ucum_is_ratio_scale(argument.unit) IS NOT TRUE)
            OR (argument.unit_rule_id = 'unit' AND public.ucum_is_commensurable(argument.unit, argument.unit_text) IS NOT TRUE)
            OR (argument.unit_rule_id = 'parameter' AND (public.ucum_is_commensurable(argument.unit, followed.unit) IS NOT TRUE
                OR argument.quantity_kind_id <> followed.quantity_kind_id)))
        UNION ALL
        SELECT 5, 'function argument units are incompatible'
        FROM calls call
        JOIN public.catalog_functions function ON function.id = call.catalog_function_id
        JOIN filled followed ON (followed.call_namespace_id, followed.call_id, followed.position) = (call.namespace_id, call.id, function.result_unit_position)
        WHERE call.use_id = 'derived' AND function.result_unit_rule_id = 'parameter'
          AND (public.ucum_is_commensurable(call.result_unit, followed.unit) IS NOT TRUE OR call.result_quantity_kind_id <> followed.quantity_kind_id)
        UNION ALL
        SELECT 5, 'function argument units are incompatible'
        FROM calls call
        JOIN public.catalog_functions function ON function.id = call.catalog_function_id
        WHERE call.use_id = 'derived' AND function.result_unit_rule_id = 'product' AND public.ucum_is_commensurable(call.result_unit, (
            -- A unit on no ratio scale stands in no product, and its argument is refused above.
            SELECT string_agg(CASE WHEN public.ucum_is_ratio_scale(argument.unit) THEN public.ucum_coherent_unit(argument.unit) END, '.')
            FROM filled argument
            WHERE (argument.call_namespace_id, argument.call_id) = (call.namespace_id, call.id) AND argument.value_kind_id = 'number')) IS NOT TRUE
    )
    SELECT refused.message INTO refusal FROM refusals refused ORDER BY refused.rank LIMIT 1;
    IF refusal IS NOT NULL THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_fitting_function_calls(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_fitting_function_calls(UUID, UUID, UUID, UUID) FROM PUBLIC;
GRANT SELECT ON procedure_template_constraints TO aps_writer;

-- Requires the variables each origin condition of a template compares to be in units its function takes, where the caller reads both declarations.
-- It lives in `authz` because a device registers every function clients may call in `public`.
CREATE FUNCTION authz.require_fitting_origin_conditions(template_namespace_id UUID, template_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        WITH conditions AS (
            SELECT condition.namespace_id, condition.id, condition.catalog_function_id
            FROM public.procedure_template_origin_conditions condition
            WHERE (condition.procedure_template_namespace_id, condition.procedure_template_id) = (template_namespace_id, template_id)
        ),
        given AS (
            SELECT argument.condition_namespace_id, argument.condition_id, argument.position, TRUE AS of_variable, declaration.unit, declaration.quantity_kind_id
            FROM public.procedure_template_origin_condition_arguments argument
            JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
                = (argument.required_template_namespace_id, argument.required_template_id, argument.origin_variable_namespace_id, argument.origin_variable_id)
            WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id)
              AND argument.origin_variable_namespace_id IS NOT NULL
            UNION ALL
            SELECT argument.condition_namespace_id, argument.condition_id, argument.position, TRUE, declaration.unit, declaration.quantity_kind_id
            FROM public.procedure_template_origin_condition_arguments argument
            JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
                = (argument.procedure_template_namespace_id, argument.procedure_template_id, argument.requiring_variable_namespace_id, argument.requiring_variable_id)
            WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id)
              AND argument.requiring_variable_namespace_id IS NOT NULL
            UNION ALL
            SELECT argument.condition_namespace_id, argument.condition_id, argument.position, FALSE, NULL, NULL
            FROM public.procedure_template_origin_condition_arguments argument
            WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (template_namespace_id, template_id) AND argument.fixed
        ),
        -- A fixed value is in the unit of its parameter or a bare number.
        filled AS (
            SELECT given.condition_namespace_id, given.condition_id, given.position, given.of_variable, given.quantity_kind_id,
                parameter.value_kind_id, parameter.unit_rule_id, parameter.unit_text, parameter.unit_position, parameter.ratio_scale,
                CASE WHEN given.of_variable THEN coalesce(given.unit, '1') WHEN parameter.unit_rule_id = 'unit' THEN parameter.unit_text WHEN parameter.unit_rule_id = 'any' THEN '1' END AS unit
            FROM given
            JOIN conditions condition ON (condition.namespace_id, condition.id) = (given.condition_namespace_id, given.condition_id)
            JOIN public.catalog_function_parameters parameter ON (parameter.catalog_function_id, parameter.position) = (condition.catalog_function_id, given.position)
        )
        SELECT 1 FROM filled argument
        LEFT JOIN filled followed ON (followed.condition_namespace_id, followed.condition_id, followed.position)
            = (argument.condition_namespace_id, argument.condition_id, argument.unit_position)
        WHERE argument.value_kind_id = 'number' AND argument.of_variable
          AND ((argument.ratio_scale AND public.ucum_is_ratio_scale(argument.unit) IS NOT TRUE)
            OR (argument.unit_rule_id = 'unit' AND public.ucum_is_commensurable(argument.unit, argument.unit_text) IS NOT TRUE)
            OR (argument.unit_rule_id = 'parameter' AND followed.position IS NOT NULL
                AND (public.ucum_is_commensurable(argument.unit, followed.unit) IS NOT TRUE OR argument.quantity_kind_id <> followed.quantity_kind_id)))
    ) THEN
        RAISE EXCEPTION 'function argument units are incompatible' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION authz.require_fitting_origin_conditions(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION authz.require_fitting_origin_conditions(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION authz.require_fitting_origin_conditions(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Refuses a publication whose origin conditions compare incompatible units.
CREATE FUNCTION guard_procedure_template_origin_units() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_fitting_origin_conditions(NEW.namespace_id, NEW.id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_origin_units() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_origin_units() FROM PUBLIC;
-- Refuses a publication whose origin conditions compare incompatible units its writer reads.
CREATE FUNCTION guard_procedure_template_read_origin_units() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_fitting_origin_conditions(NEW.namespace_id, NEW.id);
    RETURN NEW;
END;
$$;

-- Guards the life of a template. It is inserted as a draft whose previous
-- version, if any, is no draft, goes only from draft to published to
-- deprecated, and once no draft keeps its name, description and instruction.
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
              AND (previous.organization_namespace_id, previous.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        ) THEN
            RAISE EXCEPTION 'procedure template % follows a version that is not published', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.previous_version_id IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM public.procedure_templates previous
            WHERE (previous.namespace_id, previous.id) = (NEW.previous_version_namespace_id, NEW.previous_version_id)
              AND (previous.first_version_namespace_id, previous.first_version_id) = (NEW.first_version_namespace_id, NEW.first_version_id)
              AND (previous.organization_namespace_id, previous.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        ) THEN
            RAISE EXCEPTION 'procedure template % does not keep the first version of the version it follows', NEW.id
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
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template() FROM PUBLIC;
-- Rejects a template inserted or changed against its draft, published, deprecated lifecycle.
CREATE TRIGGER procedure_templates_guard AFTER INSERT OR UPDATE OF namespace_id, id, table_name_id, name, description, instruction, state_id, version, previous_version_namespace_id, previous_version_id, previous_version ON procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template();

-- Publishes a template only when it is publishable.
CREATE FUNCTION guard_procedure_template_publication() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure_template(NEW.namespace_id, NEW.id);
    PERFORM public.require_publishable_procedure_template(NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id);
    PERFORM public.require_fitting_function_calls(NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_publication() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_publication() FROM PUBLIC;
-- Rejects publishing a template that is not publishable.
CREATE TRIGGER procedure_templates_publication AFTER UPDATE OF state_id ON procedure_templates
    FOR EACH ROW WHEN (OLD.state_id = 'draft' AND NEW.state_id = 'published') EXECUTE FUNCTION guard_procedure_template_publication();
-- Rejects publishing a template whose origin conditions compare incompatible units.
CREATE TRIGGER procedure_templates_publication_origin_units AFTER UPDATE OF state_id ON procedure_templates
    FOR EACH ROW WHEN (OLD.state_id = 'draft' AND NEW.state_id = 'published') EXECUTE FUNCTION guard_procedure_template_origin_units();
-- Judges the units of the origin conditions on a device, which leaves the trigger reading every declaration to the server.
CREATE TRIGGER procedure_templates_publication_read_origin_units AFTER UPDATE OF state_id ON procedure_templates
    FOR EACH ROW WHEN (OLD.state_id = 'draft' AND NEW.state_id = 'published') EXECUTE FUNCTION guard_procedure_template_read_origin_units();

-- Locks a template row, so a change to the template's definition and its
-- publication run one after the other.
CREATE FUNCTION lock_procedure_template(locked_template_namespace_id UUID, locked_template_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM template.id FROM public.procedure_templates template WHERE (template.namespace_id, template.id) = (locked_template_namespace_id, locked_template_id) FOR NO KEY UPDATE;
END;
$$;
REVOKE ALL ON procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, UPDATE (id) ON procedure_templates TO aps_writer;
REVOKE ALL ON procedure_template_slots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_steps FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_step_alternatives FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_step_edges FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_step_time_limits FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_slot_bindings FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_template_step_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON procedure_template_slots, procedure_template_steps, procedure_template_step_alternatives, procedure_template_step_edges, procedure_template_step_time_limits, procedure_template_slot_bindings,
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

-- Keeps the variables of a template that is not a draft from being deleted
-- through their declaration.
CREATE FUNCTION guard_procedure_template_variable_declaration() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_draft_procedure_template(OLD.owner_namespace_id, OLD.owner_id);
    RETURN OLD;
END;
$$;
ALTER FUNCTION guard_procedure_template_variable_declaration() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_variable_declaration() FROM PUBLIC;
-- Rejects deleting the declaration of a variable of a template that is not a draft.
CREATE TRIGGER value_declarations_template_guard BEFORE DELETE ON value_declarations
    FOR EACH ROW WHEN (OLD.table_name_id = 'procedure_template_variables') EXECUTE FUNCTION guard_procedure_template_variable_declaration();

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
CREATE TRIGGER procedure_template_step_alternatives_guard_update AFTER UPDATE OF step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, position, rule_namespace_id, rule_id ON procedure_template_step_alternatives
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR OLD.position IS DISTINCT FROM NEW.position
        OR (OLD.rule_namespace_id, OLD.rule_id) IS DISTINCT FROM (NEW.rule_namespace_id, NEW.rule_id)) EXECUTE FUNCTION guard_procedure_template_step_alternative();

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
CREATE TRIGGER procedure_template_steps_guard_update AFTER UPDATE OF namespace_id, id, parent_template_namespace_id, parent_template_id, name, description, position, optional, flow_slot_namespace_id, flow_slot_id, for_each_variable_namespace_id, for_each_variable_id, repeated, decision_rule_namespace_id, decision_rule_id, failure_rule_namespace_id, failure_rule_id, decision_overridable, waits_for_batch, blocking ON procedure_template_steps
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR OLD.name IS DISTINCT FROM NEW.name
        OR OLD.description IS DISTINCT FROM NEW.description
        OR OLD.position IS DISTINCT FROM NEW.position
        OR OLD.optional IS DISTINCT FROM NEW.optional
        OR (OLD.flow_slot_namespace_id, OLD.flow_slot_id) IS DISTINCT FROM (NEW.flow_slot_namespace_id, NEW.flow_slot_id)
        OR (OLD.for_each_variable_namespace_id, OLD.for_each_variable_id) IS DISTINCT FROM (NEW.for_each_variable_namespace_id, NEW.for_each_variable_id)
        OR OLD.repeated IS DISTINCT FROM NEW.repeated
        OR (OLD.decision_rule_namespace_id, OLD.decision_rule_id) IS DISTINCT FROM (NEW.decision_rule_namespace_id, NEW.decision_rule_id)
        OR (OLD.failure_rule_namespace_id, OLD.failure_rule_id) IS DISTINCT FROM (NEW.failure_rule_namespace_id, NEW.failure_rule_id)
        OR OLD.decision_overridable IS DISTINCT FROM NEW.decision_overridable
        OR OLD.waits_for_batch IS DISTINCT FROM NEW.waits_for_batch
        OR OLD.blocking IS DISTINCT FROM NEW.blocking) EXECUTE FUNCTION guard_procedure_template_step_relation();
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
-- Rejects a time limit added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_step_time_limits_guard AFTER INSERT OR DELETE ON procedure_template_step_time_limits
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed time limit of a template that is not a draft.
CREATE TRIGGER procedure_template_step_time_limits_guard_update AFTER UPDATE OF step_namespace_id, step_id, from_step_namespace_id, from_step_id, parent_template_namespace_id, parent_template_id, duration_variable_namespace_id, duration_variable_id ON procedure_template_step_time_limits
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.from_step_namespace_id, OLD.from_step_id) IS DISTINCT FROM (NEW.from_step_namespace_id, NEW.from_step_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.duration_variable_namespace_id, OLD.duration_variable_id) IS DISTINCT FROM (NEW.duration_variable_namespace_id, NEW.duration_variable_id)) EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a slot binding added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_slot_bindings_guard AFTER INSERT OR DELETE ON procedure_template_slot_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a changed slot binding of a template that is not a draft.
CREATE TRIGGER procedure_template_slot_bindings_guard_update AFTER UPDATE OF step_namespace_id, step_id, child_slot_namespace_id, child_slot_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id, parent_asset_model_namespace_id, parent_asset_model_id, child_role_id, parent_role_id, child_minimum_count, child_maximum_count ON procedure_template_slot_bindings
    FOR EACH ROW WHEN ((OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id)
        OR (OLD.child_slot_namespace_id, OLD.child_slot_id) IS DISTINCT FROM (NEW.child_slot_namespace_id, NEW.child_slot_id)
        OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id)
        OR (OLD.child_template_namespace_id, OLD.child_template_id) IS DISTINCT FROM (NEW.child_template_namespace_id, NEW.child_template_id)
        OR (OLD.parent_slot_namespace_id, OLD.parent_slot_id) IS DISTINCT FROM (NEW.parent_slot_namespace_id, NEW.parent_slot_id)
        OR (OLD.child_asset_model_namespace_id, OLD.child_asset_model_id) IS DISTINCT FROM (NEW.child_asset_model_namespace_id, NEW.child_asset_model_id)
        OR (OLD.parent_asset_model_namespace_id, OLD.parent_asset_model_id) IS DISTINCT FROM (NEW.parent_asset_model_namespace_id, NEW.parent_asset_model_id)
        OR OLD.child_role_id IS DISTINCT FROM NEW.child_role_id
        OR OLD.parent_role_id IS DISTINCT FROM NEW.parent_role_id
        OR OLD.child_minimum_count IS DISTINCT FROM NEW.child_minimum_count
        OR OLD.child_maximum_count IS DISTINCT FROM NEW.child_maximum_count) EXECUTE FUNCTION guard_procedure_template_step_relation();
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

-- Guards a row whose `resource_id` names the template it belongs to. A row of
-- another resource finds no template and passes.
CREATE FUNCTION guard_procedure_template_resource_member() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        PERFORM public.require_draft_procedure_template(OLD.resource_namespace_id, OLD.resource_id);
        RETURN OLD;
    END IF;
    PERFORM public.require_draft_procedure_template(NEW.resource_namespace_id, NEW.resource_id);
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_resource_member() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_resource_member() FROM PUBLIC;
-- Rejects a variable added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_variables_freeze AFTER INSERT OR DELETE ON procedure_template_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a changed variable of a template that is not a draft.
CREATE TRIGGER procedure_template_variables_freeze_update AFTER UPDATE OF name, description, direction_id, fillable_after_close, previous_of_variable_namespace_id, previous_of_variable_id ON procedure_template_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a choice added to or removed from a template that is not a draft.
CREATE TRIGGER declaration_choices_freeze AFTER INSERT OR DELETE ON declaration_choices
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_resource_member();
-- Rejects a changed choice of a template that is not a draft.
CREATE TRIGGER declaration_choices_freeze_update AFTER UPDATE OF choice, position, is_default ON declaration_choices
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_resource_member();
-- Rejects a rule added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_rules_freeze AFTER INSERT OR DELETE ON procedure_template_rules
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a read of a rule added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_rule_reads_freeze AFTER INSERT OR DELETE ON procedure_template_rule_reads
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a compared pair added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_rule_number_pairs_freeze AFTER INSERT OR DELETE ON procedure_template_rule_number_pairs
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a call binding added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_call_bindings_freeze AFTER INSERT OR DELETE ON procedure_template_call_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a property variable added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_property_variables_freeze AFTER INSERT OR DELETE ON procedure_template_property_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_resource_member();
-- Rejects a derived variable added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_derived_variables_freeze AFTER INSERT OR DELETE ON procedure_template_derived_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_resource_member();
-- Rejects an argument of a derived variable added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_derived_arguments_freeze AFTER INSERT OR DELETE ON procedure_template_derived_arguments
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_resource_member();
-- Rejects a constraint added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_constraints_freeze AFTER INSERT OR DELETE ON procedure_template_constraints
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects an argument of a constraint added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_constraint_arguments_freeze AFTER INSERT OR DELETE ON procedure_template_constraint_arguments
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a statement added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_statements_freeze AFTER INSERT OR DELETE ON procedure_template_statements
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects an origin requirement added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_origin_requirements_freeze AFTER INSERT OR DELETE ON procedure_template_origin_requirements
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects an origin condition added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_origin_conditions_freeze AFTER INSERT OR DELETE ON procedure_template_origin_conditions
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects an argument of an origin condition added to or removed from a template that is not a draft.
CREATE TRIGGER procedure_template_origin_condition_arguments_freeze AFTER INSERT OR DELETE ON procedure_template_origin_condition_arguments
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();

-- Keeps a call binding to an alternative of its step, between a variable of the
-- callee and one of the step's template of one kind, of commensurable units and
-- compatible roles, passing an element only of the collection the step iterates,
-- and with one writer of each parent variable per path.
CREATE FUNCTION guard_procedure_template_call_binding() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id)
            = (NEW.step_namespace_id, NEW.step_id, NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (alternative.child_template_namespace_id, alternative.child_template_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND (alternative.organization_namespace_id, alternative.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ) THEN
        RAISE EXCEPTION 'callee is not a step alternative' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_variables child
        WHERE (child.namespace_id, child.id) = (NEW.child_variable_namespace_id, NEW.child_variable_id)
          AND (child.procedure_template_namespace_id, child.procedure_template_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND (child.organization_namespace_id, child.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
    ) THEN
        RAISE EXCEPTION 'child variable belongs to another template' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_variables parent
        WHERE (parent.namespace_id, parent.id) = (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (parent.procedure_template_namespace_id, parent.procedure_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (parent.organization_namespace_id, parent.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ) THEN
        RAISE EXCEPTION 'parent variable belongs to another template' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.value_declarations child
        JOIN public.value_declarations parent ON (parent.namespace_id, parent.id) = (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (parent.organization_namespace_id, parent.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (parent.owner_namespace_id, parent.owner_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (template.organization_namespace_id, template.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE (child.namespace_id, child.id) = (NEW.child_variable_namespace_id, NEW.child_variable_id)
          AND (child.organization_namespace_id, child.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
          AND (child.owner_namespace_id, child.owner_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND child.value_kind_id <> parent.value_kind_id AND NOT (child.value_kind_id = 'asset' AND parent.value_kind_id = 'asset_collection')
    ) THEN
        RAISE EXCEPTION 'binding kinds differ' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.value_declarations child
        JOIN public.value_declarations parent ON (parent.namespace_id, parent.id) = (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (parent.organization_namespace_id, parent.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (parent.owner_namespace_id, parent.owner_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (template.organization_namespace_id, template.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE (child.namespace_id, child.id) = (NEW.child_variable_namespace_id, NEW.child_variable_id)
          AND (child.organization_namespace_id, child.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
          AND (child.owner_namespace_id, child.owner_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND child.value_kind_id = 'number' AND parent.value_kind_id = 'number'
          AND (public.ucum_is_commensurable(coalesce(child.unit, '1'), coalesce(parent.unit, '1')) IS NOT TRUE
              OR child.quantity_kind_id <> parent.quantity_kind_id)
    ) THEN
        RAISE EXCEPTION 'binding units differ' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.value_declarations child
        JOIN public.value_declarations parent ON (parent.namespace_id, parent.id) = (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (parent.organization_namespace_id, parent.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (parent.owner_namespace_id, parent.owner_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (template.organization_namespace_id, template.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE (child.namespace_id, child.id) = (NEW.child_variable_namespace_id, NEW.child_variable_id)
          AND (child.organization_namespace_id, child.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
          AND (child.owner_namespace_id, child.owner_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND child.role_id IS NOT NULL AND parent.role_id IS NOT NULL
          AND NOT EXISTS (SELECT 1 FROM public.slot_role_pairs pair WHERE pair.child_role_id = child.role_id AND pair.parent_role_id = parent.role_id)
    ) THEN
        RAISE EXCEPTION 'binding roles are incompatible' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.child_value_kind_id = 'asset' AND NEW.parent_value_kind_id = 'asset_collection' AND EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id)
          AND (step.organization_namespace_id, step.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (step.parent_template_namespace_id, step.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (step.for_each_variable_namespace_id, step.for_each_variable_id) IS DISTINCT FROM (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
    ) THEN
        RAISE EXCEPTION 'collection is not iterated by this step' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.child_direction_id = 'output' AND EXISTS (
        SELECT 1 FROM public.procedure_template_call_bindings other
        WHERE (other.parent_variable_namespace_id, other.parent_variable_id) = (NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (other.namespace_id, other.id) <> (NEW.namespace_id, NEW.id)
          AND (other.organization_namespace_id, other.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (other.parent_template_namespace_id, other.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND other.child_direction_id = 'output'
          AND ((other.step_namespace_id, other.step_id) <> (NEW.step_namespace_id, NEW.step_id)
              OR (other.child_template_namespace_id, other.child_template_id) = (NEW.child_template_namespace_id, NEW.child_template_id))
    ) THEN
        RAISE EXCEPTION 'parent variable has multiple writers' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_call_bindings other
        WHERE (other.step_namespace_id, other.step_id, other.parent_variable_namespace_id, other.parent_variable_id)
            = (NEW.step_namespace_id, NEW.step_id, NEW.parent_variable_namespace_id, NEW.parent_variable_id)
          AND (other.organization_namespace_id, other.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (other.parent_template_namespace_id, other.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id)
          AND (other.child_direction_id = 'output') <> (NEW.child_direction_id = 'output')
    ) THEN
        RAISE EXCEPTION 'step takes a variable it writes, so declare a previous variable to take the pass before' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_call_binding() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_call_binding() FROM PUBLIC;
-- Rejects a call binding outside its step, its frames, its kinds, its units, its roles or its one writer per path, or taking what its own step writes.
CREATE TRIGGER procedure_template_call_bindings_guard BEFORE INSERT ON procedure_template_call_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_call_binding();

-- Keeps the name of a callee output that may end without a value equal to the callee's own, published and so unchanging.
CREATE FUNCTION guard_procedure_template_call_binding_empty_output() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NEW.child_empty_output_name IS DISTINCT FROM (
        SELECT child.name FROM public.procedure_template_variables child
        JOIN public.value_declarations declaration ON (declaration.namespace_id, declaration.id) = (child.namespace_id, child.id)
          AND (declaration.owner_namespace_id, declaration.owner_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
        WHERE (child.namespace_id, child.id) = (NEW.child_variable_namespace_id, NEW.child_variable_id)
          AND (child.procedure_template_namespace_id, child.procedure_template_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
          AND (child.organization_namespace_id, child.organization_id) = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id)
          AND child.direction_id = 'output' AND declaration.nullable
          AND declaration.default_float IS NULL AND declaration.default_integer IS NULL
          AND declaration.default_boolean IS NULL AND declaration.default_text IS NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.declaration_choices choice
              WHERE (choice.declaration_namespace_id, choice.declaration_id) = (NEW.child_variable_namespace_id, NEW.child_variable_id) AND choice.is_default
                AND (choice.resource_namespace_id, choice.resource_id) = (NEW.child_template_namespace_id, NEW.child_template_id)
                AND (choice.organization_namespace_id, choice.organization_id)
                  = (NEW.child_template_organization_namespace_id, NEW.child_template_organization_id))) THEN
        RAISE EXCEPTION 'binding misstates whether its output may end without a value' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_procedure_template_call_binding_empty_output() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_call_binding_empty_output() FROM PUBLIC;
-- Rejects a call binding misstating whether the output it binds may end without a value.
CREATE TRIGGER procedure_template_call_bindings_empty_output_guard AFTER INSERT ON procedure_template_call_bindings
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_call_binding_empty_output();

GRANT SELECT ON catalog_functions, catalog_function_parameters, model_property_declarations, procedure_template_origin_conditions TO aps_writer;

-- Keeps a property variable reading into a local and writing a property of assets.
CREATE FUNCTION guard_procedure_template_property_variable() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT NEW.writes AND EXISTS (
        SELECT 1 FROM public.procedure_template_variables variable
        WHERE (variable.namespace_id, variable.id) = (NEW.variable_namespace_id, NEW.variable_id)
          AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (NEW.resource_namespace_id, NEW.resource_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND variable.direction_id <> 'local'
    ) THEN
        RAISE EXCEPTION 'property variable is no local' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.writes AND (NEW.asset_variable_kind_id <> 'asset' OR EXISTS (
        SELECT 1 FROM public.model_property_declarations property
        WHERE (property.model_namespace_id, property.model_id) = (NEW.property_model_namespace_id, NEW.property_model_id)
          AND (property.namespace_id, property.id) = (NEW.property_namespace_id, NEW.property_id)
          AND NOT property.applies_to_assets
    )) THEN
        RAISE EXCEPTION 'property variable writes a property of the model' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_property_variable() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_property_variable() FROM PUBLIC;
-- Rejects a property variable reading outside a local or writing a property of the model, once its writer may read what it names.
CREATE TRIGGER procedure_template_property_variables_guard AFTER INSERT ON procedure_template_property_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_property_variable();

-- Keeps a property variable to a property of the model its asset variable declares or takes from its typing variable.
CREATE FUNCTION guard_procedure_template_property_variable_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.value_declarations asset_variable
        WHERE (asset_variable.owner_namespace_id, asset_variable.owner_id) = (NEW.resource_namespace_id, NEW.resource_id)
          AND (asset_variable.namespace_id, asset_variable.id) = (NEW.asset_variable_namespace_id, NEW.asset_variable_id)
          AND (asset_variable.organization_namespace_id, asset_variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND asset_variable.value_kind_id IN ('asset', 'asset_model')
    ) AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations asset_variable
        JOIN public.value_declarations modelled
          ON (modelled.owner_namespace_id, modelled.owner_id) = (NEW.resource_namespace_id, NEW.resource_id)
          AND (modelled.organization_namespace_id, modelled.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND ((modelled.namespace_id, modelled.id) = (asset_variable.namespace_id, asset_variable.id)
              OR (modelled.namespace_id, modelled.id) = (asset_variable.typing_declaration_namespace_id, asset_variable.typing_declaration_id))
        JOIN public.asset_model_ancestors ancestor
          ON (ancestor.descendant_model_namespace_id, ancestor.descendant_model_id) = (modelled.asset_model_namespace_id, modelled.asset_model_id)
        WHERE (asset_variable.owner_namespace_id, asset_variable.owner_id) = (NEW.resource_namespace_id, NEW.resource_id)
          AND (asset_variable.namespace_id, asset_variable.id) = (NEW.asset_variable_namespace_id, NEW.asset_variable_id)
          AND (asset_variable.organization_namespace_id, asset_variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND (ancestor.ancestor_model_namespace_id, ancestor.ancestor_model_id) = (NEW.property_model_namespace_id, NEW.property_model_id)
    ) THEN
        RAISE EXCEPTION 'property is not declared for the model of its variable' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_property_variable_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_property_variable_model() FROM PUBLIC;
-- Rejects a property variable of another model, once its writer may read what it names.
CREATE TRIGGER procedure_template_property_variables_model_guard AFTER INSERT ON procedure_template_property_variables
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_property_variable_model();

-- Keeps an origin requirement between an input of its template and a variable of another template,
-- an asset variable for an asset and an output of the kind of the input for a value.
CREATE FUNCTION guard_procedure_template_origin_requirement() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_variables input
        WHERE (input.namespace_id, input.id) = (NEW.input_variable_namespace_id, NEW.input_variable_id)
          AND (input.procedure_template_namespace_id, input.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (input.organization_namespace_id, input.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
          AND input.direction_id = 'input'
    ) THEN
        RAISE EXCEPTION 'origin requirement names a variable that is no input' USING ERRCODE = 'check_violation';
    END IF;
    IF (NEW.required_template_namespace_id, NEW.required_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) THEN
        RAISE EXCEPTION 'origin requirement names a variable of its own template' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.input_value_kind_id = 'asset' AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations required
        WHERE (required.owner_namespace_id, required.owner_id) = (NEW.required_template_namespace_id, NEW.required_template_id)
          AND (required.organization_namespace_id, required.organization_id) = (NEW.required_template_organization_namespace_id, NEW.required_template_organization_id)
          AND (required.namespace_id, required.id) = (NEW.required_variable_namespace_id, NEW.required_variable_id)
          AND required.value_kind_id = 'asset'
    ) THEN
        RAISE EXCEPTION 'origin requirement on an asset names a variable that is no asset' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.value_declarations required
        WHERE (required.owner_namespace_id, required.owner_id) = (NEW.required_template_namespace_id, NEW.required_template_id)
          AND (required.organization_namespace_id, required.organization_id) = (NEW.required_template_organization_namespace_id, NEW.required_template_organization_id)
          AND (required.namespace_id, required.id) = (NEW.required_variable_namespace_id, NEW.required_variable_id)
          AND required.value_kind_id = NEW.input_value_kind_id
    ) THEN
        RAISE EXCEPTION 'origin requirement kinds differ' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.input_value_kind_id <> 'asset' AND NOT EXISTS (
        SELECT 1 FROM public.procedure_template_variables required
        WHERE (required.namespace_id, required.id) = (NEW.required_variable_namespace_id, NEW.required_variable_id)
          AND (required.procedure_template_namespace_id, required.procedure_template_id) = (NEW.required_template_namespace_id, NEW.required_template_id)
          AND (required.organization_namespace_id, required.organization_id) = (NEW.required_template_organization_namespace_id, NEW.required_template_organization_id)
          AND required.direction_id = 'output'
    ) THEN
        RAISE EXCEPTION 'origin requirement on a value names a variable that is no output' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_origin_requirement() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_origin_requirement() FROM PUBLIC;
-- Rejects an origin requirement outside an input and a fitting variable of another template, once its writer may read what it names.
CREATE TRIGGER procedure_template_origin_requirements_guard AFTER INSERT ON procedure_template_origin_requirements
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_origin_requirement();

-- Keeps an origin condition to a boolean function used as a constraint.
CREATE FUNCTION guard_procedure_template_origin_condition() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.catalog_functions function
        WHERE function.id = NEW.catalog_function_id AND (function.use_id <> 'constraint' OR function.result_kind_id <> 'boolean')
    ) THEN
        RAISE EXCEPTION 'function has incompatible result or use' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_origin_condition() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_origin_condition() FROM PUBLIC;
-- Rejects an origin condition whose function is no constraint.
CREATE TRIGGER procedure_template_origin_conditions_guard AFTER INSERT ON procedure_template_origin_conditions
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_origin_condition();

-- Keeps the variable of an origin condition argument to the template of its side and to the kind of the parameter at its position.
CREATE FUNCTION guard_procedure_template_origin_condition_argument() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NEW.origin_variable_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations variable
        WHERE (variable.owner_namespace_id, variable.owner_id) = (NEW.required_template_namespace_id, NEW.required_template_id)
          AND (variable.namespace_id, variable.id) = (NEW.origin_variable_namespace_id, NEW.origin_variable_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.required_template_organization_namespace_id, NEW.required_template_organization_id)
    ) THEN
        RAISE EXCEPTION 'origin condition argument is outside the template of the required variable' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.requiring_variable_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations variable
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (template.organization_namespace_id, template.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE (variable.owner_namespace_id, variable.owner_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (variable.namespace_id, variable.id) = (NEW.requiring_variable_namespace_id, NEW.requiring_variable_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ) THEN
        RAISE EXCEPTION 'origin condition argument is outside the requiring template' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.origin_variable_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations variable
        JOIN public.procedure_template_origin_conditions condition ON (condition.namespace_id, condition.id) = (NEW.condition_namespace_id, NEW.condition_id)
          AND (condition.procedure_template_namespace_id, condition.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (condition.organization_namespace_id, condition.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        JOIN public.catalog_function_parameters parameter
          ON parameter.catalog_function_id = condition.catalog_function_id AND parameter.position = NEW.position AND parameter.value_kind_id = variable.value_kind_id
        WHERE (variable.owner_namespace_id, variable.owner_id) = (NEW.required_template_namespace_id, NEW.required_template_id)
          AND (variable.namespace_id, variable.id) = (NEW.origin_variable_namespace_id, NEW.origin_variable_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.required_template_organization_namespace_id, NEW.required_template_organization_id)
    ) THEN
        RAISE EXCEPTION 'function argument is incompatible' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.requiring_variable_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.value_declarations variable
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (template.organization_namespace_id, template.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        JOIN public.procedure_template_origin_conditions condition ON (condition.namespace_id, condition.id) = (NEW.condition_namespace_id, NEW.condition_id)
          AND (condition.procedure_template_namespace_id, condition.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (condition.organization_namespace_id, condition.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        JOIN public.catalog_function_parameters parameter
          ON parameter.catalog_function_id = condition.catalog_function_id AND parameter.position = NEW.position AND parameter.value_kind_id = variable.value_kind_id
        WHERE (variable.owner_namespace_id, variable.owner_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (variable.namespace_id, variable.id) = (NEW.requiring_variable_namespace_id, NEW.requiring_variable_id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ) THEN
        RAISE EXCEPTION 'function argument is incompatible' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_origin_condition_argument() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_origin_condition_argument() FROM PUBLIC;
-- Rejects an origin condition argument outside its templates or of another kind than its parameter, once its writer may read what it names.
CREATE TRIGGER procedure_template_origin_condition_arguments_guard AFTER INSERT ON procedure_template_origin_condition_arguments
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_origin_condition_argument();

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
            OR (previous_version_namespace_id, previous_version_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
        AND ((first_version_namespace_id, first_version_id) = (namespace_id, id)
            OR (organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (first_version_namespace_id, first_version_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((live_namespace_id, live_id) = (namespace_id, id)
            OR (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
                    OR (live_namespace_id, live_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
                AND (organization_namespace_id, organization_id, live_namespace_id, live_id, project_namespace_id, project_id)
                    IN (SELECT live.organization_namespace_id, live.organization_id, live.namespace_id, live.id, live.parent_namespace_id, live.parent_id
                        FROM public.resources live))));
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

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, description, position,
        optional, flow_slot_namespace_id, flow_slot_id, repeated, decision_overridable, waits_for_batch, blocking, archived),
    UPDATE (name, description, position, optional, flow_slot_namespace_id, flow_slot_id, repeated, decision_overridable, waits_for_batch, blocking), DELETE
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

GRANT SELECT, INSERT (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id,
        child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position, archived,
        child_template_archived),
    UPDATE (position), DELETE ON procedure_template_step_alternatives TO authenticated, bot_installation, delegated;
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

GRANT SELECT, INSERT, DELETE ON procedure_template_step_edges TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_step_edges ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_step_edges FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_step_edges_select ON procedure_template_step_edges FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_step_edges_insert ON procedure_template_step_edges FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template));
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

GRANT SELECT, INSERT, UPDATE (duration_variable_namespace_id, duration_variable_id), DELETE ON procedure_template_step_time_limits TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_template_step_time_limits ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_step_time_limits FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_template_step_time_limits_select ON procedure_template_step_time_limits FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_step_time_limits_insert ON procedure_template_step_time_limits FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template));
CREATE POLICY procedure_template_step_time_limits_update ON procedure_template_step_time_limits FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_time_limits_delete ON procedure_template_step_time_limits FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_step_time_limits_archived_insert ON procedure_template_step_time_limits AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_time_limits_archived_update ON procedure_template_step_time_limits AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived)
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_step_time_limits_archived_delete ON procedure_template_step_time_limits AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY procedure_template_step_time_limits_blocked_select ON procedure_template_step_time_limits AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_step_time_limits_blocked_insert ON procedure_template_step_time_limits AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_step_time_limits_blocked_update ON procedure_template_step_time_limits AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_step_time_limits_blocked_delete ON procedure_template_step_time_limits AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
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
        AND (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template)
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
        AND (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template)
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

-- The template tables of the variable stack, which a writer of the template writes and its readers read.
GRANT SELECT, INSERT, DELETE ON procedure_template_rules TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_rules_select ON procedure_template_rules FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_rules_insert ON procedure_template_rules FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_rules_delete ON procedure_template_rules FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_rules_blocked ON procedure_template_rules AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_rule_reads TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_rule_reads_select ON procedure_template_rule_reads FOR SELECT TO authenticated, bot_installation, delegated
    USING ((procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule));
CREATE POLICY procedure_template_rule_reads_insert ON procedure_template_rule_reads FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule
        WHERE (rule.organization_namespace_id, rule.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (rule.procedure_template_namespace_id, rule.procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_rule_reads_delete ON procedure_template_rule_reads FOR DELETE TO authenticated, bot_installation, delegated
    USING ((procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule
        WHERE (rule.organization_namespace_id, rule.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (rule.procedure_template_namespace_id, rule.procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_rule_reads_blocked ON procedure_template_rule_reads AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_rule_number_pairs TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_rule_number_pairs_select ON procedure_template_rule_number_pairs FOR SELECT TO authenticated, bot_installation, delegated
    USING ((procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule));
CREATE POLICY procedure_template_rule_number_pairs_insert ON procedure_template_rule_number_pairs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND (procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule
        WHERE (rule.organization_namespace_id, rule.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (rule.procedure_template_namespace_id, rule.procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_rule_number_pairs_delete ON procedure_template_rule_number_pairs FOR DELETE TO authenticated, bot_installation, delegated
    USING ((procedure_template_namespace_id, procedure_template_id, rule_namespace_id, rule_id)
        IN (SELECT rule.procedure_template_namespace_id, rule.procedure_template_id, rule.namespace_id, rule.id FROM public.procedure_template_rules rule
        WHERE (rule.organization_namespace_id, rule.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (rule.procedure_template_namespace_id, rule.procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_rule_number_pairs_blocked ON procedure_template_rule_number_pairs AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_call_bindings TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_call_bindings_select ON procedure_template_call_bindings FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_call_bindings_insert ON procedure_template_call_bindings FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((child_template_organization_namespace_id, child_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (child_template_namespace_id, child_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_call_bindings_delete ON procedure_template_call_bindings FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_call_bindings_blocked ON procedure_template_call_bindings AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_call_bindings_blocked_callee ON procedure_template_call_bindings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((child_template_organization_namespace_id, child_template_organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_call_bindings_batch_read ON procedure_template_call_bindings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (batch_asset_model_id IS NULL
        OR ((batch_asset_model_organization_namespace_id, batch_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (batch_asset_model_namespace_id, batch_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedure_template_call_bindings_blocked_batch ON procedure_template_call_bindings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (batch_asset_model_id IS NULL
        OR NOT ((batch_asset_model_organization_namespace_id, batch_asset_model_organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_property_variables TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_property_variables_select ON procedure_template_property_variables FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_property_variables_delete ON procedure_template_property_variables FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_property_variables_blocked ON procedure_template_property_variables AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_derived_variables TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_derived_variables_select ON procedure_template_derived_variables FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_derived_variables_insert ON procedure_template_derived_variables FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (resource_namespace_id, resource_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template));
CREATE POLICY procedure_template_derived_variables_delete ON procedure_template_derived_variables FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_derived_variables_blocked ON procedure_template_derived_variables AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_derived_arguments TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_derived_arguments_select ON procedure_template_derived_arguments FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_derived_arguments_insert ON procedure_template_derived_arguments FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_derived_arguments_delete ON procedure_template_derived_arguments FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_derived_arguments_blocked ON procedure_template_derived_arguments AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_constraints TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_constraints_select ON procedure_template_constraints FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_constraints_insert ON procedure_template_constraints FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_constraints_delete ON procedure_template_constraints FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_constraints_blocked ON procedure_template_constraints AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_constraint_arguments TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_constraint_arguments_select ON procedure_template_constraint_arguments FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_constraint_arguments_insert ON procedure_template_constraint_arguments FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_constraint_arguments_delete ON procedure_template_constraint_arguments FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_constraint_arguments_blocked ON procedure_template_constraint_arguments AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_statements TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_statements_select ON procedure_template_statements FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_statements_insert ON procedure_template_statements FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_statements_delete ON procedure_template_statements FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_statements_blocked ON procedure_template_statements AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_origin_requirements TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_origin_requirements_select ON procedure_template_origin_requirements FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_origin_requirements_delete ON procedure_template_origin_requirements FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_origin_requirements_blocked ON procedure_template_origin_requirements AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_origin_requirements_blocked_required ON procedure_template_origin_requirements AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((required_template_organization_namespace_id, required_template_organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_origin_conditions TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_origin_conditions_select ON procedure_template_origin_conditions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_origin_conditions_insert ON procedure_template_origin_conditions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_origin_conditions_delete ON procedure_template_origin_conditions FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_origin_conditions_blocked ON procedure_template_origin_conditions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, DELETE ON procedure_template_origin_condition_arguments TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_origin_condition_arguments_select ON procedure_template_origin_condition_arguments FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_origin_condition_arguments_delete ON procedure_template_origin_condition_arguments FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY procedure_template_origin_condition_arguments_blocked ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY procedure_template_origin_condition_arguments_blocked_required ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((required_template_organization_namespace_id, required_template_organization_id) IN (SELECT * FROM authz.blocking_organizations())));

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
-- Records every new or deleted `procedure_template_step_edges` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_edges_audit AFTER INSERT OR DELETE ON procedure_template_step_edges
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_step_edges` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_edges_update_audit AFTER UPDATE ON procedure_template_step_edges
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `procedure_template_step_time_limits` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_time_limits_audit AFTER INSERT OR DELETE ON procedure_template_step_time_limits
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `procedure_template_step_time_limits` row in connetto's `audit_events`.
CREATE TRIGGER procedure_template_step_time_limits_update_audit AFTER UPDATE ON procedure_template_step_time_limits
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
