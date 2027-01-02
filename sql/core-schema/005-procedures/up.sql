CREATE TABLE public.values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (resource_namespace_id, resource_id, namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    owner_kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (owner_kind = 'ownable'::authz.resource_kind),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, resource_namespace_id, resource_id, owner_kind, archived)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived)
        ON UPDATE CASCADE ON DELETE CASCADE,
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, archived),
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    declaration_owner_namespace_id UUID NOT NULL,
    declaration_owner_id UUID NOT NULL,
    value_kind_id TEXT NOT NULL,
    storage_id public.value_storage NOT NULL,
    FOREIGN KEY (value_kind_id, storage_id) REFERENCES value_kinds (id, storage_id),
    CONSTRAINT values_declaration_fkey FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, value_kind_id, storage_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id) DEFERRABLE INITIALLY DEFERRED,
    float_value DOUBLE PRECISION CONSTRAINT values_float_finite CHECK (float_value > '-Infinity'::DOUBLE PRECISION AND float_value < 'Infinity'::DOUBLE PRECISION),
    integer_value BIGINT,
    boolean_value BOOLEAN,
    text_value TEXT CHECK (text_value <> '' AND length(text_value) <= 65536),
    instant_value TIMESTAMPTZ,
    point_value GEOGRAPHY(POINT, 4326),
    uuid_value UUID,
    bound_asset_model_namespace_id UUID,
    bound_asset_model_id UUID,
    CHECK ((bound_asset_model_namespace_id IS NULL) = (bound_asset_model_id IS NULL)),
    FOREIGN KEY (bound_asset_model_namespace_id, bound_asset_model_id) REFERENCES asset_models (namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    bound_asset_namespace_id UUID,
    bound_asset_id UUID,
    CHECK ((bound_asset_namespace_id IS NULL) = (bound_asset_id IS NULL)),
    bound_asset_model_copy_namespace_id UUID GENERATED ALWAYS AS (CASE WHEN bound_asset_id IS NOT NULL THEN bound_asset_model_namespace_id END) STORED,
    bound_asset_model_copy_id UUID GENERATED ALWAYS AS (CASE WHEN bound_asset_id IS NOT NULL THEN bound_asset_model_id END) STORED,
    CHECK ((bound_asset_id IS NULL) = (bound_asset_model_copy_namespace_id IS NULL) AND (bound_asset_id IS NULL) = (bound_asset_model_copy_id IS NULL)),
    CONSTRAINT values_asset_fkey FOREIGN KEY (bound_asset_namespace_id, bound_asset_id, bound_asset_model_copy_namespace_id, bound_asset_model_copy_id)
        REFERENCES assets (namespace_id, id, model_namespace_id, model_id) DEFERRABLE INITIALLY DEFERRED,
    role_id TEXT,
    CONSTRAINT values_declaration_role_fkey FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, role_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, role_id) DEFERRABLE INITIALLY DEFERRED,
    maximum_length INTEGER,
    CONSTRAINT values_declaration_maximum_length_fkey FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, maximum_length)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, maximum_length) DEFERRABLE INITIALLY DEFERRED,
    clock_checked BOOLEAN,
    CONSTRAINT values_exact_storage CHECK (
        (storage_id = 'float') = (float_value IS NOT NULL)
        AND (storage_id = 'integer') = (integer_value IS NOT NULL)
        AND (storage_id = 'boolean') = (boolean_value IS NOT NULL)
        AND (storage_id = 'text') = (text_value IS NOT NULL)
        AND (storage_id = 'instant') = (instant_value IS NOT NULL)
        AND (storage_id = 'point') = (point_value IS NOT NULL)
        AND (storage_id = 'uuid') = (uuid_value IS NOT NULL)
        AND (storage_id IN ('asset', 'asset_model')) = (bound_asset_model_id IS NOT NULL)
        AND (storage_id = 'asset' OR bound_asset_id IS NULL)),
    CONSTRAINT values_kind_metadata CHECK (
        (storage_id IN ('asset', 'asset_collection')
            AND table_name_id NOT IN ('procedure_template_origin_condition_values', 'procedure_template_constraint_argument_values')) = (role_id IS NOT NULL)
        AND (storage_id = 'text' AND value_kind_id NOT IN ('choice', 'molecular_formula')) = (maximum_length IS NOT NULL)
        AND (value_kind_id = 'instant') = (clock_checked IS NOT NULL)),
    CONSTRAINT values_text_length CHECK (length(text_value) <= maximum_length),
    CONSTRAINT values_json CHECK (value_kind_id <> 'json' OR text_value IS JSON),
    CONSTRAINT values_molecular_formula CHECK (value_kind_id <> 'molecular_formula' OR must_be_molecular_formula(text_value)),
    CONSTRAINT values_declaration_clock_checked_fkey FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, clock_checked)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, clock_checked) DEFERRABLE INITIALLY DEFERRED,
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, table_name_id),
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, storage_id),
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, storage_id, organization_namespace_id, organization_id),
    UNIQUE (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id)
);
COMMENT ON TABLE public.values IS 'A value of a declaration, owned by a run, a model, an asset or a template, whose owner row the table of `table_name_id` holds.';
COMMENT ON COLUMN public.values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN public.values.id IS 'Identifier of the value.';
COMMENT ON COLUMN public.values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN public.values.organization_id IS 'connetto organization owning the resource that owns the value.';
COMMENT ON COLUMN public.values.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN public.values.resource_id IS 'Resource owning the value, a run, a model, an asset or a template.';
COMMENT ON COLUMN public.values.owner_kind IS 'Resource kind of the owner, fixed to `''ownable''`.';
COMMENT ON COLUMN public.values.archived IS 'Archive state copied from the owning resource.';
COMMENT ON COLUMN public.values.table_name_id IS 'Table holding the owner row of the value.';
COMMENT ON COLUMN public.values.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN public.values.declaration_id IS 'Declaration the value is a value of.';
COMMENT ON COLUMN public.values.declaration_owner_namespace_id IS 'Namespace of `declaration_owner_id`.';
COMMENT ON COLUMN public.values.declaration_owner_id IS 'Owner of the declaration, a resource or, for a parameter, a catalog function.';
COMMENT ON COLUMN public.values.value_kind_id IS 'Kind of the value.';
COMMENT ON COLUMN public.values.storage_id IS 'Storage of `value_kind_id`.';
COMMENT ON COLUMN public.values.float_value IS 'A number.';
COMMENT ON COLUMN public.values.integer_value IS 'An integer.';
COMMENT ON COLUMN public.values.boolean_value IS 'A boolean.';
COMMENT ON COLUMN public.values.text_value IS 'A text, a choice, a molecular formula or a JSON document.';
COMMENT ON COLUMN public.values.instant_value IS 'An instant.';
COMMENT ON COLUMN public.values.point_value IS 'A point on the Earth.';
COMMENT ON COLUMN public.values.uuid_value IS 'A UUID.';
COMMENT ON COLUMN public.values.bound_asset_model_namespace_id IS 'Namespace of `bound_asset_model_id`.';
COMMENT ON COLUMN public.values.bound_asset_model_id IS 'Model of an asset value, or the model an `asset_model` value names.';
COMMENT ON COLUMN public.values.bound_asset_namespace_id IS 'Namespace of `bound_asset_id`.';
COMMENT ON COLUMN public.values.bound_asset_id IS 'Asset of an asset value, absent for an asset known by its model.';
COMMENT ON COLUMN public.values.bound_asset_model_copy_namespace_id IS '`bound_asset_model_namespace_id` where `bound_asset_id` is present.';
COMMENT ON COLUMN public.values.bound_asset_model_copy_id IS '`bound_asset_model_id` where `bound_asset_id` is present.';
COMMENT ON COLUMN public.values.role_id IS 'Role of the declaration, copied from it.';
COMMENT ON COLUMN public.values.maximum_length IS 'Greatest number of characters of the declaration, copied from it.';
COMMENT ON COLUMN public.values.clock_checked IS 'Whether the declaration compares an instant with the clock of the server, copied from it.';
-- Supports lookups by `resource_id` and the cascade from `resources`.
CREATE INDEX ON public.values (organization_namespace_id, organization_id, resource_namespace_id, resource_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON public.values (table_name_id);
-- Supports the foreign key check from `value_kinds`.
CREATE INDEX ON public.values (value_kind_id, storage_id);
-- Supports lookups by `declaration_id` and the foreign key checks from `value_declarations`.
CREATE INDEX ON public.values (declaration_namespace_id, declaration_id, declaration_owner_namespace_id, declaration_owner_id);
-- Supports lookups by `bound_asset_model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON public.values (bound_asset_model_namespace_id, bound_asset_model_id);
-- Supports lookups by `bound_asset_id` and the foreign key check from `assets`.
CREATE INDEX ON public.values (bound_asset_namespace_id, bound_asset_id);
INSERT INTO table_names (id) VALUES ('values'), ('procedure_values'), ('model_property_values'), ('asset_property_values'),
    ('procedure_template_argument_values'), ('procedure_template_origin_condition_values'), ('procedure_template_constraint_argument_values');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES
    ('values', 'values'),
    ('procedure_values', 'values'), ('procedure_values', 'procedure_values'),
    ('model_property_values', 'values'), ('model_property_values', 'model_property_values'),
    ('asset_property_values', 'values'), ('asset_property_values', 'asset_property_values'),
    ('procedure_template_argument_values', 'values'), ('procedure_template_argument_values', 'procedure_template_argument_values'),
    ('procedure_template_origin_condition_values', 'values'), ('procedure_template_origin_condition_values', 'procedure_template_origin_condition_values'),
    ('procedure_template_constraint_argument_values', 'values'), ('procedure_template_constraint_argument_values', 'procedure_template_constraint_argument_values');

CREATE TABLE asset_collection_elements (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    collection_namespace_id UUID NOT NULL,
    collection_id UUID NOT NULL,
    collection_resource_namespace_id UUID NOT NULL,
    collection_resource_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, collection_resource_namespace_id, collection_resource_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    storage_id public.value_storage NOT NULL GENERATED ALWAYS AS ('asset_collection'::public.value_storage) STORED,
    FOREIGN KEY (collection_resource_namespace_id, collection_resource_id, collection_namespace_id, collection_id, storage_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, storage_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    position INTEGER NOT NULL,
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    FOREIGN KEY (asset_namespace_id, asset_id) REFERENCES assets (namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT asset_collection_elements_collection_asset_key UNIQUE (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id,
        asset_namespace_id, asset_id, organization_namespace_id, organization_id),
    CONSTRAINT asset_collection_elements_collection_position_key UNIQUE (collection_resource_namespace_id, collection_resource_id, collection_namespace_id, collection_id, position,
        organization_namespace_id, organization_id)
);
COMMENT ON TABLE asset_collection_elements IS 'An asset of a collection value at a position.';
COMMENT ON COLUMN asset_collection_elements.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN asset_collection_elements.id IS 'Identifier of the element.';
COMMENT ON COLUMN asset_collection_elements.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_collection_elements.organization_id IS 'connetto organization owning the resource that owns the collection.';
COMMENT ON COLUMN asset_collection_elements.collection_namespace_id IS 'Namespace of `collection_id`.';
COMMENT ON COLUMN asset_collection_elements.collection_id IS 'Collection value holding the asset.';
COMMENT ON COLUMN asset_collection_elements.collection_resource_namespace_id IS 'Namespace of `collection_resource_id`.';
COMMENT ON COLUMN asset_collection_elements.collection_resource_id IS 'Resource owning the collection.';
COMMENT ON COLUMN asset_collection_elements.storage_id IS 'Constant `asset_collection`, the storage of the collection.';
COMMENT ON COLUMN asset_collection_elements.position IS 'Place of the asset in the collection.';
COMMENT ON COLUMN asset_collection_elements.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN asset_collection_elements.asset_id IS 'Asset the collection holds.';
-- Supports lookups by `collection_resource_id` and the cascade from `resources`.
CREATE INDEX ON asset_collection_elements (organization_namespace_id, organization_id, collection_resource_namespace_id, collection_resource_id);
-- Supports lookups by `asset_id` and the foreign key check from `assets`.
CREATE INDEX ON asset_collection_elements (asset_namespace_id, asset_id);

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
    iteration BIGINT NOT NULL DEFAULT 1 CHECK (iteration >= 1),
    for_each_value_namespace_id UUID,
    for_each_value_id UUID,
    for_each_asset_namespace_id UUID,
    for_each_asset_id UUID,
    for_each_value_owner_namespace_id UUID GENERATED ALWAYS AS (CASE WHEN for_each_value_id IS NOT NULL THEN parent_procedure_namespace_id END) STORED,
    for_each_value_owner_id UUID GENERATED ALWAYS AS (CASE WHEN for_each_value_id IS NOT NULL THEN parent_procedure_id END) STORED,
    CONSTRAINT procedures_for_each_sample CHECK ((for_each_value_namespace_id IS NULL) = (for_each_value_id IS NULL)
        AND (for_each_value_id IS NULL) = (for_each_asset_namespace_id IS NULL) AND (for_each_asset_namespace_id IS NULL) = (for_each_asset_id IS NULL)
        AND (for_each_asset_id IS NULL) = (for_each_value_owner_namespace_id IS NULL) AND (for_each_value_owner_namespace_id IS NULL) = (for_each_value_owner_id IS NULL)),
    CONSTRAINT procedures_for_each_asset_fkey FOREIGN KEY (for_each_value_namespace_id, for_each_value_id, for_each_value_owner_namespace_id, for_each_value_owner_id,
        for_each_asset_namespace_id, for_each_asset_id, organization_namespace_id, organization_id)
        REFERENCES asset_collection_elements (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id,
            asset_namespace_id, asset_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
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
    UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id),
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
    CHECK ((step_namespace_id IS NULL) = (step_id IS NULL))
);
COMMENT ON TABLE procedures IS 'A procedure is one execution of a published template. A composite template runs as a parent procedure whose children each execute one alternative of one of its steps, once, or over a share of the assets flowing through the step, at one iteration of a repeated step.';
COMMENT ON COLUMN procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedures.id IS 'Identifier of the connetto `resource` of kind `''ownable''` this procedure extends.';
COMMENT ON COLUMN procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedures.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN procedures.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN procedures.project_id IS 'connetto project holding the procedure.';
COMMENT ON COLUMN procedures.table_name_id IS 'Most concrete APS table holding this procedure.';
COMMENT ON COLUMN procedures.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedures.procedure_template_id IS 'Template the procedure executes.';
COMMENT ON COLUMN procedures.status_id IS 'Lifecycle status, `planned`, `in_progress`, `completed`, `failed`, `aborted` or `skipped`. Only a step is skipped, and skipping a non-optional step records a deviation whose reason is in `note`. A failed run reached its end without its goal, with the reason in `note`.';
COMMENT ON COLUMN procedures.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedures.parent_procedure_id IS 'Procedure whose step this procedure executes.';
COMMENT ON COLUMN procedures.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedures.parent_template_id IS 'Template of the parent procedure.';
COMMENT ON COLUMN procedures.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedures.step_id IS 'The step of the parent template this procedure executes.';
COMMENT ON COLUMN procedures.root_procedure_namespace_id IS 'Namespace of `root_procedure_id`.';
COMMENT ON COLUMN procedures.root_procedure_id IS 'Top-level procedure of the run this procedure belongs to, itself for a procedure without a parent.';
COMMENT ON COLUMN procedures.iteration IS 'Iteration of a repeated step this run performs, 1 for every other run.';
COMMENT ON COLUMN procedures.for_each_value_namespace_id IS 'Namespace of `for_each_value_id`.';
COMMENT ON COLUMN procedures.for_each_value_id IS 'Collection value of the parent run holding the sample this run performs its step on.';
COMMENT ON COLUMN procedures.for_each_asset_namespace_id IS 'Namespace of `for_each_asset_id`.';
COMMENT ON COLUMN procedures.for_each_asset_id IS 'Sample this run performs its step on, an asset of `for_each_value_id`.';
COMMENT ON COLUMN procedures.for_each_value_owner_namespace_id IS '`parent_procedure_namespace_id` where `for_each_value_id` is present.';
COMMENT ON COLUMN procedures.for_each_value_owner_id IS '`parent_procedure_id` where `for_each_value_id` is present, the run owning the collection.';
COMMENT ON COLUMN procedures.planned_for IS 'When the procedure is planned to happen.';
COMMENT ON COLUMN procedures.started_at IS 'When the procedure started, by the clock of the device that recorded it, which uploads the change later when offline. A time entered by hand may lie earlier, and none lies beyond the clock tolerance ahead.';
COMMENT ON COLUMN procedures.ended_at IS 'When the procedure completed, was aborted or was skipped, by the same device clock and under the same bound as `started_at`.';
COMMENT ON COLUMN procedures.performed_by_id IS 'connetto user who performed the procedure.';
COMMENT ON COLUMN procedures.performed_by_installation_namespace_id IS 'Namespace of `performed_by_installation_id`.';
COMMENT ON COLUMN procedures.performed_by_installation_id IS 'connetto app installation that performed the procedure.';
COMMENT ON COLUMN procedures.note IS 'Free-text note, editable in every status.';
COMMENT ON COLUMN procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN procedures.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN procedures.procedure_template_archived IS 'Archive state of the row named by `procedure_template_id`.';
COMMENT ON COLUMN procedures.parent_procedure_archived IS 'Archive state of the row named by `parent_procedure_id`.';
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
-- Supports lookups by `for_each_value_id` and `for_each_asset_id`, and the foreign key check from `asset_collection_elements`.
CREATE INDEX ON procedures (for_each_value_namespace_id, for_each_value_id, for_each_value_owner_namespace_id, for_each_value_owner_id, for_each_asset_namespace_id, for_each_asset_id,
    organization_namespace_id, organization_id);
INSERT INTO table_names (id) VALUES ('procedures');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('procedures', 'procedures');
UPDATE table_names SET instance_table_name_id = 'procedures' WHERE id = 'procedure_templates';

-- Lists the runs below those connetto grants the caller, at every depth, through
-- runs outside the organizations blocking the caller and within the caller's
-- read scope. A reader of a run reads its child runs, while an organization's
-- readers already read all of them through its grant.
CREATE FUNCTION readable_runs() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE readable (namespace_id, id) AS (
        SELECT run.namespace_id, run.id FROM public.procedures run
        WHERE (run.namespace_id, run.id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
          AND NOT ((run.organization_namespace_id, run.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
          AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
        UNION
        SELECT child.namespace_id, child.id FROM public.procedures child
        JOIN readable ON (readable.namespace_id, readable.id) = (child.parent_procedure_namespace_id, child.parent_procedure_id)
        WHERE child.parent_procedure_namespace_id IS NOT NULL
          AND NOT ((child.organization_namespace_id, child.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
          AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    )
    SELECT readable.namespace_id, readable.id FROM readable
$$;
ALTER FUNCTION readable_runs() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION readable_runs() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION readable_runs() TO authenticated, bot_installation, delegated;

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
-- Supports lookups by `asset_id` and the foreign key check from `assets`.
CREATE INDEX ON procedure_assets (asset_namespace_id, asset_id);
-- Supports lookups by `slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON procedure_assets (slot_namespace_id, slot_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `parent_procedure_asset_id` and the foreign key check from `procedure_assets`.
CREATE INDEX ON procedure_assets (parent_procedure_asset_namespace_id, parent_procedure_asset_id);
-- Supports lookups by `asset_model_id` and `slot_asset_model_id`, and the foreign key check from `asset_model_ancestors`.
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
    instructed_number_value DOUBLE PRECISION CHECK (instructed_number_value > '-Infinity'::double precision AND instructed_number_value < 'Infinity'::double precision),
    instructed_text_value TEXT CHECK (instructed_text_value <> '' AND length(instructed_text_value) <= 8192),
    instructed_boolean_value BOOLEAN,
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
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, archived) REFERENCES procedures (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_parameter_values IS 'The value a procedure records for a parameter its template declares, next to the value its step instructed. The status is a copy of the procedure''s, kept by the cascade.';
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
COMMENT ON COLUMN procedure_parameter_values.instructed_number_value IS 'Value the run was instructed to use for a number parameter, its parent''s step parameter, else the template default. The server copies it in when the value is recorded.';
COMMENT ON COLUMN procedure_parameter_values.instructed_text_value IS 'Value the run was instructed to use for a text parameter.';
COMMENT ON COLUMN procedure_parameter_values.instructed_boolean_value IS 'Value the run was instructed to use for a boolean parameter.';
COMMENT ON COLUMN procedure_parameter_values.deviation_reason IS 'Why the recorded value differs from the instructed one, or why a value outside a strict range stands.';
COMMENT ON COLUMN procedure_parameter_values.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `parameter_id` and the foreign key check from `procedure_template_parameters`.
CREATE INDEX ON procedure_parameter_values (parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id);
INSERT INTO table_names (id) VALUES ('procedure_parameter_values');

CREATE TABLE procedure_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_namespace_id, procedure_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('procedure_values'::public.table_kind) STORED,
    CONSTRAINT procedure_values_value_fkey FOREIGN KEY (procedure_namespace_id, procedure_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT procedure_values_archived_fkey FOREIGN KEY (procedure_namespace_id, procedure_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    CONSTRAINT procedure_values_procedure_fkey FOREIGN KEY (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    variable_namespace_id UUID NOT NULL,
    variable_id UUID NOT NULL,
    CONSTRAINT procedure_values_variable_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_values_value_owner_fkey FOREIGN KEY (procedure_namespace_id, procedure_id, namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    iteration BIGINT NOT NULL DEFAULT 1 CONSTRAINT procedure_values_iteration_from_one CHECK (iteration >= 1),
    version INTEGER NOT NULL,
    recorded_by_id UUID REFERENCES users (id),
    recorded_by_installation_namespace_id UUID,
    recorded_by_installation_id UUID,
    CHECK ((recorded_by_installation_namespace_id IS NULL) = (recorded_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, recorded_by_installation_namespace_id, recorded_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    CONSTRAINT procedure_values_one_recorder CHECK ((recorded_by_id IS NOT NULL) <> (recorded_by_installation_id IS NOT NULL)),
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT procedure_values_procedure_variable_version_key UNIQUE (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, iteration, version, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_values IS 'A value a run records for a variable of its template, at a version.';
COMMENT ON COLUMN procedure_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN procedure_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN procedure_values.table_name_id IS 'Constant `procedure_values`, the table of this row.';
COMMENT ON COLUMN procedure_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_values.organization_id IS 'connetto organization owning the run.';
COMMENT ON COLUMN procedure_values.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_values.procedure_id IS 'Run recording the value, which owns it.';
COMMENT ON COLUMN procedure_values.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_values.procedure_template_id IS 'Template of the run.';
COMMENT ON COLUMN procedure_values.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_values.variable_id IS 'Variable of the template of the run.';
COMMENT ON COLUMN procedure_values.iteration IS 'Pass of the repeated step a derived value covers, 1 for every other value.';
COMMENT ON COLUMN procedure_values.version IS 'Version of the value within its pass, 1 for the first and one more for each correction.';
COMMENT ON COLUMN procedure_values.recorded_by_id IS 'connetto user who recorded the value.';
COMMENT ON COLUMN procedure_values.recorded_by_installation_namespace_id IS 'Namespace of `recorded_by_installation_id`.';
COMMENT ON COLUMN procedure_values.recorded_by_installation_id IS 'connetto app installation that recorded the value.';
COMMENT ON COLUMN procedure_values.recorded_at IS 'When the server received the value.';
-- Supports lookups by `procedure_id` and the cascade from `procedures`.
CREATE INDEX ON procedure_values (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `variable_id` and its foreign key check.
CREATE INDEX ON procedure_values (variable_namespace_id, variable_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `recorded_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_values (recorded_by_id);
-- Supports lookups by `recorded_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_values (organization_namespace_id, organization_id, recorded_by_installation_namespace_id, recorded_by_installation_id);

-- Sets `recorded_at` to the clock of the server.
CREATE FUNCTION stamp_recorded_at() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.recorded_at := now();
    RETURN NEW;
END;
$$;
ALTER FUNCTION stamp_recorded_at() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION stamp_recorded_at() FROM PUBLIC;
-- Stamps `recorded_at` with the clock of the server on every new row.
CREATE TRIGGER procedure_values_stamp BEFORE INSERT ON procedure_values FOR EACH ROW EXECUTE FUNCTION stamp_recorded_at();

CREATE TABLE model_property_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (asset_model_namespace_id, asset_model_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('model_property_values'::public.table_kind) STORED,
    CONSTRAINT model_property_values_value_fkey FOREIGN KEY (asset_model_namespace_id, asset_model_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT model_property_values_archived_fkey FOREIGN KEY (asset_model_namespace_id, asset_model_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    asset_model_namespace_id UUID NOT NULL,
    asset_model_id UUID NOT NULL,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id)
        REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    FOREIGN KEY (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES model_property_declarations (model_namespace_id, model_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    declaration_model_namespace_id UUID NOT NULL,
    declaration_model_id UUID NOT NULL,
    CONSTRAINT model_property_values_declaration_owner_fkey FOREIGN KEY (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT model_property_values_value_owner_fkey FOREIGN KEY (asset_model_namespace_id, asset_model_id, namespace_id, id, organization_namespace_id, organization_id, declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT model_property_values_model_declaration_key UNIQUE (asset_model_namespace_id, asset_model_id, declaration_namespace_id, declaration_id, organization_namespace_id,
        organization_id)
);
COMMENT ON TABLE model_property_values IS 'A value of a property for a model and the models below it, unless one of them holds its own.';
COMMENT ON COLUMN model_property_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN model_property_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN model_property_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN model_property_values.table_name_id IS 'Constant `model_property_values`, the table of this row.';
COMMENT ON COLUMN model_property_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN model_property_values.organization_id IS 'connetto organization owning the model.';
COMMENT ON COLUMN model_property_values.asset_model_namespace_id IS 'Namespace of `asset_model_id`.';
COMMENT ON COLUMN model_property_values.asset_model_id IS 'Model the value is a property of, which owns it.';
COMMENT ON COLUMN model_property_values.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN model_property_values.declaration_id IS 'Property the value is a value of, declared by the model or a model above it.';
COMMENT ON COLUMN model_property_values.declaration_model_namespace_id IS 'Namespace of `declaration_model_id`.';
COMMENT ON COLUMN model_property_values.declaration_model_id IS 'Model declaring the property.';
-- Supports lookups by `declaration_id` and its foreign key checks.
CREATE INDEX ON model_property_values (declaration_namespace_id, declaration_id, declaration_model_namespace_id, declaration_model_id);

CREATE TABLE asset_property_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (asset_namespace_id, asset_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('asset_property_values'::public.table_kind) STORED,
    CONSTRAINT asset_property_values_value_fkey FOREIGN KEY (asset_namespace_id, asset_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT asset_property_values_archived_fkey FOREIGN KEY (asset_namespace_id, asset_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    FOREIGN KEY (asset_namespace_id, asset_id, organization_namespace_id, organization_id) REFERENCES assets (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    FOREIGN KEY (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES model_property_declarations (model_namespace_id, model_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    declaration_model_namespace_id UUID NOT NULL,
    declaration_model_id UUID NOT NULL,
    CONSTRAINT asset_property_values_declaration_owner_fkey FOREIGN KEY (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT asset_property_values_value_owner_fkey FOREIGN KEY (asset_namespace_id, asset_id, namespace_id, id, organization_namespace_id, organization_id, declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    holds_from TIMESTAMPTZ NOT NULL,
    version INTEGER NOT NULL,
    writing_procedure_namespace_id UUID,
    writing_procedure_id UUID,
    writing_procedure_template_namespace_id UUID,
    writing_procedure_template_id UUID,
    writing_variable_namespace_id UUID,
    writing_variable_id UUID,
    CHECK ((writing_procedure_namespace_id IS NULL) = (writing_procedure_id IS NULL) AND (writing_procedure_id IS NULL) = (writing_procedure_template_namespace_id IS NULL)
        AND (writing_procedure_template_namespace_id IS NULL) = (writing_procedure_template_id IS NULL)
        AND (writing_procedure_template_id IS NULL) = (writing_variable_namespace_id IS NULL) AND (writing_variable_namespace_id IS NULL) = (writing_variable_id IS NULL)),
    CONSTRAINT asset_property_values_writing_procedure_fkey FOREIGN KEY (writing_procedure_namespace_id, writing_procedure_id, writing_procedure_template_namespace_id,
        writing_procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT asset_property_values_writing_variable_fkey FOREIGN KEY (writing_procedure_template_namespace_id, writing_procedure_template_id, writing_variable_namespace_id, writing_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT asset_property_values_asset_declaration_holds_from_version_key UNIQUE (asset_namespace_id, asset_id, declaration_namespace_id, declaration_id, holds_from, version, organization_namespace_id, organization_id)
);
COMMENT ON TABLE asset_property_values IS 'A value of a property of an asset, holding from an instant, at a version, typed on the asset or written by a variable of a run.';
COMMENT ON COLUMN asset_property_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN asset_property_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN asset_property_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN asset_property_values.table_name_id IS 'Constant `asset_property_values`, the table of this row.';
COMMENT ON COLUMN asset_property_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_property_values.organization_id IS 'connetto organization owning the asset.';
COMMENT ON COLUMN asset_property_values.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN asset_property_values.asset_id IS 'Asset the value is a property of, which owns it.';
COMMENT ON COLUMN asset_property_values.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN asset_property_values.declaration_id IS 'Property the value is a value of, declared by the model of the asset or a model above it.';
COMMENT ON COLUMN asset_property_values.declaration_model_namespace_id IS 'Namespace of `declaration_model_id`.';
COMMENT ON COLUMN asset_property_values.declaration_model_id IS 'Model declaring the property.';
COMMENT ON COLUMN asset_property_values.holds_from IS 'Instant from which the value holds.';
COMMENT ON COLUMN asset_property_values.version IS 'Version of the value holding from `holds_from`, one more for each correction.';
COMMENT ON COLUMN asset_property_values.writing_procedure_namespace_id IS 'Namespace of `writing_procedure_id`.';
COMMENT ON COLUMN asset_property_values.writing_procedure_id IS 'Run whose variable wrote the value, absent for a value typed on the asset.';
COMMENT ON COLUMN asset_property_values.writing_procedure_template_namespace_id IS 'Namespace of `writing_procedure_template_id`.';
COMMENT ON COLUMN asset_property_values.writing_procedure_template_id IS 'Template of the writing run.';
COMMENT ON COLUMN asset_property_values.writing_variable_namespace_id IS 'Namespace of `writing_variable_id`.';
COMMENT ON COLUMN asset_property_values.writing_variable_id IS 'Variable of the writing run that wrote the value.';
-- Supports lookups by `declaration_id` and its foreign key checks.
CREATE INDEX ON asset_property_values (declaration_namespace_id, declaration_id, declaration_model_namespace_id, declaration_model_id);
-- Supports lookups by `writing_procedure_id` and its foreign key check.
CREATE INDEX ON asset_property_values (writing_procedure_namespace_id, writing_procedure_id, writing_procedure_template_namespace_id, writing_procedure_template_id,
    organization_namespace_id, organization_id);
-- Supports lookups by `writing_variable_id` and its foreign key check.
CREATE INDEX ON asset_property_values (writing_variable_namespace_id, writing_variable_id, writing_procedure_template_namespace_id, writing_procedure_template_id);

CREATE TABLE procedure_template_argument_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (parent_template_namespace_id, parent_template_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('procedure_template_argument_values'::public.table_kind) STORED,
    CONSTRAINT procedure_template_argument_values_value_fkey FOREIGN KEY (parent_template_namespace_id, parent_template_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT procedure_template_argument_values_archived_fkey FOREIGN KEY (parent_template_namespace_id, parent_template_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (parent_template_namespace_id, parent_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    child_template_namespace_id UUID NOT NULL,
    child_template_id UUID NOT NULL,
    CONSTRAINT procedure_template_argument_values_alternative_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
        child_template_namespace_id, child_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
            child_template_namespace_id, child_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    child_variable_namespace_id UUID NOT NULL,
    child_variable_id UUID NOT NULL,
    CONSTRAINT procedure_template_argument_values_child_variable_fkey FOREIGN KEY (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_argument_values_value_owner_fkey FOREIGN KEY (parent_template_namespace_id, parent_template_id, namespace_id, id, organization_namespace_id, organization_id, child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_argument_values_step_child_variable_key UNIQUE (step_namespace_id, step_id, child_template_namespace_id, child_template_id,
        child_variable_namespace_id, child_variable_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_argument_values IS 'A fixed value a step passes to an input of one of its alternatives.';
COMMENT ON COLUMN procedure_template_argument_values.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_argument_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_argument_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN procedure_template_argument_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN procedure_template_argument_values.table_name_id IS 'Constant `procedure_template_argument_values`, the table of this row.';
COMMENT ON COLUMN procedure_template_argument_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_argument_values.organization_id IS 'connetto organization owning the template of the step.';
COMMENT ON COLUMN procedure_template_argument_values.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_template_argument_values.parent_template_id IS 'Template of the step, which owns the value.';
COMMENT ON COLUMN procedure_template_argument_values.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_template_argument_values.step_id IS 'Step passing the value.';
COMMENT ON COLUMN procedure_template_argument_values.child_template_namespace_id IS 'Namespace of `child_template_id`.';
COMMENT ON COLUMN procedure_template_argument_values.child_template_id IS 'Alternative of the step receiving the value.';
COMMENT ON COLUMN procedure_template_argument_values.child_variable_namespace_id IS 'Namespace of `child_variable_id`.';
COMMENT ON COLUMN procedure_template_argument_values.child_variable_id IS 'Input of the alternative receiving the value.';
-- Supports lookups by `parent_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_argument_values (parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `child_variable_id` and its foreign key check.
CREATE INDEX ON procedure_template_argument_values (child_variable_namespace_id, child_variable_id, child_template_namespace_id, child_template_id);
-- Supports the foreign key check from `procedure_template_step_alternatives`.
CREATE INDEX ON procedure_template_argument_values (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id,
    child_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_template_origin_condition_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('procedure_template_origin_condition_values'::public.table_kind) STORED,
    CONSTRAINT procedure_template_origin_condition_values_value_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT procedure_template_origin_condition_values_archived_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    condition_namespace_id UUID NOT NULL,
    condition_id UUID NOT NULL,
    catalog_function_id TEXT NOT NULL,
    FOREIGN KEY (condition_namespace_id, condition_id, procedure_template_namespace_id, procedure_template_id, catalog_function_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_origin_conditions (namespace_id, id, procedure_template_namespace_id, procedure_template_id, catalog_function_id,
            organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    position INTEGER NOT NULL,
    fixed BOOLEAN NOT NULL GENERATED ALWAYS AS (true) STORED,
    CONSTRAINT procedure_template_origin_condition_values_argument_fkey FOREIGN KEY (condition_namespace_id, condition_id, position, fixed, procedure_template_namespace_id,
        procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_origin_condition_arguments (condition_namespace_id, condition_id, position, fixed, procedure_template_namespace_id, procedure_template_id,
            organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    declaration_owner_namespace_id UUID NOT NULL,
    declaration_owner_id UUID NOT NULL,
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, catalog_function_id, position)
        REFERENCES catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_origin_condition_values_value_owner_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_origin_condition_values_position_key UNIQUE (condition_namespace_id, condition_id, procedure_template_namespace_id,
        procedure_template_id, position, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_origin_condition_values IS 'A fixed value an origin condition takes at a position, a value of the parameter of its function there.';
COMMENT ON COLUMN procedure_template_origin_condition_values.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_origin_condition_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_origin_condition_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN procedure_template_origin_condition_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN procedure_template_origin_condition_values.table_name_id IS 'Constant `procedure_template_origin_condition_values`, the table of this row.';
COMMENT ON COLUMN procedure_template_origin_condition_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.organization_id IS 'connetto organization owning the requiring template.';
COMMENT ON COLUMN procedure_template_origin_condition_values.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.procedure_template_id IS 'Requiring template of the condition, which owns the value.';
COMMENT ON COLUMN procedure_template_origin_condition_values.condition_namespace_id IS 'Namespace of `condition_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.condition_id IS 'Condition taking the value.';
COMMENT ON COLUMN procedure_template_origin_condition_values.catalog_function_id IS 'Function of the condition.';
COMMENT ON COLUMN procedure_template_origin_condition_values.position IS 'Position of the argument the value fills.';
COMMENT ON COLUMN procedure_template_origin_condition_values.fixed IS 'Always true, keeping the value to an argument that is a fixed value.';
COMMENT ON COLUMN procedure_template_origin_condition_values.declaration_owner_namespace_id IS 'Namespace of `declaration_owner_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.declaration_owner_id IS 'Catalog function owning the parameter `declaration_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN procedure_template_origin_condition_values.declaration_id IS 'Parameter of the function at `position`.';
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_origin_condition_values (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `declaration_id` and the foreign key check from `catalog_function_parameters`.
CREATE INDEX ON procedure_template_origin_condition_values (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, catalog_function_id, position);

CREATE TABLE procedure_template_constraint_argument_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('procedure_template_constraint_argument_values'::public.table_kind) STORED,
    CONSTRAINT procedure_template_constraint_argument_values_value_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, table_name_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT procedure_template_constraint_argument_values_archived_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, archived)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    root_kind authz.resource_kind NOT NULL DEFAULT 'ownable',
    FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, root_kind, organization_namespace_id, organization_id)
        REFERENCES procedure_templates (namespace_id, id, kind, organization_namespace_id, organization_id) ON DELETE CASCADE,
    constraint_namespace_id UUID NOT NULL,
    constraint_id UUID NOT NULL,
    catalog_function_id TEXT NOT NULL,
    FOREIGN KEY (constraint_namespace_id, constraint_id, procedure_template_namespace_id, procedure_template_id, catalog_function_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_constraints (namespace_id, id, procedure_template_namespace_id, procedure_template_id, catalog_function_id,
            organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    position INTEGER NOT NULL,
    fixed BOOLEAN NOT NULL GENERATED ALWAYS AS (true) STORED,
    CONSTRAINT procedure_template_constraint_argument_values_argument_fkey FOREIGN KEY (constraint_namespace_id, constraint_id, position, fixed, procedure_template_namespace_id,
        procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_constraint_arguments (constraint_namespace_id, constraint_id, position, fixed, procedure_template_namespace_id, procedure_template_id,
            organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    declaration_owner_namespace_id UUID NOT NULL,
    declaration_owner_id UUID NOT NULL,
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    FOREIGN KEY (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, catalog_function_id, position)
        REFERENCES catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_constraint_argument_values_value_owner_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id, declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_template_constraint_argument_values_position_key UNIQUE (constraint_namespace_id, constraint_id, procedure_template_namespace_id,
        procedure_template_id, position, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_template_constraint_argument_values IS 'A fixed value a template constraint takes at a position, a value of the parameter of its function there.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.root_kind IS 'Resource kind of the template copy holding this row, `ownable` for a live template.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.id IS 'Identifier of the value this row specialises.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.archived IS 'Archive state copied from the value this row specialises.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.table_name_id IS 'Constant `procedure_template_constraint_argument_values`, the table of this row.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.organization_id IS 'connetto organization owning the template.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.procedure_template_id IS 'Template of the constraint, which owns the value.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.constraint_namespace_id IS 'Namespace of `constraint_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.constraint_id IS 'Constraint taking the value.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.catalog_function_id IS 'Function of the constraint.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.position IS 'Position of the argument the value fills.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.fixed IS 'Always true, keeping the value to an argument that is a fixed value.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.declaration_owner_namespace_id IS 'Namespace of `declaration_owner_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.declaration_owner_id IS 'Catalog function owning the parameter `declaration_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN procedure_template_constraint_argument_values.declaration_id IS 'Parameter of the function at `position`.';
-- Supports lookups by `procedure_template_id` and the cascade from `procedure_templates`.
CREATE INDEX ON procedure_template_constraint_argument_values (procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id);
-- Supports lookups by `declaration_id` and the foreign key check from `catalog_function_parameters`.
CREATE INDEX ON procedure_template_constraint_argument_values (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id, catalog_function_id, position);

CREATE TABLE asset_value_inheritances (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    storage_id public.value_storage NOT NULL GENERATED ALWAYS AS ('asset'::public.value_storage) STORED,
    value_namespace_id UUID NOT NULL,
    value_id UUID NOT NULL,
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, resource_namespace_id, resource_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    CONSTRAINT asset_value_inheritances_value_fkey FOREIGN KEY (resource_namespace_id, resource_id, value_namespace_id, value_id, storage_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, storage_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    parent_value_namespace_id UUID NOT NULL,
    parent_value_id UUID NOT NULL,
    parent_resource_namespace_id UUID NOT NULL,
    parent_resource_id UUID NOT NULL,
    parent_storage_id public.value_storage NOT NULL GENERATED ALWAYS AS ('asset'::public.value_storage) STORED,
    CONSTRAINT asset_value_inheritances_parent_value_fkey FOREIGN KEY (parent_resource_namespace_id, parent_resource_id, parent_value_namespace_id, parent_value_id, parent_storage_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, storage_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT asset_value_inheritances_value_key UNIQUE (resource_namespace_id, resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE asset_value_inheritances IS 'An asset value taking its asset from an asset value of another frame.';
COMMENT ON COLUMN asset_value_inheritances.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN asset_value_inheritances.id IS 'Identifier of the inheritance.';
COMMENT ON COLUMN asset_value_inheritances.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_value_inheritances.organization_id IS 'connetto organization owning the resource that owns the inheriting value.';
COMMENT ON COLUMN asset_value_inheritances.storage_id IS 'Constant `asset`, the storage of `value_id`.';
COMMENT ON COLUMN asset_value_inheritances.value_namespace_id IS 'Namespace of `value_id`.';
COMMENT ON COLUMN asset_value_inheritances.value_id IS 'Asset value inheriting the asset.';
COMMENT ON COLUMN asset_value_inheritances.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN asset_value_inheritances.resource_id IS 'Resource owning the inheriting value.';
COMMENT ON COLUMN asset_value_inheritances.parent_value_namespace_id IS 'Namespace of `parent_value_id`.';
COMMENT ON COLUMN asset_value_inheritances.parent_value_id IS 'Asset value the asset is inherited from.';
COMMENT ON COLUMN asset_value_inheritances.parent_resource_namespace_id IS 'Namespace of `parent_resource_id`.';
COMMENT ON COLUMN asset_value_inheritances.parent_resource_id IS 'Resource owning the inherited value.';
COMMENT ON COLUMN asset_value_inheritances.parent_storage_id IS 'Constant `asset`, the storage of `parent_value_id`.';
-- Supports lookups by `resource_id` and the cascade from `resources`.
CREATE INDEX ON asset_value_inheritances (organization_namespace_id, organization_id, resource_namespace_id, resource_id);
-- Supports lookups by `parent_value_id` and its foreign key check.
CREATE INDEX ON asset_value_inheritances (parent_resource_namespace_id, parent_resource_id, parent_value_namespace_id, parent_value_id);

CREATE TABLE procedure_value_corrections (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    variable_namespace_id UUID NOT NULL,
    variable_id UUID NOT NULL,
    iteration BIGINT NOT NULL DEFAULT 1,
    version INTEGER NOT NULL CONSTRAINT procedure_value_corrections_version_above_one CHECK (version > 1),
    CONSTRAINT procedure_value_corrections_value_fkey FOREIGN KEY (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, iteration, version,
        organization_namespace_id, organization_id)
        REFERENCES procedure_values (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, iteration, version, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    reason TEXT NOT NULL CHECK (reason <> '' AND length(reason) <= 8192),
    flips_decisions BOOLEAN NOT NULL,
    CONSTRAINT procedure_value_corrections_version_key UNIQUE (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, iteration, version, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_value_corrections IS 'A correction of a value a run recorded, naming the version it writes.';
COMMENT ON COLUMN procedure_value_corrections.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_value_corrections.id IS 'Identifier of the correction.';
COMMENT ON COLUMN procedure_value_corrections.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_value_corrections.organization_id IS 'connetto organization owning the run.';
COMMENT ON COLUMN procedure_value_corrections.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_value_corrections.procedure_id IS 'Run whose value is corrected.';
COMMENT ON COLUMN procedure_value_corrections.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_value_corrections.variable_id IS 'Variable whose value is corrected.';
COMMENT ON COLUMN procedure_value_corrections.iteration IS 'Pass of the corrected value.';
COMMENT ON COLUMN procedure_value_corrections.version IS 'Version the correction writes.';
COMMENT ON COLUMN procedure_value_corrections.reason IS 'Why the value is corrected.';
COMMENT ON COLUMN procedure_value_corrections.flips_decisions IS 'Whether evaluating a decision again on the corrected value changes its outcome.';

CREATE TABLE value_deviations (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    value_namespace_id UUID NOT NULL,
    value_id UUID NOT NULL,
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, resource_namespace_id, resource_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    CONSTRAINT value_deviations_value_fkey FOREIGN KEY (resource_namespace_id, resource_id, value_namespace_id, value_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    reason TEXT NOT NULL CHECK (reason <> '' AND length(reason) <= 8192),
    CONSTRAINT value_deviations_value_key UNIQUE (resource_namespace_id, resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE value_deviations IS 'Why a value outside a strict range of its declaration is kept.';
COMMENT ON COLUMN value_deviations.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN value_deviations.id IS 'Identifier of the deviation.';
COMMENT ON COLUMN value_deviations.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN value_deviations.organization_id IS 'connetto organization owning the resource that owns the value.';
COMMENT ON COLUMN value_deviations.value_namespace_id IS 'Namespace of `value_id`.';
COMMENT ON COLUMN value_deviations.value_id IS 'Value the deviation keeps.';
COMMENT ON COLUMN value_deviations.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN value_deviations.resource_id IS 'Resource owning the value.';
COMMENT ON COLUMN value_deviations.reason IS 'Why the value is kept.';
-- Supports lookups by `resource_id` and the cascade from `resources`.
CREATE INDEX ON value_deviations (organization_namespace_id, organization_id, resource_namespace_id, resource_id);

CREATE TABLE procedure_load_samples (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    load_namespace_id UUID NOT NULL,
    load_id UUID NOT NULL,
    load_resource_namespace_id UUID NOT NULL,
    load_resource_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, load_resource_namespace_id, load_resource_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    CONSTRAINT procedure_load_samples_load_fkey FOREIGN KEY (load_namespace_id, load_id, load_resource_namespace_id, load_resource_id, asset_namespace_id, asset_id,
        organization_namespace_id, organization_id)
        REFERENCES asset_collection_elements (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id, asset_namespace_id,
            asset_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    batch_namespace_id UUID NOT NULL,
    batch_id UUID NOT NULL,
    batch_resource_namespace_id UUID NOT NULL,
    batch_resource_id UUID NOT NULL,
    CONSTRAINT procedure_load_samples_batch_fkey FOREIGN KEY (batch_namespace_id, batch_id, batch_resource_namespace_id, batch_resource_id, asset_namespace_id, asset_id,
        organization_namespace_id, organization_id)
        REFERENCES asset_collection_elements (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id, asset_namespace_id,
            asset_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    iteration BIGINT NOT NULL DEFAULT 1,
    CONSTRAINT procedure_load_samples_load_asset_key UNIQUE (load_namespace_id, load_id, load_resource_namespace_id, load_resource_id, asset_namespace_id, asset_id,
        organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_load_samples IS 'A sample of a load a child run takes from the batch of its parent, at the pass of the step for that sample.';
COMMENT ON COLUMN procedure_load_samples.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_load_samples.id IS 'Identifier of the sample of the load.';
COMMENT ON COLUMN procedure_load_samples.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_load_samples.organization_id IS 'connetto organization owning the runs.';
COMMENT ON COLUMN procedure_load_samples.load_namespace_id IS 'Namespace of `load_id`.';
COMMENT ON COLUMN procedure_load_samples.load_id IS 'Collection value of the child run holding the load.';
COMMENT ON COLUMN procedure_load_samples.load_resource_namespace_id IS 'Namespace of `load_resource_id`.';
COMMENT ON COLUMN procedure_load_samples.load_resource_id IS 'Child run owning the load.';
COMMENT ON COLUMN procedure_load_samples.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN procedure_load_samples.asset_id IS 'Sample in the load.';
COMMENT ON COLUMN procedure_load_samples.batch_namespace_id IS 'Namespace of `batch_id`.';
COMMENT ON COLUMN procedure_load_samples.batch_id IS 'Collection value of the parent run the sample is taken from.';
COMMENT ON COLUMN procedure_load_samples.batch_resource_namespace_id IS 'Namespace of `batch_resource_id`.';
COMMENT ON COLUMN procedure_load_samples.batch_resource_id IS 'Parent run owning the batch.';
COMMENT ON COLUMN procedure_load_samples.iteration IS 'Pass of the step for the sample.';
-- Supports lookups by `load_resource_id` and the cascade from `resources`.
CREATE INDEX ON procedure_load_samples (organization_namespace_id, organization_id, load_resource_namespace_id, load_resource_id);
-- Supports reading the loads of a sample.
CREATE INDEX ON procedure_load_samples (asset_namespace_id, asset_id);
-- Supports lookups by `batch_id` and its foreign key check.
CREATE INDEX ON procedure_load_samples (batch_namespace_id, batch_id, batch_resource_namespace_id, batch_resource_id, asset_namespace_id, asset_id, organization_namespace_id,
    organization_id);

CREATE TABLE procedure_decisions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    CONSTRAINT procedure_decisions_step_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id) DEFERRABLE INITIALLY DEFERRED,
    iteration BIGINT NOT NULL DEFAULT 1,
    for_each_value_namespace_id UUID,
    for_each_value_id UUID,
    CHECK ((for_each_value_namespace_id IS NULL) = (for_each_value_id IS NULL)),
    for_each_asset_namespace_id UUID,
    for_each_asset_id UUID,
    CHECK ((for_each_asset_namespace_id IS NULL) = (for_each_asset_id IS NULL)),
    for_each_value_asset_namespace_id UUID GENERATED ALWAYS AS (CASE WHEN for_each_value_id IS NOT NULL THEN for_each_asset_namespace_id END) STORED,
    for_each_value_asset_id UUID GENERATED ALWAYS AS (CASE WHEN for_each_value_id IS NOT NULL THEN for_each_asset_id END) STORED,
    CHECK ((for_each_value_id IS NULL) = (for_each_value_asset_namespace_id IS NULL) AND (for_each_value_id IS NULL) = (for_each_value_asset_id IS NULL)),
    CONSTRAINT procedure_decisions_for_each_asset_fkey FOREIGN KEY (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id,
        for_each_value_asset_namespace_id, for_each_value_asset_id, organization_namespace_id, organization_id)
        REFERENCES asset_collection_elements (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id, asset_namespace_id,
            asset_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_decisions_asset_fkey FOREIGN KEY (for_each_asset_namespace_id, for_each_asset_id) REFERENCES assets (namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    decision_kind_id TEXT NOT NULL REFERENCES decision_kinds (id),
    attempt INTEGER NOT NULL,
    CONSTRAINT procedure_decisions_attempt_failure_only CHECK (attempt = 1 OR (decision_kind_id = 'failure' AND attempt > 1)),
    override_reason TEXT CHECK (override_reason <> '' AND length(override_reason) <= 8192),
    decided_by_id UUID REFERENCES users (id),
    decided_by_installation_namespace_id UUID,
    decided_by_installation_id UUID,
    CHECK ((decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    decided_at TIMESTAMPTZ NOT NULL CHECK (decided_at <= now() + interval '5 minutes'),
    CONSTRAINT procedure_decisions_sample_pass_kind_attempt_key UNIQUE NULLS NOT DISTINCT (parent_procedure_namespace_id, parent_procedure_id, step_namespace_id, step_id, iteration,
        for_each_asset_namespace_id, for_each_asset_id, decision_kind_id, attempt, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, decision_kind_id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_decisions IS 'A decision of a parent run at a step, for a sample or for the step as a whole, at a pass and an attempt. Its table by kind holds the outcome.';
COMMENT ON COLUMN procedure_decisions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_decisions.id IS 'Identifier of the decision.';
COMMENT ON COLUMN procedure_decisions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_decisions.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_decisions.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_decisions.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_decisions.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_decisions.parent_template_id IS 'Template of the parent run.';
COMMENT ON COLUMN procedure_decisions.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_decisions.step_id IS 'Step of the template of the parent run the decision is taken at.';
COMMENT ON COLUMN procedure_decisions.iteration IS 'Pass of the step the decision is taken at.';
COMMENT ON COLUMN procedure_decisions.for_each_value_namespace_id IS 'Namespace of `for_each_value_id`.';
COMMENT ON COLUMN procedure_decisions.for_each_value_id IS 'Collection value of the parent run holding the sample, absent for a step without a collection.';
COMMENT ON COLUMN procedure_decisions.for_each_asset_namespace_id IS 'Namespace of `for_each_asset_id`.';
COMMENT ON COLUMN procedure_decisions.for_each_asset_id IS 'Sample the decision is taken for, absent for a decision of the step as a whole.';
COMMENT ON COLUMN procedure_decisions.for_each_value_asset_namespace_id IS '`for_each_asset_namespace_id` where `for_each_value_id` is present.';
COMMENT ON COLUMN procedure_decisions.for_each_value_asset_id IS '`for_each_asset_id` where `for_each_value_id` is present, the sample as an element of the collection.';
COMMENT ON COLUMN procedure_decisions.decision_kind_id IS 'Kind of the decision, the table holding its outcome.';
COMMENT ON COLUMN procedure_decisions.attempt IS 'Attempt of the decision, 1 except for a failure decided again.';
COMMENT ON COLUMN procedure_decisions.override_reason IS 'Why the performer decided otherwise than the proposal, or decided without one.';
COMMENT ON COLUMN procedure_decisions.decided_by_id IS 'connetto user who decided.';
COMMENT ON COLUMN procedure_decisions.decided_by_installation_namespace_id IS 'Namespace of `decided_by_installation_id`.';
COMMENT ON COLUMN procedure_decisions.decided_by_installation_id IS 'connetto app installation that decided.';
COMMENT ON COLUMN procedure_decisions.decided_at IS 'When the decision was taken, by the clock of the device that recorded it.';
-- Supports lookups by `parent_template_id` and the cascade from `procedures`.
CREATE INDEX ON procedure_decisions (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id,
    organization_id);
-- Supports lookups by `step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_decisions (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id);
-- Supports lookups by `for_each_value_id` and the foreign key check from `asset_collection_elements`.
CREATE INDEX ON procedure_decisions (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id, for_each_value_asset_namespace_id,
    for_each_value_asset_id, organization_namespace_id, organization_id);
-- Supports lookups by `for_each_asset_id` and the foreign key check from `assets`.
CREATE INDEX ON procedure_decisions (for_each_asset_namespace_id, for_each_asset_id);
-- Supports the foreign key check from `decision_kinds`.
CREATE INDEX ON procedure_decisions (decision_kind_id);
-- Supports lookups by `decided_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_decisions (decided_by_id);
-- Supports lookups by `decided_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_decisions (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id);

CREATE TABLE procedure_branch_decisions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    decision_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('branch') STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id, decision_kind_id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, decision_kind_id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
            parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    chosen_template_namespace_id UUID NOT NULL,
    chosen_template_id UUID NOT NULL,
    CONSTRAINT procedure_branch_decisions_chosen_template_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
        chosen_template_namespace_id, chosen_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id,
            child_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    proposed_template_namespace_id UUID,
    proposed_template_id UUID,
    CHECK ((proposed_template_namespace_id IS NULL) = (proposed_template_id IS NULL)),
    CONSTRAINT procedure_branch_decisions_proposed_template_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
        proposed_template_namespace_id, proposed_template_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id,
            child_template_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE procedure_branch_decisions IS 'The alternative a branch decision takes.';
COMMENT ON COLUMN procedure_branch_decisions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_branch_decisions.id IS 'Identifier of the decision this row specialises.';
COMMENT ON COLUMN procedure_branch_decisions.decision_kind_id IS 'Constant `branch`, the kind of the decision.';
COMMENT ON COLUMN procedure_branch_decisions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_branch_decisions.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_branch_decisions.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_branch_decisions.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_branch_decisions.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_branch_decisions.step_id IS 'Step of the decision.';
COMMENT ON COLUMN procedure_branch_decisions.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_branch_decisions.parent_template_id IS 'Template of the step.';
COMMENT ON COLUMN procedure_branch_decisions.chosen_template_namespace_id IS 'Namespace of `chosen_template_id`.';
COMMENT ON COLUMN procedure_branch_decisions.chosen_template_id IS 'Alternative taken.';
COMMENT ON COLUMN procedure_branch_decisions.proposed_template_namespace_id IS 'Namespace of `proposed_template_id`.';
COMMENT ON COLUMN procedure_branch_decisions.proposed_template_id IS 'Alternative the rules of the step proposed, absent when they proposed none.';
-- Supports lookups by `chosen_template_id` and its foreign key check.
CREATE INDEX ON procedure_branch_decisions (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id,
    organization_namespace_id, organization_id);
-- Supports lookups by `proposed_template_id` and its foreign key check.
CREATE INDEX ON procedure_branch_decisions (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, proposed_template_namespace_id,
    proposed_template_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_loop_decisions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    decision_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('loop') STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    outcome_id TEXT NOT NULL REFERENCES asset_outcome_kinds (id),
    proposed_outcome_id TEXT REFERENCES asset_outcome_kinds (id),
    note TEXT CHECK (note <> '' AND length(note) <= 65536),
    CONSTRAINT procedure_loop_decisions_failed_note CHECK (outcome_id <> 'failed' OR note IS NOT NULL)
);
COMMENT ON TABLE procedure_loop_decisions IS 'Whether a loop decision runs the step again for a sample, closes it or fails the sample.';
COMMENT ON COLUMN procedure_loop_decisions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_loop_decisions.id IS 'Identifier of the decision this row specialises.';
COMMENT ON COLUMN procedure_loop_decisions.decision_kind_id IS 'Constant `loop`, the kind of the decision.';
COMMENT ON COLUMN procedure_loop_decisions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_loop_decisions.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_loop_decisions.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_loop_decisions.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_loop_decisions.outcome_id IS '`again`, `done` or `failed`.';
COMMENT ON COLUMN procedure_loop_decisions.proposed_outcome_id IS 'Outcome the decision rule proposed, absent when it proposed none.';
COMMENT ON COLUMN procedure_loop_decisions.note IS 'Free-text note, the reason of a failure.';
-- Supports the foreign key check from `asset_outcome_kinds`.
CREATE INDEX ON procedure_loop_decisions (outcome_id);
-- Supports the foreign key check from `asset_outcome_kinds`.
CREATE INDEX ON procedure_loop_decisions (proposed_outcome_id);

CREATE TABLE procedure_failure_decisions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    decision_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('failure') STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    failed BOOLEAN NOT NULL,
    proposed_failed BOOLEAN,
    note TEXT CHECK (note <> '' AND length(note) <= 65536),
    CONSTRAINT procedure_failure_decisions_manual_note CHECK (NOT failed OR proposed_failed IS NOT NULL OR note IS NOT NULL)
);
COMMENT ON TABLE procedure_failure_decisions IS 'Whether a failure decision fails a sample at a step.';
COMMENT ON COLUMN procedure_failure_decisions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_failure_decisions.id IS 'Identifier of the decision this row specialises.';
COMMENT ON COLUMN procedure_failure_decisions.decision_kind_id IS 'Constant `failure`, the kind of the decision.';
COMMENT ON COLUMN procedure_failure_decisions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_failure_decisions.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_failure_decisions.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_failure_decisions.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_failure_decisions.failed IS 'Whether the sample fails.';
COMMENT ON COLUMN procedure_failure_decisions.proposed_failed IS 'What the failure rule or a passed time limit proposed, absent for a failure decided by hand.';
COMMENT ON COLUMN procedure_failure_decisions.note IS 'Free-text note, the reason of a failure decided by hand.';

CREATE TABLE procedure_skip_decisions (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    decision_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('skip') STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, decision_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    note TEXT CHECK (note <> '' AND length(note) <= 65536)
);
COMMENT ON TABLE procedure_skip_decisions IS 'A sample skipping a step.';
COMMENT ON COLUMN procedure_skip_decisions.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_skip_decisions.id IS 'Identifier of the decision this row specialises.';
COMMENT ON COLUMN procedure_skip_decisions.decision_kind_id IS 'Constant `skip`, the kind of the decision.';
COMMENT ON COLUMN procedure_skip_decisions.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_skip_decisions.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_skip_decisions.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_skip_decisions.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_skip_decisions.note IS 'Free-text note, why the step is skipped.';

CREATE TABLE procedure_decision_inputs (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    decision_namespace_id UUID NOT NULL,
    decision_id UUID NOT NULL,
    FOREIGN KEY (decision_namespace_id, decision_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    read_name TEXT NOT NULL CHECK (read_name <> '' AND length(read_name) <= 255),
    value_namespace_id UUID,
    value_id UUID,
    value_resource_namespace_id UUID,
    value_resource_id UUID,
    CHECK ((value_namespace_id IS NULL) = (value_id IS NULL) AND (value_id IS NULL) = (value_resource_namespace_id IS NULL)
        AND (value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)),
    CONSTRAINT procedure_decision_inputs_value_fkey FOREIGN KEY (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    now_instant TIMESTAMPTZ,
    unwritten_variable_namespace_id UUID,
    unwritten_variable_id UUID,
    unwritten_variable_template_namespace_id UUID,
    unwritten_variable_template_id UUID,
    CHECK ((unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL) AND (unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)
        AND (unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)),
    CONSTRAINT procedure_decision_inputs_one_form CHECK ((value_id IS NOT NULL AND now_instant IS NULL AND unwritten_variable_id IS NULL)
        OR (value_id IS NULL AND now_instant IS NOT NULL AND unwritten_variable_id IS NULL)
        OR (value_id IS NULL AND now_instant IS NULL AND unwritten_variable_id IS NOT NULL)),
    CONSTRAINT procedure_decision_inputs_unwritten_variable_fkey FOREIGN KEY (unwritten_variable_template_namespace_id, unwritten_variable_template_id, unwritten_variable_namespace_id, unwritten_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_decision_inputs_decision_read_name_key UNIQUE (decision_namespace_id, decision_id, read_name, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_decision_inputs IS 'A name a decision read, with the stored value, the device instant of `now` or the variable it found unwritten.';
COMMENT ON COLUMN procedure_decision_inputs.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_decision_inputs.id IS 'Identifier of the input.';
COMMENT ON COLUMN procedure_decision_inputs.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_decision_inputs.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_decision_inputs.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_decision_inputs.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_decision_inputs.decision_namespace_id IS 'Namespace of `decision_id`.';
COMMENT ON COLUMN procedure_decision_inputs.decision_id IS 'Decision reading the name.';
COMMENT ON COLUMN procedure_decision_inputs.read_name IS 'Name the rule read.';
COMMENT ON COLUMN procedure_decision_inputs.value_namespace_id IS 'Namespace of `value_id`.';
COMMENT ON COLUMN procedure_decision_inputs.value_id IS 'Value read, at the version the decision saw.';
COMMENT ON COLUMN procedure_decision_inputs.value_resource_namespace_id IS 'Namespace of `value_resource_id`.';
COMMENT ON COLUMN procedure_decision_inputs.value_resource_id IS 'Resource owning the value read.';
COMMENT ON COLUMN procedure_decision_inputs.now_instant IS 'Instant the device read for `now`.';
COMMENT ON COLUMN procedure_decision_inputs.unwritten_variable_namespace_id IS 'Namespace of `unwritten_variable_id`.';
COMMENT ON COLUMN procedure_decision_inputs.unwritten_variable_id IS 'Variable read before any value of it was written.';
COMMENT ON COLUMN procedure_decision_inputs.unwritten_variable_template_namespace_id IS 'Namespace of `unwritten_variable_template_id`.';
COMMENT ON COLUMN procedure_decision_inputs.unwritten_variable_template_id IS 'Template of the unwritten variable.';
-- Supports lookups by `value_id` and its foreign key check.
CREATE INDEX ON procedure_decision_inputs (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id);
-- Supports lookups by `unwritten_variable_id` and its foreign key check.
CREATE INDEX ON procedure_decision_inputs (unwritten_variable_namespace_id, unwritten_variable_id, unwritten_variable_template_namespace_id, unwritten_variable_template_id);

CREATE TABLE procedure_decision_evaluations (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    decision_namespace_id UUID NOT NULL,
    decision_id UUID NOT NULL,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (decision_namespace_id, decision_id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_decisions (namespace_id, id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, parent_procedure_namespace_id, parent_procedure_id,
            organization_namespace_id, organization_id) ON DELETE CASCADE,
    value_namespace_id UUID NOT NULL,
    value_id UUID NOT NULL,
    value_resource_namespace_id UUID NOT NULL,
    value_resource_id UUID NOT NULL,
    CONSTRAINT procedure_decision_evaluations_value_fkey FOREIGN KEY (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    chosen_template_namespace_id UUID,
    chosen_template_id UUID,
    CHECK ((chosen_template_namespace_id IS NULL) = (chosen_template_id IS NULL)),
    CONSTRAINT procedure_decision_evaluations_chosen_template_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
        chosen_template_namespace_id, chosen_template_id)
        REFERENCES procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id,
            child_template_id) DEFERRABLE INITIALLY DEFERRED,
    outcome_id TEXT REFERENCES asset_outcome_kinds (id),
    failed BOOLEAN,
    reason TEXT CHECK (reason <> '' AND length(reason) <= 8192),
    confirmed_by_id UUID REFERENCES users (id),
    confirmed_by_installation_namespace_id UUID,
    confirmed_by_installation_id UUID,
    CHECK ((confirmed_by_installation_namespace_id IS NULL) = (confirmed_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, confirmed_by_installation_namespace_id, confirmed_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    CONSTRAINT procedure_decision_evaluations_one_confirmer CHECK ((confirmed_by_id IS NOT NULL) <> (confirmed_by_installation_id IS NOT NULL)),
    confirmed_at TIMESTAMPTZ NOT NULL CHECK (confirmed_at <= now() + interval '5 minutes'),
    CONSTRAINT procedure_decision_evaluations_decision_correction_key UNIQUE (decision_namespace_id, decision_id, value_resource_namespace_id, value_resource_id, value_namespace_id, value_id,
        parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_decision_evaluations IS 'A decision evaluated again on a corrected value, with the outcome confirmed.';
COMMENT ON COLUMN procedure_decision_evaluations.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_decision_evaluations.id IS 'Identifier of the evaluation.';
COMMENT ON COLUMN procedure_decision_evaluations.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_decision_evaluations.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_decision_evaluations.decision_namespace_id IS 'Namespace of `decision_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.decision_id IS 'Decision evaluated again.';
COMMENT ON COLUMN procedure_decision_evaluations.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.step_id IS 'Step of the decision.';
COMMENT ON COLUMN procedure_decision_evaluations.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.parent_template_id IS 'Template of the step.';
COMMENT ON COLUMN procedure_decision_evaluations.value_namespace_id IS 'Namespace of `value_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.value_id IS 'Corrected value the evaluation answers, at its version.';
COMMENT ON COLUMN procedure_decision_evaluations.value_resource_namespace_id IS 'Namespace of `value_resource_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.value_resource_id IS 'Resource owning the corrected value.';
COMMENT ON COLUMN procedure_decision_evaluations.chosen_template_namespace_id IS 'Namespace of `chosen_template_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.chosen_template_id IS 'Alternative a branch decision takes on evaluation.';
COMMENT ON COLUMN procedure_decision_evaluations.outcome_id IS 'Outcome a loop decision takes on evaluation.';
COMMENT ON COLUMN procedure_decision_evaluations.failed IS 'Whether a failure decision fails the sample on evaluation.';
COMMENT ON COLUMN procedure_decision_evaluations.reason IS 'Why the outcome differs from the decision.';
COMMENT ON COLUMN procedure_decision_evaluations.confirmed_by_id IS 'connetto user who confirmed the outcome.';
COMMENT ON COLUMN procedure_decision_evaluations.confirmed_by_installation_namespace_id IS 'Namespace of `confirmed_by_installation_id`.';
COMMENT ON COLUMN procedure_decision_evaluations.confirmed_by_installation_id IS 'connetto app installation that confirmed the outcome.';
COMMENT ON COLUMN procedure_decision_evaluations.confirmed_at IS 'When the outcome was confirmed, by the clock of the device that recorded it.';
-- Supports lookups by `decision_id` and the cascade from `procedure_decisions`.
CREATE INDEX ON procedure_decision_evaluations (decision_namespace_id, decision_id, step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
    parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id);
-- Supports lookups by `value_id` and its foreign key check.
CREATE INDEX ON procedure_decision_evaluations (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id);
-- Supports lookups by `chosen_template_id` and its foreign key check.
CREATE INDEX ON procedure_decision_evaluations (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id,
    chosen_template_id);
-- Supports the foreign key check from `asset_outcome_kinds`.
CREATE INDEX ON procedure_decision_evaluations (outcome_id);
-- Supports lookups by `confirmed_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_decision_evaluations (confirmed_by_id);
-- Supports lookups by `confirmed_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_decision_evaluations (organization_namespace_id, organization_id, confirmed_by_installation_namespace_id, confirmed_by_installation_id);

CREATE TABLE procedure_decision_evaluation_inputs (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    evaluation_namespace_id UUID NOT NULL,
    evaluation_id UUID NOT NULL,
    FOREIGN KEY (evaluation_namespace_id, evaluation_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_decision_evaluations (namespace_id, id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    read_name TEXT NOT NULL CHECK (read_name <> '' AND length(read_name) <= 255),
    value_namespace_id UUID,
    value_id UUID,
    value_resource_namespace_id UUID,
    value_resource_id UUID,
    CHECK ((value_namespace_id IS NULL) = (value_id IS NULL) AND (value_id IS NULL) = (value_resource_namespace_id IS NULL)
        AND (value_resource_namespace_id IS NULL) = (value_resource_id IS NULL)),
    CONSTRAINT procedure_decision_evaluation_inputs_value_fkey FOREIGN KEY (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id)
        REFERENCES public.values (resource_namespace_id, resource_id, namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    now_instant TIMESTAMPTZ,
    unwritten_variable_namespace_id UUID,
    unwritten_variable_id UUID,
    unwritten_variable_template_namespace_id UUID,
    unwritten_variable_template_id UUID,
    CHECK ((unwritten_variable_namespace_id IS NULL) = (unwritten_variable_id IS NULL) AND (unwritten_variable_id IS NULL) = (unwritten_variable_template_namespace_id IS NULL)
        AND (unwritten_variable_template_namespace_id IS NULL) = (unwritten_variable_template_id IS NULL)),
    CONSTRAINT procedure_decision_evaluation_inputs_one_form CHECK ((value_id IS NOT NULL AND now_instant IS NULL AND unwritten_variable_id IS NULL)
        OR (value_id IS NULL AND now_instant IS NOT NULL AND unwritten_variable_id IS NULL)
        OR (value_id IS NULL AND now_instant IS NULL AND unwritten_variable_id IS NOT NULL)),
    CONSTRAINT procedure_decision_evaluation_inputs_unwritten_variable_fkey FOREIGN KEY (unwritten_variable_template_namespace_id, unwritten_variable_template_id, unwritten_variable_namespace_id, unwritten_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT procedure_decision_evaluation_inputs_evaluation_read_name_key UNIQUE (evaluation_namespace_id, evaluation_id, read_name,
        parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_decision_evaluation_inputs IS 'A name an evaluation read, in the three forms of a decision input.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.id IS 'Identifier of the input.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.parent_procedure_id IS 'Parent run deciding.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.evaluation_namespace_id IS 'Namespace of `evaluation_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.evaluation_id IS 'Evaluation reading the name.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.read_name IS 'Name the rule read.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.value_namespace_id IS 'Namespace of `value_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.value_id IS 'Value read, at the version the evaluation saw.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.value_resource_namespace_id IS 'Namespace of `value_resource_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.value_resource_id IS 'Resource owning the value read.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.now_instant IS 'Instant the device read for `now`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.unwritten_variable_namespace_id IS 'Namespace of `unwritten_variable_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.unwritten_variable_id IS 'Variable read before any value of it was written.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.unwritten_variable_template_namespace_id IS 'Namespace of `unwritten_variable_template_id`.';
COMMENT ON COLUMN procedure_decision_evaluation_inputs.unwritten_variable_template_id IS 'Template of the unwritten variable.';
-- Supports lookups by `value_id` and its foreign key check.
CREATE INDEX ON procedure_decision_evaluation_inputs (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id, organization_namespace_id, organization_id);
-- Supports lookups by `unwritten_variable_id` and its foreign key check.
CREATE INDEX ON procedure_decision_evaluation_inputs (unwritten_variable_namespace_id, unwritten_variable_id, unwritten_variable_template_namespace_id,
    unwritten_variable_template_id);

CREATE TABLE procedure_step_stops (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    parent_template_namespace_id UUID NOT NULL,
    parent_template_id UUID NOT NULL,
    FOREIGN KEY (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    step_namespace_id UUID NOT NULL,
    step_id UUID NOT NULL,
    CONSTRAINT procedure_step_stops_step_fkey FOREIGN KEY (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id)
        REFERENCES procedure_template_steps (namespace_id, id, parent_template_namespace_id, parent_template_id) DEFERRABLE INITIALLY DEFERRED,
    stop_kind_id TEXT NOT NULL REFERENCES stop_kinds (id),
    reason TEXT NOT NULL CONSTRAINT procedure_step_stops_reason CHECK (reason <> '' AND length(reason) <= 8192),
    stopped_by_id UUID REFERENCES users (id),
    stopped_by_installation_namespace_id UUID,
    stopped_by_installation_id UUID,
    CHECK ((stopped_by_installation_namespace_id IS NULL) = (stopped_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, stopped_by_installation_namespace_id, stopped_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    stopped_at TIMESTAMPTZ NOT NULL CHECK (stopped_at <= now() + interval '5 minutes'),
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (namespace_id, id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_step_stops IS 'An end of a step of a parent run for some of its samples.';
COMMENT ON COLUMN procedure_step_stops.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_step_stops.id IS 'Identifier of the stop.';
COMMENT ON COLUMN procedure_step_stops.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_step_stops.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_step_stops.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_step_stops.parent_procedure_id IS 'Parent run whose step stops.';
COMMENT ON COLUMN procedure_step_stops.parent_template_namespace_id IS 'Namespace of `parent_template_id`.';
COMMENT ON COLUMN procedure_step_stops.parent_template_id IS 'Template of the parent run.';
COMMENT ON COLUMN procedure_step_stops.step_namespace_id IS 'Namespace of `step_id`.';
COMMENT ON COLUMN procedure_step_stops.step_id IS 'Step that stops.';
COMMENT ON COLUMN procedure_step_stops.stop_kind_id IS 'Kind of the stop, `ended`.';
COMMENT ON COLUMN procedure_step_stops.reason IS 'Why the step stops.';
COMMENT ON COLUMN procedure_step_stops.stopped_by_id IS 'connetto user who stopped the step.';
COMMENT ON COLUMN procedure_step_stops.stopped_by_installation_namespace_id IS 'Namespace of `stopped_by_installation_id`.';
COMMENT ON COLUMN procedure_step_stops.stopped_by_installation_id IS 'connetto app installation that stopped the step.';
COMMENT ON COLUMN procedure_step_stops.stopped_at IS 'When the step stopped, by the clock of the device that recorded it.';
COMMENT ON COLUMN procedure_step_stops.recorded_at IS 'When the server received the stop.';
-- Supports lookups by `parent_procedure_id` and the cascade from `procedures`.
CREATE INDEX ON procedure_step_stops (parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, organization_namespace_id,
    organization_id);
-- Supports lookups by `step_id` and the foreign key check from `procedure_template_steps`.
CREATE INDEX ON procedure_step_stops (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id);
-- Supports the foreign key check from `stop_kinds`.
CREATE INDEX ON procedure_step_stops (stop_kind_id);
-- Supports lookups by `stopped_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_step_stops (stopped_by_id);
-- Supports lookups by `stopped_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_step_stops (organization_namespace_id, organization_id, stopped_by_installation_namespace_id, stopped_by_installation_id);
-- Stamps `recorded_at` with the clock of the server on every write.
CREATE TRIGGER procedure_step_stops_stamp BEFORE INSERT OR UPDATE ON procedure_step_stops FOR EACH ROW EXECUTE FUNCTION stamp_recorded_at();

CREATE TABLE procedure_step_stop_samples (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    stop_namespace_id UUID NOT NULL,
    stop_id UUID NOT NULL,
    stop_kind_id TEXT NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    FOREIGN KEY (stop_namespace_id, stop_id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        REFERENCES procedure_step_stops (namespace_id, id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
        ON DELETE CASCADE,
    for_each_value_namespace_id UUID NOT NULL,
    for_each_value_id UUID NOT NULL,
    asset_namespace_id UUID NOT NULL,
    asset_id UUID NOT NULL,
    CONSTRAINT procedure_step_stop_samples_asset_fkey FOREIGN KEY (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id,
        asset_namespace_id, asset_id, organization_namespace_id, organization_id)
        REFERENCES asset_collection_elements (collection_namespace_id, collection_id, collection_resource_namespace_id, collection_resource_id, asset_namespace_id,
            asset_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    iteration BIGINT NOT NULL DEFAULT 1,
    CONSTRAINT procedure_step_stop_samples_stop_asset_key UNIQUE (stop_namespace_id, stop_id, asset_namespace_id, asset_id, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_step_stop_samples IS 'A sample a stop holds, at the pass of the step for it.';
COMMENT ON COLUMN procedure_step_stop_samples.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_step_stop_samples.id IS 'Identifier of the stopped sample.';
COMMENT ON COLUMN procedure_step_stop_samples.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_step_stop_samples.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_step_stop_samples.stop_namespace_id IS 'Namespace of `stop_id`.';
COMMENT ON COLUMN procedure_step_stop_samples.stop_id IS 'Stop holding the sample.';
COMMENT ON COLUMN procedure_step_stop_samples.stop_kind_id IS 'Kind of the stop.';
COMMENT ON COLUMN procedure_step_stop_samples.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_step_stop_samples.parent_procedure_id IS 'Parent run of the stop, which owns the collection of the sample.';
COMMENT ON COLUMN procedure_step_stop_samples.for_each_value_namespace_id IS 'Namespace of `for_each_value_id`.';
COMMENT ON COLUMN procedure_step_stop_samples.for_each_value_id IS 'Collection value of the parent run holding the sample.';
COMMENT ON COLUMN procedure_step_stop_samples.asset_namespace_id IS 'Namespace of `asset_id`.';
COMMENT ON COLUMN procedure_step_stop_samples.asset_id IS 'Sample stopped.';
COMMENT ON COLUMN procedure_step_stop_samples.iteration IS 'Pass of the step for the sample.';
-- Supports the foreign key check from `procedure_step_stops`.
CREATE INDEX ON procedure_step_stop_samples (stop_namespace_id, stop_id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id,
    organization_id);
-- Supports lookups by `for_each_value_id` and the foreign key check from `asset_collection_elements`.
CREATE INDEX ON procedure_step_stop_samples (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id, asset_namespace_id,
    asset_id, organization_namespace_id, organization_id);

CREATE TABLE procedure_stop_reversals (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_procedure_namespace_id UUID NOT NULL,
    parent_procedure_id UUID NOT NULL,
    stop_sample_namespace_id UUID NOT NULL,
    stop_sample_id UUID NOT NULL,
    stop_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('ended') STORED,
    CONSTRAINT procedure_stop_reversals_stop_sample_fkey FOREIGN KEY (stop_sample_namespace_id, stop_sample_id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id)
        REFERENCES procedure_step_stop_samples (namespace_id, id, stop_kind_id, parent_procedure_namespace_id, parent_procedure_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    reason TEXT NOT NULL CONSTRAINT procedure_stop_reversals_reason CHECK (reason <> '' AND length(reason) <= 8192),
    reversed_by_id UUID REFERENCES users (id),
    reversed_by_installation_namespace_id UUID,
    reversed_by_installation_id UUID,
    CHECK ((reversed_by_installation_namespace_id IS NULL) = (reversed_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, reversed_by_installation_namespace_id, reversed_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    reversed_at TIMESTAMPTZ NOT NULL CHECK (reversed_at <= now() + interval '5 minutes'),
    CONSTRAINT procedure_stop_reversals_stop_sample_key UNIQUE (stop_sample_namespace_id, stop_sample_id, parent_procedure_namespace_id, parent_procedure_id,
        organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_stop_reversals IS 'The reversal of an end for one sample, which returns it to its step.';
COMMENT ON COLUMN procedure_stop_reversals.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_stop_reversals.id IS 'Identifier of the reversal.';
COMMENT ON COLUMN procedure_stop_reversals.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_stop_reversals.organization_id IS 'connetto organization owning the parent run.';
COMMENT ON COLUMN procedure_stop_reversals.parent_procedure_namespace_id IS 'Namespace of `parent_procedure_id`.';
COMMENT ON COLUMN procedure_stop_reversals.parent_procedure_id IS 'Parent run whose stop is reversed.';
COMMENT ON COLUMN procedure_stop_reversals.stop_sample_namespace_id IS 'Namespace of `stop_sample_id`.';
COMMENT ON COLUMN procedure_stop_reversals.stop_sample_id IS 'Sample of an ended stop the reversal returns.';
COMMENT ON COLUMN procedure_stop_reversals.stop_kind_id IS 'Constant `ended`, the only kind of stop reversed.';
COMMENT ON COLUMN procedure_stop_reversals.reason IS 'Why the end is reversed.';
COMMENT ON COLUMN procedure_stop_reversals.reversed_by_id IS 'connetto user who reversed the end.';
COMMENT ON COLUMN procedure_stop_reversals.reversed_by_installation_namespace_id IS 'Namespace of `reversed_by_installation_id`.';
COMMENT ON COLUMN procedure_stop_reversals.reversed_by_installation_id IS 'connetto app installation that reversed the end.';
COMMENT ON COLUMN procedure_stop_reversals.reversed_at IS 'When the end was reversed, by the clock of the device that recorded it.';
-- Supports lookups by `reversed_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_stop_reversals (reversed_by_id);
-- Supports lookups by `reversed_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_stop_reversals (organization_namespace_id, organization_id, reversed_by_installation_namespace_id, reversed_by_installation_id);

CREATE TABLE procedure_bound_values (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    procedure_template_namespace_id UUID NOT NULL,
    procedure_template_id UUID NOT NULL,
    FOREIGN KEY (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    variable_namespace_id UUID NOT NULL,
    variable_id UUID NOT NULL,
    CONSTRAINT procedure_bound_values_variable_fkey FOREIGN KEY (procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    source_procedure_namespace_id UUID NOT NULL,
    source_procedure_id UUID NOT NULL,
    source_procedure_template_namespace_id UUID NOT NULL,
    source_procedure_template_id UUID NOT NULL,
    CONSTRAINT procedure_bound_values_source_procedure_fkey FOREIGN KEY (source_procedure_namespace_id, source_procedure_id, source_procedure_template_namespace_id,
        source_procedure_template_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    source_variable_namespace_id UUID NOT NULL,
    source_variable_id UUID NOT NULL,
    CONSTRAINT procedure_bound_values_source_variable_fkey FOREIGN KEY (source_procedure_template_namespace_id, source_procedure_template_id, source_variable_namespace_id, source_variable_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    bound_by_id UUID REFERENCES users (id),
    bound_by_installation_namespace_id UUID,
    bound_by_installation_id UUID,
    CHECK ((bound_by_installation_namespace_id IS NULL) = (bound_by_installation_id IS NULL)),
    FOREIGN KEY (organization_namespace_id, organization_id, bound_by_installation_namespace_id, bound_by_installation_id)
        REFERENCES app_installations (organization_namespace_id, organization_id, namespace_id, id),
    bound_at TIMESTAMPTZ NOT NULL CHECK (bound_at <= now() + interval '5 minutes'),
    version INTEGER NOT NULL DEFAULT 1 CHECK (version > 0),
    CONSTRAINT procedure_bound_values_procedure_variable_version_key UNIQUE (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, version, organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_bound_values IS 'A variable of a run taking the value a completed run of another root recorded, in every version of it. The last binding of a variable counts, until the run records its own value.';
COMMENT ON COLUMN procedure_bound_values.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_bound_values.id IS 'Identifier of the binding.';
COMMENT ON COLUMN procedure_bound_values.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_bound_values.organization_id IS 'connetto organization owning the binding run.';
COMMENT ON COLUMN procedure_bound_values.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_bound_values.procedure_id IS 'Run whose variable takes the value.';
COMMENT ON COLUMN procedure_bound_values.procedure_template_namespace_id IS 'Namespace of `procedure_template_id`.';
COMMENT ON COLUMN procedure_bound_values.procedure_template_id IS 'Template of the run.';
COMMENT ON COLUMN procedure_bound_values.variable_namespace_id IS 'Namespace of `variable_id`.';
COMMENT ON COLUMN procedure_bound_values.variable_id IS 'Variable of the template of the run taking the value.';
COMMENT ON COLUMN procedure_bound_values.source_procedure_namespace_id IS 'Namespace of `source_procedure_id`.';
COMMENT ON COLUMN procedure_bound_values.source_procedure_id IS 'Completed run recording the value.';
COMMENT ON COLUMN procedure_bound_values.source_procedure_template_namespace_id IS 'Namespace of `source_procedure_template_id`.';
COMMENT ON COLUMN procedure_bound_values.source_procedure_template_id IS 'Template of the source run.';
COMMENT ON COLUMN procedure_bound_values.source_variable_namespace_id IS 'Namespace of `source_variable_id`.';
COMMENT ON COLUMN procedure_bound_values.source_variable_id IS 'Variable of the source run holding the value.';
COMMENT ON COLUMN procedure_bound_values.bound_by_id IS 'connetto user who bound the value.';
COMMENT ON COLUMN procedure_bound_values.bound_by_installation_namespace_id IS 'Namespace of `bound_by_installation_id`.';
COMMENT ON COLUMN procedure_bound_values.bound_by_installation_id IS 'connetto app installation that bound the value.';
COMMENT ON COLUMN procedure_bound_values.bound_at IS 'When the value was bound, by the clock of the device that recorded it.';
COMMENT ON COLUMN procedure_bound_values.version IS 'Order of the bindings of one variable, the first 1.';
-- Supports lookups by `procedure_id` and the cascade from `procedures`.
CREATE INDEX ON procedure_bound_values (procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, organization_namespace_id,
    organization_id);
-- Supports lookups by `variable_id` and its foreign key check.
CREATE INDEX ON procedure_bound_values (variable_namespace_id, variable_id, procedure_template_namespace_id, procedure_template_id);
-- Supports lookups by `source_procedure_id` and its foreign key check.
CREATE INDEX ON procedure_bound_values (source_procedure_namespace_id, source_procedure_id, source_procedure_template_namespace_id, source_procedure_template_id,
    organization_namespace_id, organization_id);
-- Supports lookups by `source_variable_id` and its foreign key check.
CREATE INDEX ON procedure_bound_values (source_variable_namespace_id, source_variable_id, source_procedure_template_namespace_id, source_procedure_template_id);
-- Supports lookups by `bound_by_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_bound_values (bound_by_id);
-- Supports lookups by `bound_by_installation_id` and the foreign key check from `app_installations`.
CREATE INDEX ON procedure_bound_values (organization_namespace_id, organization_id, bound_by_installation_namespace_id, bound_by_installation_id);

CREATE TABLE procedure_origin_deviations (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    requirement_template_namespace_id UUID NOT NULL,
    requirement_template_id UUID NOT NULL,
    requirement_namespace_id UUID NOT NULL,
    requirement_id UUID NOT NULL,
    CONSTRAINT procedure_origin_deviations_requirement_fkey FOREIGN KEY (requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id)
        REFERENCES procedure_template_origin_requirements (procedure_template_namespace_id, procedure_template_id, namespace_id, id) DEFERRABLE INITIALLY DEFERRED,
    person_id UUID REFERENCES users (id),
    reason TEXT CHECK (reason <> '' AND length(reason) <= 8192),
    CONSTRAINT procedure_origin_deviations_procedure_requirement_person_key UNIQUE NULLS NOT DISTINCT (procedure_namespace_id, procedure_id, requirement_template_namespace_id,
        requirement_template_id, requirement_namespace_id, requirement_id, person_id,
        organization_namespace_id, organization_id)
);
COMMENT ON TABLE procedure_origin_deviations IS 'Why a run goes without an origin its template requires, for every recorder or, under `hidden`, for one person.';
COMMENT ON COLUMN procedure_origin_deviations.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_origin_deviations.id IS 'Identifier of the deviation.';
COMMENT ON COLUMN procedure_origin_deviations.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_origin_deviations.organization_id IS 'connetto organization owning the run.';
COMMENT ON COLUMN procedure_origin_deviations.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_origin_deviations.procedure_id IS 'Run deviating.';
COMMENT ON COLUMN procedure_origin_deviations.requirement_template_namespace_id IS 'Namespace of `requirement_template_id`.';
COMMENT ON COLUMN procedure_origin_deviations.requirement_template_id IS 'Template owning `requirement_id`.';
COMMENT ON COLUMN procedure_origin_deviations.requirement_namespace_id IS 'Namespace of `requirement_id`.';
COMMENT ON COLUMN procedure_origin_deviations.requirement_id IS 'Origin requirement the run deviates from.';
COMMENT ON COLUMN procedure_origin_deviations.person_id IS 'connetto user the deviation is for under `hidden`.';
COMMENT ON COLUMN procedure_origin_deviations.reason IS 'Why the run deviates, absent for a guideline blinding.';
-- Supports lookups by `requirement_id` and its foreign key check.
CREATE INDEX ON procedure_origin_deviations (requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id);
-- Supports lookups by `person_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_origin_deviations (person_id);

CREATE TABLE procedure_origin_flags (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    procedure_namespace_id UUID NOT NULL,
    procedure_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id, procedure_namespace_id, procedure_id)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id) ON DELETE CASCADE,
    requirement_template_namespace_id UUID NOT NULL,
    requirement_template_id UUID NOT NULL,
    requirement_namespace_id UUID NOT NULL,
    requirement_id UUID NOT NULL,
    presence_id TEXT NOT NULL,
    CONSTRAINT procedure_origin_flags_requirement_fkey FOREIGN KEY (requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id, presence_id)
        REFERENCES procedure_template_origin_requirements (procedure_template_namespace_id, procedure_template_id, namespace_id, id, presence_id) DEFERRABLE INITIALLY DEFERRED,
    person_id UUID REFERENCES users (id),
    CONSTRAINT procedure_origin_flags_person_hidden CHECK ((presence_id = 'hidden') = (person_id IS NOT NULL)),
    flagged_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT procedure_origin_flags_procedure_requirement_person_key UNIQUE NULLS NOT DISTINCT (procedure_namespace_id, procedure_id, requirement_template_namespace_id,
        requirement_template_id, requirement_namespace_id, requirement_id, person_id)
);
COMMENT ON TABLE procedure_origin_flags IS 'A run flagged by the server for an origin requirement it misses, for every recorder or, under `hidden`, for one person.';
COMMENT ON COLUMN procedure_origin_flags.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN procedure_origin_flags.id IS 'Identifier of the flag.';
COMMENT ON COLUMN procedure_origin_flags.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN procedure_origin_flags.organization_id IS 'connetto organization owning the run.';
COMMENT ON COLUMN procedure_origin_flags.procedure_namespace_id IS 'Namespace of `procedure_id`.';
COMMENT ON COLUMN procedure_origin_flags.procedure_id IS 'Run flagged.';
COMMENT ON COLUMN procedure_origin_flags.requirement_template_namespace_id IS 'Namespace of `requirement_template_id`.';
COMMENT ON COLUMN procedure_origin_flags.requirement_template_id IS 'Template owning `requirement_id`.';
COMMENT ON COLUMN procedure_origin_flags.requirement_namespace_id IS 'Namespace of `requirement_id`.';
COMMENT ON COLUMN procedure_origin_flags.requirement_id IS 'Origin requirement the run misses.';
COMMENT ON COLUMN procedure_origin_flags.presence_id IS 'Presence of the requirement, whose `hidden` names a person.';
COMMENT ON COLUMN procedure_origin_flags.person_id IS 'connetto user the flag is for under `hidden`.';
COMMENT ON COLUMN procedure_origin_flags.flagged_at IS 'When the server flagged the run.';
-- Supports lookups by `requirement_id` and its foreign key check.
CREATE INDEX ON procedure_origin_flags (requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id, presence_id);
-- Supports lookups by `person_id` and the foreign key check from `users`.
CREATE INDEX ON procedure_origin_flags (person_id);

-- Sets `flagged_at` to the clock of the server.
CREATE FUNCTION stamp_flagged_at() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.flagged_at := now();
    RETURN NEW;
END;
$$;
ALTER FUNCTION stamp_flagged_at() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION stamp_flagged_at() FROM PUBLIC;
-- Stamps `flagged_at` with the clock of the server on every write.
CREATE TRIGGER procedure_origin_flags_stamp BEFORE INSERT OR UPDATE ON procedure_origin_flags FOR EACH ROW EXECUTE FUNCTION stamp_flagged_at();

ALTER TABLE public.values ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.values FORCE ROW LEVEL SECURITY;
ALTER TABLE asset_collection_elements ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_collection_elements FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_values FORCE ROW LEVEL SECURITY;
ALTER TABLE model_property_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE model_property_values FORCE ROW LEVEL SECURITY;
ALTER TABLE asset_property_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_property_values FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_argument_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_argument_values FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_condition_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_origin_condition_values FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraint_argument_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_template_constraint_argument_values FORCE ROW LEVEL SECURITY;
GRANT SELECT ON procedure_template_origin_condition_values, procedure_template_constraint_argument_values TO aps_writer;
-- Rejects a fixed argument added to a template that is not a draft.
CREATE TRIGGER procedure_template_argument_values_freeze AFTER INSERT ON procedure_template_argument_values
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_step_relation();
-- Rejects a fixed value of an origin condition added to a template that is not a draft.
CREATE TRIGGER procedure_template_origin_condition_values_freeze AFTER INSERT ON procedure_template_origin_condition_values
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();
-- Rejects a fixed value of a constraint added to a template that is not a draft.
CREATE TRIGGER procedure_template_constraint_argument_values_freeze AFTER INSERT ON procedure_template_constraint_argument_values
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_member();

-- Refuses publishing a template with a step that can never meet an origin requirement of one of its inputs,
-- its own or one it passes on to a call below. What only a run can tell is left to the run.
CREATE FUNCTION guard_procedure_template_origins() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    refusal TEXT;
BEGIN
    -- Each variable of a call, at any depth, that holds what a step passes in or out, with the variable of the published template or the fixed value it holds.
    WITH RECURSIVE reach AS (
        SELECT binding.step_namespace_id, binding.step_id, binding.child_template_namespace_id AS callee_namespace_id, binding.child_template_id AS callee_id,
            binding.child_variable_namespace_id AS callee_variable_namespace_id, binding.child_variable_id AS callee_variable_id,
            binding.child_direction_id AS direction_id, binding.child_role_id AS role_id,
            binding.parent_variable_namespace_id AS bound_namespace_id, binding.parent_variable_id AS bound_id,
            NULL::UUID AS fixed_namespace_id, NULL::UUID AS fixed_id,
            binding.child_template_namespace_id AS template_namespace_id, binding.child_template_id AS template_id,
            binding.child_variable_namespace_id AS variable_namespace_id, binding.child_variable_id AS variable_id,
            binding.child_direction_id = 'output' AS is_output, binding.step_namespace_id::TEXT || binding.step_id::TEXT || binding.child_template_namespace_id::TEXT || binding.child_template_id::TEXT AS call_path, 1 AS depth
        FROM public.procedure_template_call_bindings binding
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id) = (NEW.namespace_id, NEW.id)
          AND (binding.organization_namespace_id, binding.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        UNION
        SELECT argument.step_namespace_id, argument.step_id, argument.child_template_namespace_id, argument.child_template_id,
            argument.child_variable_namespace_id, argument.child_variable_id, 'input', NULL, NULL, NULL, argument.namespace_id, argument.id,
            argument.child_template_namespace_id, argument.child_template_id, argument.child_variable_namespace_id, argument.child_variable_id,
            FALSE, argument.step_namespace_id::TEXT || argument.step_id::TEXT || argument.child_template_namespace_id::TEXT || argument.child_template_id::TEXT, 1
        FROM public.procedure_template_argument_values argument
        WHERE (argument.parent_template_namespace_id, argument.parent_template_id) = (NEW.namespace_id, NEW.id)
          AND (argument.organization_namespace_id, argument.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        UNION
        SELECT reached.step_namespace_id, reached.step_id, reached.callee_namespace_id, reached.callee_id, reached.callee_variable_namespace_id,
            reached.callee_variable_id, reached.direction_id, reached.role_id, reached.bound_namespace_id, reached.bound_id, reached.fixed_namespace_id, reached.fixed_id,
            inner_binding.child_template_namespace_id, inner_binding.child_template_id, inner_binding.child_variable_namespace_id, inner_binding.child_variable_id,
            reached.is_output AND inner_binding.child_direction_id = 'output',
            reached.call_path || inner_binding.step_namespace_id::TEXT || inner_binding.step_id::TEXT || inner_binding.child_template_namespace_id::TEXT || inner_binding.child_template_id::TEXT, reached.depth + 1
        FROM reach reached
        JOIN public.procedure_template_call_bindings inner_binding
          ON (inner_binding.parent_template_namespace_id, inner_binding.parent_template_id) = (reached.template_namespace_id, reached.template_id)
         AND (inner_binding.parent_variable_namespace_id, inner_binding.parent_variable_id) = (reached.variable_namespace_id, reached.variable_id)
        WHERE reached.depth < 4
    ),
    -- The same with the name each variable keeps across the versions of its template.
    holdings AS (
        SELECT reached.*, variable.name, template.first_version_namespace_id, template.first_version_id
        FROM reach reached
        JOIN public.procedure_template_variables variable ON (variable.namespace_id, variable.id) = (reached.variable_namespace_id, reached.variable_id)
          AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (reached.template_namespace_id, reached.template_id)
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (reached.template_namespace_id, reached.template_id)
    ),
    steps AS (
        SELECT step.namespace_id, step.id, step.name, step.optional, step.blocking, step.for_each_variable_namespace_id, step.for_each_variable_id
        FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.namespace_id, NEW.id)
          AND (step.organization_namespace_id, step.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ),
    -- Each pair of steps whose first has closed when the second starts.
    precedences AS (
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, edge.successor_step_namespace_id, edge.successor_step_id
        FROM public.procedure_template_step_edges edge
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (NEW.namespace_id, NEW.id)
          AND (edge.organization_namespace_id, edge.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        UNION
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id, precedence.successor_step_namespace_id, precedence.successor_step_id
        FROM precedences precedence
        JOIN public.procedure_template_step_edges edge ON (edge.successor_step_namespace_id, edge.successor_step_id)
            = (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id)
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (NEW.namespace_id, NEW.id)
          AND (edge.organization_namespace_id, edge.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
    ),
    -- Each requirement a step answers for, on what it passes in.
    asked AS (
        SELECT requirement.namespace_id, requirement.id, requirement.procedure_template_namespace_id, requirement.procedure_template_id,
            requirement.required_template_namespace_id, requirement.required_template_id, requirement.presence_id, requirement.through_sources,
            requirement.input_value_kind_id, passed.step_namespace_id, passed.step_id, step.name AS step_name, callee_variable.name AS input_name,
            step.for_each_variable_namespace_id, step.for_each_variable_id, passed.bound_namespace_id, passed.bound_id, passed.fixed_id, passed.call_path,
            required.first_version_namespace_id, required.first_version_id, required_variable.name
        FROM reach passed
        JOIN public.procedure_template_origin_requirements requirement
          ON (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (passed.template_namespace_id, passed.template_id)
         AND (requirement.input_variable_namespace_id, requirement.input_variable_id) = (passed.variable_namespace_id, passed.variable_id)
        JOIN public.procedure_templates required ON (required.namespace_id, required.id)
            = (requirement.required_template_namespace_id, requirement.required_template_id)
        JOIN public.procedure_template_variables required_variable ON (required_variable.namespace_id, required_variable.id)
            = (requirement.required_variable_namespace_id, requirement.required_variable_id)
          AND (required_variable.procedure_template_namespace_id, required_variable.procedure_template_id)
            = (requirement.required_template_namespace_id, requirement.required_template_id)
        JOIN steps step ON (step.namespace_id, step.id) = (passed.step_namespace_id, passed.step_id)
        JOIN public.procedure_template_variables callee_variable ON (callee_variable.namespace_id, callee_variable.id)
            = (passed.callee_variable_namespace_id, passed.callee_variable_id)
          AND (callee_variable.procedure_template_namespace_id, callee_variable.procedure_template_id) = (passed.callee_namespace_id, passed.callee_id)
        WHERE passed.direction_id = 'input' AND requirement.presence_id IN ('required', 'forbidden')
    ),
    -- Each call holding what a step passes in, in the variable a requirement of that step names, and whether its step comes before or after.
    origins AS (
        SELECT ask.namespace_id, ask.id, ask.procedure_template_namespace_id, ask.procedure_template_id, ask.required_template_namespace_id,
            ask.required_template_id, ask.presence_id, ask.input_value_kind_id, ask.step_name, ask.input_name, ask.call_path,
            held.step_namespace_id, held.step_id, held.template_namespace_id, held.template_id, held.name, held.call_path AS origin_path,
            EXISTS (SELECT 1 FROM precedences precedence
                WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (held.step_namespace_id, held.step_id)
                  AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (ask.step_namespace_id, ask.step_id)) AS comes_before,
            EXISTS (SELECT 1 FROM precedences precedence
                WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (ask.step_namespace_id, ask.step_id)
                  AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (held.step_namespace_id, held.step_id)) AS comes_after
        FROM asked ask
        JOIN holdings held ON (held.bound_namespace_id, held.bound_id) = (ask.bound_namespace_id, ask.bound_id)
          AND (held.first_version_namespace_id, held.first_version_id, held.name) = (ask.first_version_namespace_id, ask.first_version_id, ask.name)
        WHERE held.is_output OR ask.input_value_kind_id = 'asset'
    ),
    -- Each argument of each condition, a variable of the origin run by its name, a variable of the requiring template or a fixed value.
    condition_arguments AS (
        SELECT condition.namespace_id, condition.id, condition.requirement_namespace_id, condition.requirement_id, condition.procedure_template_namespace_id,
            condition.procedure_template_id, condition.catalog_function_id, argument.position, named.name AS origin_name,
            argument.requiring_variable_namespace_id, argument.requiring_variable_id, stored.namespace_id AS value_namespace_id, stored.id AS value_id
        FROM public.procedure_template_origin_conditions condition
        JOIN public.procedure_template_origin_condition_arguments argument ON (argument.condition_namespace_id, argument.condition_id) = (condition.namespace_id, condition.id)
          AND (argument.procedure_template_namespace_id, argument.procedure_template_id) = (condition.procedure_template_namespace_id, condition.procedure_template_id)
          AND (argument.required_template_namespace_id, argument.required_template_id) = (condition.required_template_namespace_id, condition.required_template_id)
          AND (argument.required_template_organization_namespace_id, argument.required_template_organization_id)
            = (condition.required_template_organization_namespace_id, condition.required_template_organization_id)
          AND (argument.organization_namespace_id, argument.organization_id) = (condition.organization_namespace_id, condition.organization_id)
        LEFT JOIN public.procedure_template_variables named ON (named.namespace_id, named.id) = (argument.origin_variable_namespace_id, argument.origin_variable_id)
          AND (named.procedure_template_namespace_id, named.procedure_template_id) = (argument.required_template_namespace_id, argument.required_template_id)
        LEFT JOIN public.procedure_template_origin_condition_values stored
          ON (stored.condition_namespace_id, stored.condition_id, stored.position, stored.fixed)
              = (argument.condition_namespace_id, argument.condition_id, argument.position, argument.fixed)
         AND (stored.procedure_template_namespace_id, stored.procedure_template_id) = (argument.procedure_template_namespace_id, argument.procedure_template_id)
         AND (stored.organization_namespace_id, stored.organization_id) = (argument.organization_namespace_id, argument.organization_id)
    ),
    -- Each argument with the call and the variable giving it, the one of its name in the version the origin runs.
    arguments AS (
        SELECT origin.id AS requirement_id, origin.call_path, origin.origin_path, argument.namespace_id AS condition_namespace_id, argument.id AS condition_id,
            argument.catalog_function_id, argument.position, origin.origin_path AS holder_path, variable.procedure_template_namespace_id AS owner_namespace_id,
            variable.procedure_template_id AS owner_id, variable.namespace_id AS variable_namespace_id, variable.id AS variable_id,
            NULL::UUID AS value_namespace_id, NULL::UUID AS value_id
        FROM origins origin
        JOIN condition_arguments argument ON (argument.requirement_namespace_id, argument.requirement_id) = (origin.namespace_id, origin.id)
          AND (argument.procedure_template_namespace_id, argument.procedure_template_id) = (origin.procedure_template_namespace_id, origin.procedure_template_id)
        JOIN public.procedure_template_variables variable ON variable.name = argument.origin_name
          AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (origin.template_namespace_id, origin.template_id)
        UNION ALL
        SELECT origin.id, origin.call_path, origin.origin_path, argument.namespace_id, argument.id, argument.catalog_function_id, argument.position, origin.call_path,
            argument.procedure_template_namespace_id, argument.procedure_template_id, argument.requiring_variable_namespace_id, argument.requiring_variable_id,
            argument.value_namespace_id, argument.value_id
        FROM origins origin
        JOIN condition_arguments argument ON (argument.requirement_namespace_id, argument.requirement_id) = (origin.namespace_id, origin.id)
          AND (argument.procedure_template_namespace_id, argument.procedure_template_id) = (origin.procedure_template_namespace_id, origin.procedure_template_id)
        WHERE argument.origin_name IS NULL
    ),
    -- What the templates fix of each argument, the variable of the published template it holds, the asset and the model.
    known AS (
        SELECT argument.requirement_id, argument.call_path, argument.origin_path, argument.condition_namespace_id, argument.condition_id, argument.catalog_function_id,
            argument.position, argument.value_id IS NOT NULL AS is_fixed, held.bound_namespace_id, held.bound_id,
            given.bound_asset_namespace_id AS asset_namespace_id, given.bound_asset_id AS asset_id,
            coalesce(given.bound_asset_model_namespace_id, bound.asset_model_namespace_id, declaration.asset_model_namespace_id) AS model_namespace_id,
            coalesce(given.bound_asset_model_id, bound.asset_model_id, declaration.asset_model_id) AS model_id
        FROM arguments argument
        LEFT JOIN public.value_declarations declaration ON (declaration.namespace_id, declaration.id) = (argument.variable_namespace_id, argument.variable_id)
          AND (declaration.owner_namespace_id, declaration.owner_id) = (argument.owner_namespace_id, argument.owner_id)
        LEFT JOIN reach held ON held.call_path = argument.holder_path
          AND (held.variable_namespace_id, held.variable_id) = (argument.variable_namespace_id, argument.variable_id)
        LEFT JOIN public.value_declarations bound ON (bound.namespace_id, bound.id) = (held.bound_namespace_id, held.bound_id)
          AND (bound.owner_namespace_id, bound.owner_id) = (NEW.namespace_id, NEW.id)
          AND (bound.organization_namespace_id, bound.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        LEFT JOIN public.values given ON (given.resource_namespace_id, given.resource_id, given.namespace_id, given.id)
            = (CASE WHEN argument.value_id IS NULL THEN NEW.namespace_id ELSE argument.owner_namespace_id END,
              CASE WHEN argument.value_id IS NULL THEN NEW.id ELSE argument.owner_id END,
              coalesce(argument.value_namespace_id, held.fixed_namespace_id), coalesce(argument.value_id, held.fixed_id))
    ),
    -- Whether each condition holds on each origin, `NULL` when only the run can tell.
    verdicts AS (
        SELECT asset.requirement_id, asset.call_path, asset.origin_path, asset.condition_namespace_id, asset.condition_id, asset.catalog_function_id, CASE
                WHEN asset.catalog_function_id IN ('same_asset', 'is_asset') THEN CASE
                    WHEN (asset.bound_namespace_id, asset.bound_id) = (other.bound_namespace_id, other.bound_id) THEN TRUE
                    ELSE (asset.asset_namespace_id, asset.asset_id) = (other.asset_namespace_id, other.asset_id)
                END
                WHEN asset.catalog_function_id = 'descends_from' AND other.is_fixed AND asset.model_id IS NOT NULL THEN CASE
                    WHEN EXISTS (SELECT 1 FROM public.asset_model_ancestors ancestry
                        WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (asset.model_namespace_id, asset.model_id)
                          AND (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (other.model_namespace_id, other.model_id)) THEN TRUE
                    WHEN NOT EXISTS (SELECT 1 FROM public.asset_model_ancestors ancestry
                        WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (other.model_namespace_id, other.model_id)
                          AND (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (asset.model_namespace_id, asset.model_id)) THEN FALSE
                END
            END AS holds
        FROM known asset
        JOIN known other ON (other.requirement_id, other.call_path, other.origin_path, other.condition_namespace_id, other.condition_id)
            = (asset.requirement_id, asset.call_path, asset.origin_path, asset.condition_namespace_id, asset.condition_id)
        WHERE asset.position = 1 AND other.position = 2
    ),
    -- The step writing each variable with a default, the first of its branches that leaves the variable unbound, and an output that may have no value.
    default_writers AS (
        SELECT written.bound_namespace_id, written.bound_id, variable.name AS variable_name, step.namespace_id, step.id, step.name, step.optional, step.blocking,
            step.for_each_variable_namespace_id, step.for_each_variable_id,
            EXISTS (
                SELECT 1 FROM public.procedure_template_statements statement
                WHERE (statement.statement_step_namespace_id, statement.statement_step_id) = (step.namespace_id, step.id)
                  AND (statement.procedure_template_namespace_id, statement.procedure_template_id) = (NEW.namespace_id, NEW.id)
                  AND (statement.organization_namespace_id, statement.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)) AS runs_in_case,
            (SELECT min(alternative.position) FROM public.procedure_template_step_alternatives alternative
             WHERE (alternative.step_namespace_id, alternative.step_id) = (step.namespace_id, step.id)
               AND (alternative.parent_template_namespace_id, alternative.parent_template_id) = (NEW.namespace_id, NEW.id)
               AND (alternative.organization_namespace_id, alternative.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
               AND NOT EXISTS (
                   SELECT 1 FROM reach bound
                   WHERE (bound.step_namespace_id, bound.step_id) = (step.namespace_id, step.id) AND bound.direction_id = 'output'
                     AND (bound.callee_namespace_id, bound.callee_id) = (alternative.child_template_namespace_id, alternative.child_template_id)
                     AND (bound.bound_namespace_id, bound.bound_id) = (written.bound_namespace_id, written.bound_id))) AS unbound_position,
            (SELECT min(binding.child_empty_output_name) FROM public.procedure_template_call_bindings binding
             WHERE (binding.step_namespace_id, binding.step_id) = (step.namespace_id, step.id)
               AND (binding.parent_variable_namespace_id, binding.parent_variable_id) = (written.bound_namespace_id, written.bound_id)
               AND (binding.parent_template_namespace_id, binding.parent_template_id) = (NEW.namespace_id, NEW.id)
               AND (binding.organization_namespace_id, binding.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)) AS nullable_output
        FROM (SELECT DISTINCT passed.bound_namespace_id, passed.bound_id, passed.step_namespace_id, passed.step_id FROM reach passed WHERE passed.direction_id = 'output') written
        JOIN steps step ON (step.namespace_id, step.id) = (written.step_namespace_id, written.step_id)
        JOIN public.procedure_template_variables variable ON (variable.namespace_id, variable.id) = (written.bound_namespace_id, written.bound_id)
          AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (NEW.namespace_id, NEW.id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        JOIN public.value_declarations declaration ON (declaration.namespace_id, declaration.id) = (variable.namespace_id, variable.id)
          AND (declaration.owner_namespace_id, declaration.owner_id) = (NEW.namespace_id, NEW.id)
          AND (declaration.organization_namespace_id, declaration.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE declaration.default_float IS NOT NULL OR declaration.default_integer IS NOT NULL OR declaration.default_boolean IS NOT NULL
            OR declaration.default_text IS NOT NULL OR EXISTS (
                SELECT 1 FROM public.declaration_choices choice
                WHERE (choice.declaration_namespace_id, choice.declaration_id) = (declaration.namespace_id, declaration.id) AND choice.is_default
                  AND (choice.resource_namespace_id, choice.resource_id) = (NEW.namespace_id, NEW.id)
                  AND (choice.organization_namespace_id, choice.organization_id) = (NEW.organization_namespace_id, NEW.organization_id))
    ),
    -- The path on which each value asked for is a default, `NULL` when a step writes it on every path.
    defaults AS (
        SELECT ask.step_name, ask.input_name, writer.variable_name, CASE
                WHEN writer.runs_in_case THEN 'that never meets the case of statement step ' || writer.name
                WHEN NOT EXISTS (SELECT 1 FROM precedences precedence
                    WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (writer.namespace_id, writer.id)
                      AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (ask.step_namespace_id, ask.step_id))
                    THEN 'that reaches the step before step ' || writer.name
                WHEN writer.optional THEN 'that skips optional step ' || writer.name
                WHEN NOT writer.blocking THEN 'that leaves non-blocking step ' || writer.name || ' open'
                WHEN writer.unbound_position IS NOT NULL THEN 'that takes branch ' || writer.unbound_position::TEXT || ' of step ' || writer.name
                WHEN writer.for_each_variable_id IS NOT NULL AND (writer.for_each_variable_namespace_id, writer.for_each_variable_id)
                    IS DISTINCT FROM (ask.for_each_variable_namespace_id, ask.for_each_variable_id)
                    THEN 'where the for each of step ' || writer.name || ' is empty'
                ELSE 'where output ' || writer.nullable_output || ' of step ' || writer.name || ' has no value'
            END AS path
        FROM asked ask
        JOIN default_writers writer ON (writer.bound_namespace_id, writer.bound_id) = (ask.bound_namespace_id, ask.bound_id)
        WHERE ask.presence_id = 'required' AND ask.input_value_kind_id <> 'asset'
    ),
    refusals AS (
        SELECT ask.step_name, ask.input_name, 'the step passes a fixed value' AS cause
        FROM asked ask
        WHERE ask.presence_id = 'required' AND ask.input_value_kind_id <> 'asset' AND ask.fixed_id IS NOT NULL
        UNION ALL
        SELECT ask.step_name, ask.input_name, variable.name || ' is derived'
        FROM asked ask
        JOIN public.procedure_template_derived_variables derived ON (derived.variable_namespace_id, derived.variable_id) = (ask.bound_namespace_id, ask.bound_id)
          AND (derived.resource_namespace_id, derived.resource_id) = (NEW.namespace_id, NEW.id)
          AND (derived.organization_namespace_id, derived.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        JOIN public.procedure_template_variables variable ON (variable.namespace_id, variable.id) = (ask.bound_namespace_id, ask.bound_id)
          AND (variable.procedure_template_namespace_id, variable.procedure_template_id) = (NEW.namespace_id, NEW.id)
          AND (variable.organization_namespace_id, variable.organization_id) = (NEW.organization_namespace_id, NEW.organization_id)
        WHERE ask.presence_id = 'required' AND ask.input_value_kind_id <> 'asset'
        UNION ALL
        -- A value whose innermost writer is another output, and an asset the template produces that no step held as required.
        SELECT ask.step_name, ask.input_name, 'output ' || callee_output.name || ' of step ' || writer.name || ' writes it'
        FROM asked ask
        JOIN reach written ON (written.bound_namespace_id, written.bound_id) = (ask.bound_namespace_id, ask.bound_id)
        JOIN steps writer ON (writer.namespace_id, writer.id) = (written.step_namespace_id, written.step_id)
        JOIN public.procedure_template_variables callee_output ON (callee_output.namespace_id, callee_output.id) = (written.callee_variable_namespace_id, written.callee_variable_id)
          AND (callee_output.procedure_template_namespace_id, callee_output.procedure_template_id) = (written.callee_namespace_id, written.callee_id)
        WHERE ask.presence_id = 'required' AND written.is_output AND CASE
            WHEN ask.input_value_kind_id = 'asset' THEN written.role_id = 'produced' AND NOT ask.through_sources AND NOT EXISTS (
                SELECT 1 FROM origins origin
                WHERE (origin.namespace_id, origin.id, origin.call_path) = (ask.namespace_id, ask.id, ask.call_path) AND NOT origin.comes_after)
            ELSE NOT EXISTS (
                SELECT 1 FROM public.procedure_template_call_bindings below
                WHERE (below.parent_template_namespace_id, below.parent_template_id) = (written.template_namespace_id, written.template_id)
                  AND (below.parent_variable_namespace_id, below.parent_variable_id) = (written.variable_namespace_id, written.variable_id)
                  AND below.child_direction_id = 'output')
              AND NOT EXISTS (
                SELECT 1 FROM origins origin
                WHERE (origin.namespace_id, origin.id, origin.call_path) = (ask.namespace_id, ask.id, ask.call_path)
                  AND substr(written.call_path, 1, length(origin.origin_path)) = origin.origin_path)
        END
        UNION ALL
        SELECT defaulted.step_name, defaulted.input_name, defaulted.variable_name || ' takes its default on the path ' || defaulted.path
        FROM defaults defaulted
        WHERE defaulted.path IS NOT NULL
        UNION ALL
        -- The origin of an asset is the last call that held it, known when every other one comes before that call or after the step.
        SELECT origin.step_name, origin.input_name, 'condition ' || verdict.catalog_function_id || ' cannot hold'
        FROM origins origin
        JOIN verdicts verdict ON (verdict.requirement_id, verdict.call_path, verdict.origin_path) = (origin.id, origin.call_path, origin.origin_path)
        WHERE origin.presence_id = 'required' AND NOT verdict.holds AND (origin.input_value_kind_id <> 'asset' OR (origin.comes_before AND NOT EXISTS (
            SELECT 1 FROM origins other
            WHERE (other.namespace_id, other.id, other.call_path) = (origin.namespace_id, origin.id, origin.call_path)
              AND other.origin_path <> origin.origin_path AND NOT other.comes_after
              AND NOT EXISTS (SELECT 1 FROM precedences precedence
                  WHERE (precedence.predecessor_step_namespace_id, precedence.predecessor_step_id) = (other.step_namespace_id, other.step_id)
                    AND (precedence.successor_step_namespace_id, precedence.successor_step_id) = (origin.step_namespace_id, origin.step_id)))))
        UNION ALL
        SELECT origin.step_name, origin.input_name, 'step ' || holder.name || ' holds the asset in ' || origin.name
        FROM origins origin
        JOIN steps holder ON (holder.namespace_id, holder.id) = (origin.step_namespace_id, origin.step_id)
        WHERE origin.presence_id = 'forbidden' AND origin.comes_before AND NOT EXISTS (
            SELECT 1 FROM public.procedure_template_origin_conditions condition
            WHERE (condition.requirement_namespace_id, condition.requirement_id) = (origin.namespace_id, origin.id)
              AND (condition.procedure_template_namespace_id, condition.procedure_template_id) = (origin.procedure_template_namespace_id, origin.procedure_template_id)
              AND NOT EXISTS (
                  SELECT 1 FROM verdicts verdict
                  WHERE (verdict.requirement_id, verdict.call_path, verdict.origin_path) = (origin.id, origin.call_path, origin.origin_path)
                    AND (verdict.condition_namespace_id, verdict.condition_id) = (condition.namespace_id, condition.id) AND verdict.holds))
    )
    SELECT 'Step ' || refused.step_name || ' of procedure template ' || NEW.name || ' cannot meet the origin requirement of input ' || refused.input_name
        || ', since ' || refused.cause INTO refusal
    FROM refusals refused
    ORDER BY refused.step_name, refused.input_name, refused.cause
    LIMIT 1;
    IF refusal IS NOT NULL THEN
        RAISE EXCEPTION '%', refusal USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_template_origins() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_template_origins() FROM PUBLIC;
GRANT SELECT ON public.values, procedure_template_argument_values, procedure_template_origin_requirements TO aps_writer;
-- Rejects publishing a template that can never meet an origin requirement.
CREATE TRIGGER procedure_templates_publication_origins AFTER UPDATE OF state_id ON procedure_templates
    FOR EACH ROW WHEN (OLD.state_id = 'draft' AND NEW.state_id = 'published') EXECUTE FUNCTION guard_procedure_template_origins();

-- Refuses a value of kind `choice` that its declaration does not offer.
CREATE FUNCTION guard_value_choice() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.declaration_choices offered
        WHERE (offered.resource_namespace_id, offered.resource_id) = (NEW.declaration_owner_namespace_id, NEW.declaration_owner_id)
          AND (offered.declaration_namespace_id, offered.declaration_id) = (NEW.declaration_namespace_id, NEW.declaration_id)
          AND offered.choice = NEW.text_value
    ) THEN
        RAISE EXCEPTION 'Undeclared choice' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_value_choice() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_value_choice() FROM PUBLIC;
-- Rejects a choice outside the ones its declaration offers.
CREATE TRIGGER values_choice BEFORE INSERT OR UPDATE OF text_value ON public.values
    FOR EACH ROW WHEN (NEW.value_kind_id = 'choice') EXECUTE FUNCTION guard_value_choice();

-- Refuses a number or an integer outside the range of its declaration. A run records such a value and states its reason in `value_deviations`.
CREATE FUNCTION guard_value_range() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.value_declarations declaration
        WHERE (declaration.owner_namespace_id, declaration.owner_id) = (NEW.declaration_owner_namespace_id, NEW.declaration_owner_id)
          AND (declaration.namespace_id, declaration.id) = (NEW.declaration_namespace_id, NEW.declaration_id)
          AND (NEW.float_value < declaration.minimum_float OR NEW.float_value > declaration.maximum_float
              OR NEW.integer_value < declaration.minimum_integer OR NEW.integer_value > declaration.maximum_integer)
    ) THEN
        RAISE EXCEPTION 'Property or argument is outside its declared range' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_value_range() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_value_range() FROM PUBLIC;
-- Rejects a property or a fixed argument outside its declared range.
CREATE TRIGGER values_range AFTER INSERT OR UPDATE OF float_value, integer_value ON public.values
    FOR EACH ROW WHEN (NEW.value_kind_id IN ('number', 'integer') AND NEW.table_name_id <> 'procedure_values'::public.table_kind) EXECUTE FUNCTION guard_value_range();

-- Refuses a model that does not descend from the model its declaration names.
CREATE FUNCTION guard_value_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.value_declarations declaration
        WHERE (declaration.owner_namespace_id, declaration.owner_id) = (NEW.declaration_owner_namespace_id, NEW.declaration_owner_id)
          AND (declaration.namespace_id, declaration.id) = (NEW.declaration_namespace_id, NEW.declaration_id)
          AND declaration.asset_model_id IS NOT NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.asset_model_ancestors ancestry
              WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (NEW.bound_asset_model_namespace_id, NEW.bound_asset_model_id)
                AND (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (declaration.asset_model_namespace_id, declaration.asset_model_id))
    ) THEN
        IF NEW.value_kind_id = 'asset_model' THEN
            RAISE EXCEPTION 'Model does not descend from declared ancestor' USING ERRCODE = 'check_violation';
        END IF;
        RAISE EXCEPTION 'Asset model does not satisfy its declaration' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_value_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_value_model() FROM PUBLIC;
-- Rejects an asset or a model outside the declared model.
CREATE TRIGGER values_model AFTER INSERT ON public.values
    FOR EACH ROW WHEN (NEW.bound_asset_model_id IS NOT NULL) EXECUTE FUNCTION guard_value_model();

-- Refuses a property that neither the model nor a model above it declares.
CREATE FUNCTION guard_model_property_declaration() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.asset_model_ancestors ancestry
        WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (NEW.asset_model_namespace_id, NEW.asset_model_id)
          AND (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (NEW.declaration_model_namespace_id, NEW.declaration_model_id)
    ) THEN
        RAISE EXCEPTION 'Model property is not declared for this model' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_model_property_declaration() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_model_property_declaration() FROM PUBLIC;
-- Rejects a value of a property declared for another line of models.
CREATE TRIGGER model_property_values_declared AFTER INSERT ON model_property_values
    FOR EACH ROW WHEN ((NEW.asset_model_namespace_id, NEW.asset_model_id) IS DISTINCT FROM (NEW.declaration_model_namespace_id, NEW.declaration_model_id))
    EXECUTE FUNCTION guard_model_property_declaration();

-- Refuses a property that the models of the asset do not declare for their assets.
CREATE FUNCTION guard_asset_property_declaration() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.assets asset
        JOIN public.asset_model_ancestors ancestry ON (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (asset.model_namespace_id, asset.model_id)
        JOIN public.model_property_declarations property ON (property.model_namespace_id, property.model_id) = (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id)
        WHERE (asset.namespace_id, asset.id) = (NEW.asset_namespace_id, NEW.asset_id)
          AND (property.model_namespace_id, property.model_id) = (NEW.declaration_model_namespace_id, NEW.declaration_model_id)
          AND (property.namespace_id, property.id) = (NEW.declaration_namespace_id, NEW.declaration_id)
          AND property.applies_to_assets
    ) THEN
        RAISE EXCEPTION 'Asset property is not declared for this model' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_asset_property_declaration() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_asset_property_declaration() FROM PUBLIC;
GRANT SELECT ON model_property_declarations TO aps_writer;
-- Rejects a value of a property the asset does not carry.
CREATE TRIGGER asset_property_values_declared AFTER INSERT ON asset_property_values
    FOR EACH ROW EXECUTE FUNCTION guard_asset_property_declaration();

-- Locks a model, so a change of its properties and the first use of the model run one after the other.
CREATE FUNCTION lock_asset_model(locked_model_namespace_id UUID, locked_model_id UUID) RETURNS VOID LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM model.id FROM public.asset_models model WHERE (model.namespace_id, model.id) = (locked_model_namespace_id, locked_model_id) FOR NO KEY UPDATE;
END;
$$;
ALTER FUNCTION lock_asset_model(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_asset_model(UUID, UUID) FROM PUBLIC;

-- Refuses a changed property value of a model in use. A model that is gone is being removed by a cascade and passes.
CREATE FUNCTION require_unused_asset_model(model_namespace_id UUID, model_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_asset_model(model_namespace_id, model_id);
    IF EXISTS (SELECT 1 FROM public.asset_models model WHERE (model.namespace_id, model.id) = (model_namespace_id, model_id) AND model.properties_frozen) THEN
        RAISE EXCEPTION 'Model property is in use' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_unused_asset_model(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_unused_asset_model(UUID, UUID) FROM PUBLIC;

-- Keeps a model in use from getting a further property value.
CREATE FUNCTION guard_model_property_freeze() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_unused_asset_model(NEW.asset_model_namespace_id, NEW.asset_model_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_model_property_freeze() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_model_property_freeze() FROM PUBLIC;
-- Rejects a further property value of a model in use.
CREATE TRIGGER model_property_values_freeze AFTER INSERT ON model_property_values
    FOR EACH ROW EXECUTE FUNCTION guard_model_property_freeze();

-- Keeps the property values of a model in use from being deleted.
CREATE FUNCTION guard_model_value_deletion() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_unused_asset_model(OLD.resource_namespace_id, OLD.resource_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_model_value_deletion() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_model_value_deletion() FROM PUBLIC;
-- Rejects deleting a property value of a model in use.
CREATE TRIGGER values_model_guard AFTER DELETE ON public.values
    FOR EACH ROW WHEN (OLD.table_name_id = 'model_property_values'::public.table_kind) EXECUTE FUNCTION guard_model_value_deletion();

-- Keeps the fixed values of a template that is not a draft from being deleted.
CREATE FUNCTION guard_template_value_deletion() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_draft_procedure_template(OLD.resource_namespace_id, OLD.resource_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_template_value_deletion() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_template_value_deletion() FROM PUBLIC;
-- Rejects deleting a fixed value of a template that is not a draft.
CREATE TRIGGER values_template_guard AFTER DELETE ON public.values
    FOR EACH ROW WHEN (OLD.table_name_id IN ('procedure_template_argument_values'::public.table_kind, 'procedure_template_origin_condition_values'::public.table_kind,
        'procedure_template_constraint_argument_values'::public.table_kind)) EXECUTE FUNCTION guard_template_value_deletion();

-- Marks a model and the models above it, whose property values it inherits, as in use.
CREATE FUNCTION use_asset_model(used_model_namespace_id UUID, used_model_id UUID) RETURNS VOID LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    WITH used AS (
        SELECT model.namespace_id, model.id FROM public.asset_models model
        WHERE NOT model.properties_frozen AND (model.namespace_id, model.id) IN (
            SELECT ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id FROM public.asset_model_ancestors ancestry
            WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (used_model_namespace_id, used_model_id))
        ORDER BY model.namespace_id, model.id FOR NO KEY UPDATE
    )
    UPDATE public.asset_models model SET properties_frozen = TRUE FROM used
        WHERE (model.namespace_id, model.id) = (used.namespace_id, used.id);
END;
$$;
ALTER FUNCTION use_asset_model(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_asset_model(UUID, UUID) FROM PUBLIC;

-- Marks the model a run binds as in use.
CREATE FUNCTION use_value_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_asset_model(NEW.bound_asset_model_namespace_id, NEW.bound_asset_model_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION use_value_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_value_model() FROM PUBLIC;
-- Freezes the properties of a model a run binds.
CREATE TRIGGER values_use_model AFTER INSERT ON public.values
    FOR EACH ROW WHEN (NEW.table_name_id = 'procedure_values'::public.table_kind AND NEW.bound_asset_model_id IS NOT NULL) EXECUTE FUNCTION use_value_model();

-- Marks the model of an asset in a collection of a run as in use.
CREATE FUNCTION use_collection_element_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_asset_model(asset.model_namespace_id, asset.model_id)
        FROM public.assets asset
        JOIN public.values collection ON (collection.resource_namespace_id, collection.resource_id, collection.namespace_id, collection.id)
            = (NEW.collection_resource_namespace_id, NEW.collection_resource_id, NEW.collection_namespace_id, NEW.collection_id)
        WHERE (asset.namespace_id, asset.id) = (NEW.asset_namespace_id, NEW.asset_id) AND collection.table_name_id = 'procedure_values'::public.table_kind;
    RETURN NULL;
END;
$$;
ALTER FUNCTION use_collection_element_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_collection_element_model() FROM PUBLIC;
-- Freezes the properties of the model of an asset a run holds in a collection.
CREATE TRIGGER asset_collection_elements_use_model AFTER INSERT ON asset_collection_elements
    FOR EACH ROW EXECUTE FUNCTION use_collection_element_model();

-- Marks the model bound to a slot of a run as in use.
CREATE FUNCTION use_slot_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_asset_model(NEW.asset_model_namespace_id, NEW.asset_model_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION use_slot_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_slot_model() FROM PUBLIC;
-- Freezes the properties of a model bound to a slot.
CREATE TRIGGER procedure_assets_use_model AFTER INSERT ON procedure_assets
    FOR EACH ROW EXECUTE FUNCTION use_slot_model();
-- Freezes the properties of a model that replaces the one bound to a slot.
CREATE TRIGGER procedure_assets_use_replaced_model AFTER UPDATE OF asset_model_namespace_id, asset_model_id ON procedure_assets
    FOR EACH ROW WHEN ((OLD.asset_model_namespace_id, OLD.asset_model_id) IS DISTINCT FROM (NEW.asset_model_namespace_id, NEW.asset_model_id)) EXECUTE FUNCTION use_slot_model();

-- Marks every model a published template names as in use.
CREATE FUNCTION use_template_models() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_asset_model(named.model_namespace_id, named.model_id) FROM (
        SELECT declaration.asset_model_namespace_id AS model_namespace_id, declaration.asset_model_id AS model_id FROM public.value_declarations declaration
        WHERE (declaration.owner_namespace_id, declaration.owner_id) = (NEW.namespace_id, NEW.id) AND declaration.asset_model_id IS NOT NULL
        UNION SELECT stored.bound_asset_model_namespace_id, stored.bound_asset_model_id FROM public.values stored
        WHERE (stored.resource_namespace_id, stored.resource_id) = (NEW.namespace_id, NEW.id) AND stored.bound_asset_model_id IS NOT NULL
        UNION SELECT slot.asset_model_namespace_id, slot.asset_model_id FROM public.procedure_template_slots slot
        WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (NEW.namespace_id, NEW.id)
    ) named;
    RETURN NULL;
END;
$$;
ALTER FUNCTION use_template_models() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_template_models() FROM PUBLIC;
-- Freezes the properties of the models a template names once it is published.
CREATE TRIGGER procedure_templates_use_models AFTER UPDATE OF state_id ON procedure_templates
    FOR EACH ROW WHEN (OLD.state_id = 'draft' AND NEW.state_id = 'published') EXECUTE FUNCTION use_template_models();

CREATE TABLE clock_tolerances (
    id BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),
    tolerance DOUBLE PRECISION NOT NULL CHECK (tolerance >= 0 AND tolerance < 'Infinity'::DOUBLE PRECISION)
);
COMMENT ON TABLE clock_tolerances IS 'How far past the clock of the server an instant recorded by a device may lie, in one row that no client reads.';
COMMENT ON COLUMN clock_tolerances.id IS 'Always true, so that the table holds one row.';
COMMENT ON COLUMN clock_tolerances.tolerance IS 'Longest accepted advance over the clock of the server, in seconds.';
INSERT INTO clock_tolerances (tolerance) VALUES (300);
ALTER TABLE clock_tolerances ENABLE ROW LEVEL SECURITY;
ALTER TABLE clock_tolerances FORCE ROW LEVEL SECURITY;
REVOKE ALL ON clock_tolerances FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON clock_tolerances TO aps_writer;

-- Refuses an instant further past the clock of the server than the tolerance.
CREATE FUNCTION guard_value_clock() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.clock_tolerances bound WHERE NEW.instant_value <= now() + make_interval(secs => bound.tolerance)) THEN
        RAISE EXCEPTION 'Instant exceeds clock tolerance' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_value_clock() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_value_clock() FROM PUBLIC;
-- Rejects a clock-checked instant past the tolerance of the server.
CREATE TRIGGER values_instant_clock BEFORE INSERT OR UPDATE OF instant_value ON public.values
    FOR EACH ROW WHEN (NEW.clock_checked AND NEW.instant_value IS NOT NULL) EXECUTE FUNCTION guard_value_clock();

-- Refuses a `now` read further past the clock of the server than the tolerance.
CREATE FUNCTION guard_input_clock() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.clock_tolerances bound WHERE NEW.now_instant <= now() + make_interval(secs => bound.tolerance)) THEN
        RAISE EXCEPTION 'Instant exceeds clock tolerance' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_input_clock() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_input_clock() FROM PUBLIC;
-- Rejects the `now` of a decision past the tolerance of the server.
CREATE TRIGGER procedure_decision_inputs_clock BEFORE INSERT ON procedure_decision_inputs
    FOR EACH ROW WHEN (NEW.now_instant IS NOT NULL) EXECUTE FUNCTION guard_input_clock();
-- Rejects the `now` of an evaluation past the tolerance of the server.
CREATE TRIGGER procedure_decision_evaluation_inputs_clock BEFORE INSERT ON procedure_decision_evaluation_inputs
    FOR EACH ROW WHEN (NEW.now_instant IS NOT NULL) EXECUTE FUNCTION guard_input_clock();

CREATE TABLE json_nesting_bounds (
    id BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),
    nesting_bound BIGINT NOT NULL CHECK (nesting_bound > 0)
);
COMMENT ON TABLE json_nesting_bounds IS 'How deep a JSON value may nest, the depth SQLite reads, in one row that no client reads.';
COMMENT ON COLUMN json_nesting_bounds.id IS 'Always true, so that the table holds one row.';
COMMENT ON COLUMN json_nesting_bounds.nesting_bound IS 'Greatest number of arrays and objects open at once.';
INSERT INTO json_nesting_bounds (nesting_bound) VALUES (1000);
ALTER TABLE json_nesting_bounds ENABLE ROW LEVEL SECURITY;
ALTER TABLE json_nesting_bounds FORCE ROW LEVEL SECURITY;
REVOKE ALL ON json_nesting_bounds FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON json_nesting_bounds TO aps_writer;

-- Refuses a JSON text that nests deeper than a replica reads. Brackets inside its strings do not count.
CREATE FUNCTION guard_value_json_nesting() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    deepest BIGINT;
BEGIN
    SELECT max(open_brackets.depth) INTO deepest FROM (
        SELECT sum(CASE WHEN bracket.symbol IN ('[', '{') THEN 1 ELSE -1 END) OVER (ORDER BY bracket.place) AS depth
        FROM string_to_table(regexp_replace(regexp_replace(NEW.text_value, '"(\\.|[^"\\])*"', '', 'g'), '[^][{}]', '', 'g'), NULL)
            WITH ORDINALITY bracket (symbol, place)
    ) open_brackets;
    IF NOT EXISTS (SELECT 1 FROM public.json_nesting_bounds bound WHERE coalesce(deepest, 0) <= bound.nesting_bound) THEN
        RAISE EXCEPTION 'JSON value exceeds nesting bound' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_value_json_nesting() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_value_json_nesting() FROM PUBLIC;
-- Rejects a JSON value nested deeper than a replica reads.
CREATE TRIGGER values_json_nesting BEFORE INSERT OR UPDATE OF text_value ON public.values
    FOR EACH ROW WHEN (NEW.value_kind_id = 'json') EXECUTE FUNCTION guard_value_json_nesting();

-- Refuses a value still stored when the transaction ends without its owner row in the table it names.
CREATE FUNCTION check_value_owner_row() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.values stored
        WHERE (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
    ) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values owner_row
        WHERE NEW.table_name_id = 'procedure_values'::public.table_kind
          AND (owner_row.procedure_namespace_id, owner_row.procedure_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
        UNION ALL
        SELECT 1 FROM public.model_property_values owner_row
        WHERE NEW.table_name_id = 'model_property_values'::public.table_kind
          AND (owner_row.asset_model_namespace_id, owner_row.asset_model_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
        UNION ALL
        SELECT 1 FROM public.asset_property_values owner_row
        WHERE NEW.table_name_id = 'asset_property_values'::public.table_kind
          AND (owner_row.asset_namespace_id, owner_row.asset_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
        UNION ALL
        SELECT 1 FROM public.procedure_template_argument_values owner_row
        WHERE NEW.table_name_id = 'procedure_template_argument_values'::public.table_kind
          AND (owner_row.parent_template_namespace_id, owner_row.parent_template_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
        UNION ALL
        SELECT 1 FROM public.procedure_template_origin_condition_values owner_row
        WHERE NEW.table_name_id = 'procedure_template_origin_condition_values'::public.table_kind
          AND (owner_row.procedure_template_namespace_id, owner_row.procedure_template_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
        UNION ALL
        SELECT 1 FROM public.procedure_template_constraint_argument_values owner_row
        WHERE NEW.table_name_id = 'procedure_template_constraint_argument_values'::public.table_kind
          AND (owner_row.procedure_template_namespace_id, owner_row.procedure_template_id, owner_row.namespace_id, owner_row.id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
    ) THEN
        RAISE EXCEPTION 'Value requires its owner row' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_value_owner_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_value_owner_row() FROM PUBLIC;
GRANT SELECT ON procedure_values, model_property_values, asset_property_values, procedure_template_origin_condition_values,
    procedure_template_constraint_argument_values TO aps_writer;
-- Rejects a value left without its owner row.
CREATE CONSTRAINT TRIGGER values_owner_row AFTER INSERT ON public.values
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_value_owner_row();

-- Refuses any change to a recorded value, which a correction replaces with a new version.
CREATE FUNCTION refuse_recorded_value_change() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    RAISE EXCEPTION 'Recorded values require a new version' USING ERRCODE = 'check_violation';
END;
$$;
ALTER FUNCTION refuse_recorded_value_change() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION refuse_recorded_value_change() FROM PUBLIC;
-- Rejects a changed value of a run or of an asset. The asset a value names has its own rule.
CREATE TRIGGER values_recorded BEFORE UPDATE OF namespace_id, id, organization_namespace_id, organization_id, resource_namespace_id, resource_id, owner_kind,
    table_name_id, declaration_namespace_id, declaration_id, declaration_owner_namespace_id, declaration_owner_id, value_kind_id, storage_id, float_value,
    integer_value, boolean_value, text_value, instant_value, point_value, uuid_value, bound_asset_model_namespace_id, bound_asset_model_id, role_id,
    maximum_length, clock_checked ON public.values
    FOR EACH ROW WHEN (OLD.table_name_id IN ('procedure_values', 'asset_property_values')
        AND ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.organization_namespace_id, OLD.organization_id) IS DISTINCT FROM (NEW.organization_namespace_id, NEW.organization_id)
        OR (OLD.resource_namespace_id, OLD.resource_id) IS DISTINCT FROM (NEW.resource_namespace_id, NEW.resource_id)
        OR OLD.owner_kind IS DISTINCT FROM NEW.owner_kind
        OR OLD.table_name_id IS DISTINCT FROM NEW.table_name_id
        OR (OLD.declaration_namespace_id, OLD.declaration_id) IS DISTINCT FROM (NEW.declaration_namespace_id, NEW.declaration_id)
        OR (OLD.declaration_owner_namespace_id, OLD.declaration_owner_id) IS DISTINCT FROM (NEW.declaration_owner_namespace_id, NEW.declaration_owner_id)
        OR OLD.value_kind_id IS DISTINCT FROM NEW.value_kind_id
        OR OLD.storage_id IS DISTINCT FROM NEW.storage_id
        OR OLD.float_value IS DISTINCT FROM NEW.float_value
        OR OLD.integer_value IS DISTINCT FROM NEW.integer_value
        OR OLD.boolean_value IS DISTINCT FROM NEW.boolean_value
        OR OLD.text_value IS DISTINCT FROM NEW.text_value
        OR OLD.instant_value IS DISTINCT FROM NEW.instant_value
        OR OLD.point_value IS DISTINCT FROM NEW.point_value
        OR OLD.uuid_value IS DISTINCT FROM NEW.uuid_value
        OR (OLD.bound_asset_model_namespace_id, OLD.bound_asset_model_id) IS DISTINCT FROM (NEW.bound_asset_model_namespace_id, NEW.bound_asset_model_id)
        OR OLD.role_id IS DISTINCT FROM NEW.role_id
        OR OLD.maximum_length IS DISTINCT FROM NEW.maximum_length
        OR OLD.clock_checked IS DISTINCT FROM NEW.clock_checked)) EXECUTE FUNCTION refuse_recorded_value_change();
-- Rejects a changed owner row of a value of a run.
CREATE TRIGGER procedure_values_recorded BEFORE UPDATE OF namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id, procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id, iteration, version, recorded_by_id, recorded_by_installation_namespace_id, recorded_by_installation_id, recorded_at ON procedure_values
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.organization_namespace_id, OLD.organization_id) IS DISTINCT FROM (NEW.organization_namespace_id, NEW.organization_id)
        OR (OLD.procedure_namespace_id, OLD.procedure_id) IS DISTINCT FROM (NEW.procedure_namespace_id, NEW.procedure_id)
        OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
        OR (OLD.variable_namespace_id, OLD.variable_id) IS DISTINCT FROM (NEW.variable_namespace_id, NEW.variable_id)
        OR OLD.iteration IS DISTINCT FROM NEW.iteration
        OR OLD.version IS DISTINCT FROM NEW.version
        OR OLD.recorded_by_id IS DISTINCT FROM NEW.recorded_by_id
        OR (OLD.recorded_by_installation_namespace_id, OLD.recorded_by_installation_id) IS DISTINCT FROM (NEW.recorded_by_installation_namespace_id, NEW.recorded_by_installation_id)
        OR OLD.recorded_at IS DISTINCT FROM NEW.recorded_at) EXECUTE FUNCTION refuse_recorded_value_change();
-- Rejects a changed owner row of a value of an asset.
CREATE TRIGGER asset_property_values_recorded BEFORE UPDATE OF namespace_id, id, organization_namespace_id, organization_id, asset_namespace_id, asset_id, declaration_namespace_id, declaration_id, declaration_model_namespace_id, declaration_model_id, holds_from, version, writing_procedure_namespace_id, writing_procedure_id, writing_procedure_template_namespace_id, writing_procedure_template_id, writing_variable_namespace_id, writing_variable_id ON asset_property_values
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.organization_namespace_id, OLD.organization_id) IS DISTINCT FROM (NEW.organization_namespace_id, NEW.organization_id)
        OR (OLD.asset_namespace_id, OLD.asset_id) IS DISTINCT FROM (NEW.asset_namespace_id, NEW.asset_id)
        OR (OLD.declaration_namespace_id, OLD.declaration_id) IS DISTINCT FROM (NEW.declaration_namespace_id, NEW.declaration_id)
        OR (OLD.declaration_model_namespace_id, OLD.declaration_model_id) IS DISTINCT FROM (NEW.declaration_model_namespace_id, NEW.declaration_model_id)
        OR OLD.holds_from IS DISTINCT FROM NEW.holds_from
        OR OLD.version IS DISTINCT FROM NEW.version
        OR (OLD.writing_procedure_namespace_id, OLD.writing_procedure_id) IS DISTINCT FROM (NEW.writing_procedure_namespace_id, NEW.writing_procedure_id)
        OR (OLD.writing_procedure_template_namespace_id, OLD.writing_procedure_template_id) IS DISTINCT FROM (NEW.writing_procedure_template_namespace_id, NEW.writing_procedure_template_id)
        OR (OLD.writing_variable_namespace_id, OLD.writing_variable_id) IS DISTINCT FROM (NEW.writing_variable_namespace_id, NEW.writing_variable_id)) EXECUTE FUNCTION refuse_recorded_value_change();
ALTER TABLE asset_value_inheritances ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_value_inheritances FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_value_corrections ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_value_corrections FORCE ROW LEVEL SECURITY;
ALTER TABLE value_deviations ENABLE ROW LEVEL SECURITY;
ALTER TABLE value_deviations FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_load_samples ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_load_samples FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_decisions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_branch_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_branch_decisions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_loop_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_loop_decisions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_failure_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_failure_decisions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_skip_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_skip_decisions FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_inputs ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_inputs FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_evaluations ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_evaluations FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_evaluation_inputs ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_decision_evaluation_inputs FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_step_stops ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_step_stops FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_step_stop_samples ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_step_stop_samples FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_stop_reversals ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_stop_reversals FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_bound_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_bound_values FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_origin_deviations ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_origin_deviations FORCE ROW LEVEL SECURITY;
ALTER TABLE procedure_origin_flags ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_origin_flags FORCE ROW LEVEL SECURITY;
REVOKE ALL ON public.values, asset_collection_elements, procedure_values, model_property_values, asset_property_values, procedure_template_argument_values,
    procedure_template_origin_condition_values, procedure_template_constraint_argument_values, asset_value_inheritances, procedure_value_corrections,
    value_deviations, procedure_load_samples, procedure_decisions, procedure_branch_decisions, procedure_loop_decisions, procedure_failure_decisions,
    procedure_skip_decisions, procedure_decision_inputs, procedure_decision_evaluations, procedure_decision_evaluation_inputs, procedure_step_stops,
    procedure_step_stop_samples, procedure_stop_reversals, procedure_bound_values, procedure_origin_deviations, procedure_origin_flags
    FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor,
        abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;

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
REVOKE ALL ON procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, UPDATE (id, status_id, ended_at) ON procedures TO aps_writer;
REVOKE ALL ON procedure_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_parameter_values FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_decisions, procedure_loop_decisions FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON procedure_branch_decisions FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON procedure_assets, procedure_parameter_values, procedure_decisions, procedure_loop_decisions, procedure_branch_decisions, procedure_failure_decisions, procedure_skip_decisions, public.values, procedure_values, procedure_load_samples, asset_collection_elements,
    memberships TO aps_writer;
ALTER FUNCTION lock_procedure(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_procedure(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Lists a step with every step it follows through edges.
CREATE FUNCTION upstream_steps(checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID) RETURNS TABLE (step_namespace_id UUID, step_id UUID)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE upstream (namespace_id, id) AS (
        SELECT checked_step_namespace_id, checked_step_id
        UNION
        SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id
        FROM public.procedure_template_step_edges edge
        JOIN upstream ON (edge.successor_step_namespace_id, edge.successor_step_id) = (upstream.namespace_id, upstream.id)
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (checked_template_namespace_id, checked_template_id)
    )
    SELECT upstream.namespace_id, upstream.id FROM upstream
$$;
ALTER FUNCTION upstream_steps(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION upstream_steps(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Lists the parent bindings or collection members a step takes.
CREATE FUNCTION step_flow_samples(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID)
RETURNS TABLE (namespace_id UUID, id UUID, asset_namespace_id UUID, asset_id UUID)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT binding.namespace_id, binding.id, binding.asset_namespace_id, binding.asset_id
    FROM public.procedure_template_steps step
    JOIN public.procedure_assets binding ON (binding.procedure_template_namespace_id, binding.procedure_template_id, binding.slot_namespace_id, binding.slot_id)
        = (step.parent_template_namespace_id, step.parent_template_id, step.flow_slot_namespace_id, step.flow_slot_id)
    WHERE (step.parent_template_namespace_id, step.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id)
      AND (binding.procedure_namespace_id, binding.procedure_id) = (checked_parent_namespace_id, checked_parent_id)
    UNION ALL
    SELECT element.asset_namespace_id, element.asset_id, element.asset_namespace_id, element.asset_id
    FROM public.procedure_template_steps step
    JOIN LATERAL (
        SELECT recorded.namespace_id, recorded.id FROM public.procedure_values recorded
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.variable_namespace_id, recorded.variable_id)
            = (checked_parent_namespace_id, checked_parent_id, step.parent_template_namespace_id, step.parent_template_id, step.for_each_variable_namespace_id, step.for_each_variable_id)
        ORDER BY recorded.version DESC LIMIT 1
    ) collection ON TRUE
    JOIN public.asset_collection_elements element ON (element.collection_resource_namespace_id, element.collection_resource_id, element.collection_namespace_id, element.collection_id)
        = (checked_parent_namespace_id, checked_parent_id, collection.namespace_id, collection.id)
    WHERE (step.parent_template_namespace_id, step.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id)
$$;
ALTER FUNCTION step_flow_samples(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION step_flow_samples(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Lists the parent bindings or collection samples a run takes at each iteration.
CREATE FUNCTION run_flow_samples(checked_run_namespace_id UUID, checked_run_id UUID)
RETURNS TABLE (namespace_id UUID, id UUID, asset_namespace_id UUID, asset_id UUID, iteration BIGINT)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT parent.namespace_id, parent.id, parent.asset_namespace_id, parent.asset_id, run.iteration
    FROM public.procedures run
    JOIN public.procedure_assets child
      ON (child.procedure_namespace_id, child.procedure_id, child.organization_namespace_id, child.organization_id)
       = (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id)
    JOIN public.procedure_assets parent
      ON (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id)
       = (child.parent_procedure_asset_namespace_id, child.parent_procedure_asset_id, run.organization_namespace_id, run.organization_id)
    WHERE (run.namespace_id, run.id) = (checked_run_namespace_id, checked_run_id)
      AND child.parent_procedure_asset_namespace_id IS NOT NULL
      AND EXISTS (
          SELECT 1 FROM public.procedure_template_steps step
          WHERE (step.parent_template_namespace_id, step.parent_template_id) = (run.parent_template_namespace_id, run.parent_template_id) AND (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
            AND (step.flow_slot_namespace_id, step.flow_slot_id) = (parent.slot_namespace_id, parent.slot_id))
    UNION ALL
    SELECT run.for_each_asset_namespace_id, run.for_each_asset_id, run.for_each_asset_namespace_id, run.for_each_asset_id, run.iteration
    FROM public.procedures run
    WHERE (run.namespace_id, run.id) = (checked_run_namespace_id, checked_run_id) AND run.for_each_asset_id IS NOT NULL
    UNION ALL
    SELECT sample.asset_namespace_id, sample.asset_id, sample.asset_namespace_id, sample.asset_id, sample.iteration
    FROM public.procedure_load_samples sample
    WHERE (sample.load_resource_namespace_id, sample.load_resource_id) = (checked_run_namespace_id, checked_run_id)
$$;
ALTER FUNCTION run_flow_samples(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION run_flow_samples(UUID, UUID) FROM PUBLIC;

-- Whether the parent's binding failed at the step or at a step the step
-- follows, by a `failed` outcome or by a failed run binding it.
CREATE FUNCTION binding_failed_through(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
        WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.parent_template_namespace_id, outcome.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (SELECT sample.asset_namespace_id, sample.asset_id FROM public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id) sample WHERE (sample.namespace_id, sample.id) = (checked_flowing_namespace_id, checked_flowing_id))
          AND loop_decision.outcome_id = 'failed'
          AND (outcome.step_namespace_id, outcome.step_id) IN (SELECT * FROM public.upstream_steps(checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id))
    ) OR EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_failure_decisions failure USING (namespace_id, id)
        JOIN public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id) sample
          ON (sample.asset_namespace_id, sample.asset_id) = (decision.for_each_asset_namespace_id, decision.for_each_asset_id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND (sample.namespace_id, sample.id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (decision.step_namespace_id, decision.step_id) IN (SELECT * FROM public.upstream_steps(checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id))
          AND failure.failed AND NOT EXISTS (
              SELECT 1 FROM public.procedure_decisions later
              WHERE (later.parent_procedure_namespace_id, later.parent_procedure_id, later.step_namespace_id, later.step_id, later.iteration,
                  later.for_each_asset_namespace_id, later.for_each_asset_id, later.decision_kind_id)
                = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.iteration,
                  decision.for_each_asset_namespace_id, decision.for_each_asset_id, decision.decision_kind_id)
                AND later.attempt > decision.attempt)
    ) OR EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN LATERAL public.run_flow_samples(run.namespace_id, run.id) flowing ON TRUE
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.parent_template_namespace_id, run.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND run.status_id = 'failed'
          AND (flowing.namespace_id, flowing.id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (run.step_namespace_id, run.step_id) IN (SELECT * FROM public.upstream_steps(checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id))
    )
$$;
ALTER FUNCTION binding_failed_through(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION binding_failed_through(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether the step closed for the parent's binding: decided `done`, skipped,
-- or completed by a run of a step that does not repeat.
CREATE FUNCTION binding_closed_at(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
        WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.parent_template_namespace_id, outcome.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND (outcome.step_namespace_id, outcome.step_id) = (checked_step_namespace_id, checked_step_id)
          AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (SELECT sample.asset_namespace_id, sample.asset_id FROM public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id) sample WHERE (sample.namespace_id, sample.id) = (checked_flowing_namespace_id, checked_flowing_id))
          AND loop_decision.outcome_id = 'done'
    ) OR EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_skip_decisions skipped USING (namespace_id, id)
        JOIN public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id) sample
          ON (sample.asset_namespace_id, sample.asset_id) = (decision.for_each_asset_namespace_id, decision.for_each_asset_id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id)
            = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id)
          AND (sample.namespace_id, sample.id) = (checked_flowing_namespace_id, checked_flowing_id)
    ) OR EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN LATERAL public.run_flow_samples(run.namespace_id, run.id) flowing ON TRUE
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (run.parent_template_namespace_id, run.parent_template_id) AND (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.parent_template_namespace_id, run.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND (run.step_namespace_id, run.step_id) = (checked_step_namespace_id, checked_step_id)
          AND (flowing.namespace_id, flowing.id) = (checked_flowing_namespace_id, checked_flowing_id)
          AND (run.status_id = 'skipped' OR (run.status_id = 'completed' AND NOT step.repeated))
    )
$$;
ALTER FUNCTION binding_closed_at(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION binding_closed_at(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Rejects closing a procedure while a child is planned, or in progress at a
-- blocking step. A run of a non-blocking step in progress outlives it.
CREATE FUNCTION require_no_open_children(procedure_namespace_id UUID, procedure_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures child
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (child.parent_template_namespace_id, child.parent_template_id) AND (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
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
    JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (run.parent_template_namespace_id, run.parent_template_id) AND (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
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
    open_step_id UUID;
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
            SELECT * INTO run_step FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id) AND (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
            IF NEW.iteration > 1 AND NOT run_step.repeated THEN
                RAISE EXCEPTION 'procedure % runs iteration % of step %, which is not repeated', NEW.id, NEW.iteration, NEW.step_id
                    USING ERRCODE = 'check_violation';
            END IF;
            IF run_step.flow_slot_id IS NULL AND run_step.for_each_variable_id IS NULL THEN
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
                    PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.parent_template_namespace_id, NEW.parent_template_id, NEW.step_namespace_id, NEW.step_id);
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

    -- The update holds the row, and the rules below count rows a snapshot older than that lock misses.
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.namespace_id, NEW.id);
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
            SELECT * INTO run_step FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id) AND (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
            IF run_step.flow_slot_id IS NULL AND run_step.for_each_variable_id IS NULL THEN
                PERFORM public.require_predecessors_closed(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.parent_template_namespace_id, NEW.parent_template_id, NEW.step_namespace_id, NEW.step_id);
            ELSIF run_step.for_each_variable_id IS NULL THEN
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
        SELECT step.id INTO open_step_id
        FROM public.procedure_template_steps step
        JOIN public.sample_step_outcomes sample ON (sample.step_namespace_id, sample.step_id) = (step.namespace_id, step.id)
        WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND NOT step.optional AND step.blocking AND NOT sample.lost AND NOT sample.closed
          AND NOT EXISTS (SELECT 1 FROM public.procedure_template_failure_steps answer
              WHERE (answer.failure_step_namespace_id, answer.failure_step_id) = (step.namespace_id, step.id))
          AND (sample.parent_procedure_namespace_id, sample.parent_procedure_id) = (NEW.namespace_id, NEW.id)
        ORDER BY step.position LIMIT 1;
        IF open_step_id IS NOT NULL THEN
            RAISE EXCEPTION 'procedure % completes with a sample still open at step %', NEW.id, open_step_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
              AND NOT step.optional AND step.blocking AND step.for_each_variable_id IS NULL
              AND NOT public.step_closed(NEW.namespace_id, NEW.id, NEW.procedure_template_namespace_id, NEW.procedure_template_id, step.namespace_id, step.id)
        ) THEN
            RAISE EXCEPTION 'procedure % completes with a required step neither completed nor skipped', NEW.id
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1 FROM public.procedure_assets parent_binding
            WHERE (parent_binding.procedure_namespace_id, parent_binding.procedure_id, parent_binding.organization_namespace_id, parent_binding.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id)
              AND parent_binding.slot_role_id IN ('produced', 'consumed', 'intermediate')
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
                  WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.organization_namespace_id, outcome.organization_id) = (NEW.namespace_id, NEW.id, NEW.organization_namespace_id, NEW.organization_id)
                    AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (parent_binding.asset_namespace_id, parent_binding.asset_id)
                    AND loop_decision.outcome_id = 'failed'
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
                          AND (child_binding.procedure_template_namespace_id, child_binding.procedure_template_id, child_binding.slot_namespace_id, child_binding.slot_id)
                            = (fulfillment.child_template_namespace_id, fulfillment.child_template_id, fulfillment.child_slot_namespace_id, fulfillment.child_slot_id)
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
-- Refuses the first value of a variable once its run closed, unless the variable is `fillable_after_close`. A correction is a later version and stays open.
CREATE FUNCTION guard_procedure_value_frame() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id)
              = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.organization_namespace_id, NEW.organization_id)
          AND run.status_id IN ('completed', 'aborted', 'skipped', 'failed')
    ) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_template_variables variable
        WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND (variable.namespace_id, variable.id) = (NEW.variable_namespace_id, NEW.variable_id)
          AND variable.fillable_after_close
    ) THEN
        RAISE EXCEPTION 'Closed frame does not accept this variable' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_value_frame() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_value_frame() FROM PUBLIC;
-- Rejects a first value written to a closed run.
CREATE TRIGGER procedure_values_frame AFTER INSERT ON procedure_values
    FOR EACH ROW WHEN (NEW.version = 1) EXECUTE FUNCTION guard_procedure_value_frame();
-- The values a run recorded itself, those it wrote as a property of an asset included.
CREATE VIEW frame_values_depth_0 (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, value_namespace_id, value_id, value_resource_namespace_id, value_resource_id, version, source_procedure_namespace_id, source_procedure_id,
    status_id, aborted, sample_asset_namespace_id, sample_asset_id, iteration, shared_load_namespace_id, shared_load_id, shared_load_resource_namespace_id, shared_load_resource_id) WITH (security_invoker = true) AS
SELECT recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id,
    recorded.namespace_id, recorded.id, recorded.procedure_namespace_id, recorded.procedure_id, recorded.version, recorded.procedure_namespace_id, recorded.procedure_id,
    run.status_id, run.status_id = 'aborted', NULL::UUID, NULL::UUID, recorded.iteration, NULL::UUID, NULL::UUID, NULL::UUID, NULL::UUID
FROM public.procedure_values recorded
JOIN public.procedures run ON (run.namespace_id, run.id) = (recorded.procedure_namespace_id, recorded.procedure_id)
UNION ALL
SELECT written.writing_procedure_namespace_id, written.writing_procedure_id, written.writing_variable_namespace_id, written.writing_variable_id,
    written.namespace_id, written.id, written.asset_namespace_id, written.asset_id, written.version, written.writing_procedure_namespace_id, written.writing_procedure_id,
    run.status_id, run.status_id = 'aborted', NULL::UUID, NULL::UUID, NULL::BIGINT, NULL::UUID, NULL::UUID, NULL::UUID, NULL::UUID
FROM public.asset_property_values written
JOIN public.procedures run ON (run.namespace_id, run.id) = (written.writing_procedure_namespace_id, written.writing_procedure_id)
WHERE written.writing_procedure_namespace_id IS NOT NULL
UNION ALL
SELECT bound.procedure_namespace_id, bound.procedure_id, bound.variable_namespace_id, bound.variable_id,
    source.namespace_id, source.id, source.procedure_namespace_id, source.procedure_id, source.version, source.procedure_namespace_id, source.procedure_id,
    'completed', FALSE, NULL::UUID, NULL::UUID, NULL::BIGINT, NULL::UUID, NULL::UUID, NULL::UUID, NULL::UUID
FROM public.procedure_bound_values bound
JOIN public.procedure_values source ON (source.procedure_namespace_id, source.procedure_id, source.variable_namespace_id, source.variable_id)
    = (bound.source_procedure_namespace_id, bound.source_procedure_id, bound.source_variable_namespace_id, bound.source_variable_id)
WHERE NOT EXISTS (
        SELECT 1 FROM public.procedure_bound_values later
        WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
              = (bound.procedure_namespace_id, bound.procedure_id, bound.variable_namespace_id, bound.variable_id) AND later.version > bound.version)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_pass
        WHERE (later_pass.procedure_namespace_id, later_pass.procedure_id, later_pass.variable_namespace_id, later_pass.variable_id)
              = (source.procedure_namespace_id, source.procedure_id, source.variable_namespace_id, source.variable_id) AND later_pass.iteration > source.iteration)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values own
        WHERE (own.procedure_namespace_id, own.procedure_id, own.variable_namespace_id, own.variable_id)
              = (bound.procedure_namespace_id, bound.procedure_id, bound.variable_namespace_id, bound.variable_id));
-- The values a run reads through one call.
CREATE VIEW frame_values_depth_1 (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, value_namespace_id, value_id, value_resource_namespace_id, value_resource_id, version, source_procedure_namespace_id, source_procedure_id,
    status_id, aborted, sample_asset_namespace_id, sample_asset_id, iteration, shared_load_namespace_id, shared_load_id, shared_load_resource_namespace_id, shared_load_resource_id) WITH (security_invoker = true) AS
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id,
    coalesce(recorded.namespace_id, written.namespace_id), coalesce(recorded.id, written.id),
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_namespace_id ELSE written.asset_namespace_id END,
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_id ELSE written.asset_id END,
    coalesce(recorded.version, written.version), run_1.namespace_id, run_1.id,
    run_1.status_id, run_1.status_id = 'aborted',
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_namespace_id END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_id END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.iteration END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_1.namespace_id END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_1.id END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_1.procedure_namespace_id END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_1.procedure_id END
FROM public.procedures run_1
JOIN public.procedure_template_steps step_1 ON (step_1.parent_template_namespace_id, step_1.parent_template_id, step_1.namespace_id, step_1.id)
    = (run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.step_namespace_id, run_1.step_id)
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_1
    ON run_1.for_each_asset_id IS NULL
    AND (bound_1.step_namespace_id, bound_1.step_id, bound_1.parent_template_namespace_id, bound_1.parent_template_id, bound_1.child_template_namespace_id, bound_1.child_template_id,
        bound_1.parent_variable_namespace_id, bound_1.parent_variable_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id,
        step_1.for_each_variable_namespace_id, step_1.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_1
    ON (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
     = (run_1.namespace_id, run_1.id, bound_1.child_variable_namespace_id, bound_1.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_1
        WHERE (later_load_1.procedure_namespace_id, later_load_1.procedure_id, later_load_1.variable_namespace_id, later_load_1.variable_id)
              = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
          AND later_load_1.version > load_value_1.version)
LEFT JOIN public.procedure_values recorded
    ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
     = (run_1.namespace_id, run_1.id, binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_pass
        WHERE (later_pass.procedure_namespace_id, later_pass.procedure_id, later_pass.variable_namespace_id, later_pass.variable_id)
              = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later_pass.iteration > recorded.iteration)
LEFT JOIN public.asset_property_values written
    ON (written.writing_procedure_namespace_id, written.writing_procedure_id, written.writing_variable_namespace_id, written.writing_variable_id)
     = (run_1.namespace_id, run_1.id, binding_1.child_variable_namespace_id, binding_1.child_variable_id)
WHERE recorded.id IS NOT NULL OR written.id IS NOT NULL;
-- The values a run reads through two calls.
CREATE VIEW frame_values_depth_2 (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, value_namespace_id, value_id, value_resource_namespace_id, value_resource_id, version, source_procedure_namespace_id, source_procedure_id,
    status_id, aborted, sample_asset_namespace_id, sample_asset_id, iteration, shared_load_namespace_id, shared_load_id, shared_load_resource_namespace_id, shared_load_resource_id) WITH (security_invoker = true) AS
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id,
    coalesce(recorded.namespace_id, written.namespace_id), coalesce(recorded.id, written.id),
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_namespace_id ELSE written.asset_namespace_id END,
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_id ELSE written.asset_id END,
    coalesce(recorded.version, written.version), run_2.namespace_id, run_2.id,
    run_2.status_id, run_2.status_id = 'aborted' OR run_1.status_id = 'aborted',
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_namespace_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.iteration WHEN step_1.for_each_variable_id IS NOT NULL THEN held_1.iteration ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.iteration END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_2.namespace_id END, load_value_1.namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_2.id END, load_value_1.id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_2.procedure_namespace_id END, load_value_1.procedure_namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_2.procedure_id END, load_value_1.procedure_id) END
FROM public.procedures run_1
JOIN public.procedure_template_steps step_1 ON (step_1.parent_template_namespace_id, step_1.parent_template_id, step_1.namespace_id, step_1.id)
    = (run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.step_namespace_id, run_1.step_id)
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_1
    ON run_1.for_each_asset_id IS NULL
    AND (bound_1.step_namespace_id, bound_1.step_id, bound_1.parent_template_namespace_id, bound_1.parent_template_id, bound_1.child_template_namespace_id, bound_1.child_template_id,
        bound_1.parent_variable_namespace_id, bound_1.parent_variable_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id,
        step_1.for_each_variable_namespace_id, step_1.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_1
    ON (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
     = (run_1.namespace_id, run_1.id, bound_1.child_variable_namespace_id, bound_1.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_1
        WHERE (later_load_1.procedure_namespace_id, later_load_1.procedure_id, later_load_1.variable_namespace_id, later_load_1.variable_id)
              = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
          AND later_load_1.version > load_value_1.version)
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id)
JOIN public.procedure_template_steps step_2 ON (step_2.parent_template_namespace_id, step_2.parent_template_id, step_2.namespace_id, step_2.id)
    = (run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.step_namespace_id, run_2.step_id)
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_2
    ON run_2.for_each_asset_id IS NULL
    AND (bound_2.step_namespace_id, bound_2.step_id, bound_2.parent_template_namespace_id, bound_2.parent_template_id, bound_2.child_template_namespace_id, bound_2.child_template_id,
        bound_2.parent_variable_namespace_id, bound_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        step_2.for_each_variable_namespace_id, step_2.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_2
    ON (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
     = (run_2.namespace_id, run_2.id, bound_2.child_variable_namespace_id, bound_2.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_2
        WHERE (later_load_2.procedure_namespace_id, later_load_2.procedure_id, later_load_2.variable_namespace_id, later_load_2.variable_id)
              = (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
          AND later_load_2.version > load_value_2.version)
LEFT JOIN public.procedure_values recorded
    ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
     = (run_2.namespace_id, run_2.id, binding_2.child_variable_namespace_id, binding_2.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_pass
        WHERE (later_pass.procedure_namespace_id, later_pass.procedure_id, later_pass.variable_namespace_id, later_pass.variable_id)
              = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later_pass.iteration > recorded.iteration)
LEFT JOIN public.asset_property_values written
    ON (written.writing_procedure_namespace_id, written.writing_procedure_id, written.writing_variable_namespace_id, written.writing_variable_id)
     = (run_2.namespace_id, run_2.id, binding_2.child_variable_namespace_id, binding_2.child_variable_id)
LEFT JOIN public.procedure_load_samples held_1
    ON (held_1.load_resource_namespace_id, held_1.load_resource_id, held_1.load_namespace_id, held_1.load_id)
     = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.namespace_id, load_value_1.id)
    AND held_1.asset_namespace_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id END
    AND held_1.asset_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id END
WHERE recorded.id IS NOT NULL OR written.id IS NOT NULL;
-- The values a run reads through three calls.
CREATE VIEW frame_values_depth_3 (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, value_namespace_id, value_id, value_resource_namespace_id, value_resource_id, version, source_procedure_namespace_id, source_procedure_id,
    status_id, aborted, sample_asset_namespace_id, sample_asset_id, iteration, shared_load_namespace_id, shared_load_id, shared_load_resource_namespace_id, shared_load_resource_id) WITH (security_invoker = true) AS
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id,
    coalesce(recorded.namespace_id, written.namespace_id), coalesce(recorded.id, written.id),
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_namespace_id ELSE written.asset_namespace_id END,
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_id ELSE written.asset_id END,
    coalesce(recorded.version, written.version), run_3.namespace_id, run_3.id,
    run_3.status_id, run_3.status_id = 'aborted' OR run_2.status_id = 'aborted' OR run_1.status_id = 'aborted',
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_namespace_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.iteration WHEN step_1.for_each_variable_id IS NOT NULL THEN held_1.iteration ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.iteration WHEN step_2.for_each_variable_id IS NOT NULL THEN held_2.iteration ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.iteration END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_3.namespace_id END, load_value_2.namespace_id) END, load_value_1.namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_3.id END, load_value_2.id) END, load_value_1.id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_3.procedure_namespace_id END, load_value_2.procedure_namespace_id) END, load_value_1.procedure_namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_3.procedure_id END, load_value_2.procedure_id) END, load_value_1.procedure_id) END
FROM public.procedures run_1
JOIN public.procedure_template_steps step_1 ON (step_1.parent_template_namespace_id, step_1.parent_template_id, step_1.namespace_id, step_1.id)
    = (run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.step_namespace_id, run_1.step_id)
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_1
    ON run_1.for_each_asset_id IS NULL
    AND (bound_1.step_namespace_id, bound_1.step_id, bound_1.parent_template_namespace_id, bound_1.parent_template_id, bound_1.child_template_namespace_id, bound_1.child_template_id,
        bound_1.parent_variable_namespace_id, bound_1.parent_variable_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id,
        step_1.for_each_variable_namespace_id, step_1.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_1
    ON (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
     = (run_1.namespace_id, run_1.id, bound_1.child_variable_namespace_id, bound_1.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_1
        WHERE (later_load_1.procedure_namespace_id, later_load_1.procedure_id, later_load_1.variable_namespace_id, later_load_1.variable_id)
              = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
          AND later_load_1.version > load_value_1.version)
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id)
JOIN public.procedure_template_steps step_2 ON (step_2.parent_template_namespace_id, step_2.parent_template_id, step_2.namespace_id, step_2.id)
    = (run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.step_namespace_id, run_2.step_id)
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_2
    ON run_2.for_each_asset_id IS NULL
    AND (bound_2.step_namespace_id, bound_2.step_id, bound_2.parent_template_namespace_id, bound_2.parent_template_id, bound_2.child_template_namespace_id, bound_2.child_template_id,
        bound_2.parent_variable_namespace_id, bound_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        step_2.for_each_variable_namespace_id, step_2.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_2
    ON (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
     = (run_2.namespace_id, run_2.id, bound_2.child_variable_namespace_id, bound_2.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_2
        WHERE (later_load_2.procedure_namespace_id, later_load_2.procedure_id, later_load_2.variable_namespace_id, later_load_2.variable_id)
              = (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
          AND later_load_2.version > load_value_2.version)
JOIN public.procedures run_3 ON (run_3.parent_procedure_namespace_id, run_3.parent_procedure_id) = (run_2.namespace_id, run_2.id)
JOIN public.procedure_template_steps step_3 ON (step_3.parent_template_namespace_id, step_3.parent_template_id, step_3.namespace_id, step_3.id)
    = (run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.step_namespace_id, run_3.step_id)
JOIN public.procedure_template_call_bindings binding_3
    ON (binding_3.step_namespace_id, binding_3.step_id, binding_3.parent_template_namespace_id, binding_3.parent_template_id, binding_3.child_template_namespace_id, binding_3.child_template_id,
        binding_3.parent_variable_namespace_id, binding_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        binding_2.child_variable_namespace_id, binding_2.child_variable_id)
    AND binding_3.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_3
    ON run_3.for_each_asset_id IS NULL
    AND (bound_3.step_namespace_id, bound_3.step_id, bound_3.parent_template_namespace_id, bound_3.parent_template_id, bound_3.child_template_namespace_id, bound_3.child_template_id,
        bound_3.parent_variable_namespace_id, bound_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        step_3.for_each_variable_namespace_id, step_3.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_3
    ON (load_value_3.procedure_namespace_id, load_value_3.procedure_id, load_value_3.variable_namespace_id, load_value_3.variable_id)
     = (run_3.namespace_id, run_3.id, bound_3.child_variable_namespace_id, bound_3.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_3
        WHERE (later_load_3.procedure_namespace_id, later_load_3.procedure_id, later_load_3.variable_namespace_id, later_load_3.variable_id)
              = (load_value_3.procedure_namespace_id, load_value_3.procedure_id, load_value_3.variable_namespace_id, load_value_3.variable_id)
          AND later_load_3.version > load_value_3.version)
LEFT JOIN public.procedure_values recorded
    ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
     = (run_3.namespace_id, run_3.id, binding_3.child_variable_namespace_id, binding_3.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_pass
        WHERE (later_pass.procedure_namespace_id, later_pass.procedure_id, later_pass.variable_namespace_id, later_pass.variable_id)
              = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later_pass.iteration > recorded.iteration)
LEFT JOIN public.asset_property_values written
    ON (written.writing_procedure_namespace_id, written.writing_procedure_id, written.writing_variable_namespace_id, written.writing_variable_id)
     = (run_3.namespace_id, run_3.id, binding_3.child_variable_namespace_id, binding_3.child_variable_id)
LEFT JOIN public.procedure_load_samples held_2
    ON (held_2.load_resource_namespace_id, held_2.load_resource_id, held_2.load_namespace_id, held_2.load_id)
     = (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.namespace_id, load_value_2.id)
    AND held_2.asset_namespace_id = CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id END
    AND held_2.asset_id = CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END
LEFT JOIN public.procedure_load_samples held_1
    ON (held_1.load_resource_namespace_id, held_1.load_resource_id, held_1.load_namespace_id, held_1.load_id)
     = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.namespace_id, load_value_1.id)
    AND held_1.asset_namespace_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id END END
    AND held_1.asset_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id END END
WHERE recorded.id IS NOT NULL OR written.id IS NOT NULL;
-- The values a run reads through four calls.
CREATE VIEW frame_values_depth_4 (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, value_namespace_id, value_id, value_resource_namespace_id, value_resource_id, version, source_procedure_namespace_id, source_procedure_id,
    status_id, aborted, sample_asset_namespace_id, sample_asset_id, iteration, shared_load_namespace_id, shared_load_id, shared_load_resource_namespace_id, shared_load_resource_id) WITH (security_invoker = true) AS
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id,
    coalesce(recorded.namespace_id, written.namespace_id), coalesce(recorded.id, written.id),
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_namespace_id ELSE written.asset_namespace_id END,
    CASE WHEN recorded.id IS NOT NULL THEN recorded.procedure_id ELSE written.asset_id END,
    coalesce(recorded.version, written.version), run_4.namespace_id, run_4.id,
    run_4.status_id, run_4.status_id = 'aborted' OR run_3.status_id = 'aborted' OR run_2.status_id = 'aborted' OR run_1.status_id = 'aborted',
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_namespace_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_namespace_id END END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.for_each_asset_id ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL THEN run_1.iteration WHEN step_1.for_each_variable_id IS NOT NULL THEN held_1.iteration ELSE CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.iteration WHEN step_2.for_each_variable_id IS NOT NULL THEN held_2.iteration ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.iteration WHEN step_3.for_each_variable_id IS NOT NULL THEN held_3.iteration ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.iteration END END END END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL OR CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_4.namespace_id END, load_value_3.namespace_id) END, load_value_2.namespace_id) END, load_value_1.namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL OR CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_4.id END, load_value_3.id) END, load_value_2.id) END, load_value_1.id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL OR CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_4.procedure_namespace_id END, load_value_3.procedure_namespace_id) END, load_value_2.procedure_namespace_id) END, load_value_1.procedure_namespace_id) END,
    CASE WHEN run_1.for_each_asset_id IS NOT NULL OR CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_2.for_each_asset_id IS NOT NULL OR CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_3.for_each_asset_id IS NOT NULL OR CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END IS NOT NULL THEN NULL ELSE coalesce(CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN NULL ELSE load_value_4.procedure_id END, load_value_3.procedure_id) END, load_value_2.procedure_id) END, load_value_1.procedure_id) END
FROM public.procedures run_1
JOIN public.procedure_template_steps step_1 ON (step_1.parent_template_namespace_id, step_1.parent_template_id, step_1.namespace_id, step_1.id)
    = (run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.step_namespace_id, run_1.step_id)
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_1
    ON run_1.for_each_asset_id IS NULL
    AND (bound_1.step_namespace_id, bound_1.step_id, bound_1.parent_template_namespace_id, bound_1.parent_template_id, bound_1.child_template_namespace_id, bound_1.child_template_id,
        bound_1.parent_variable_namespace_id, bound_1.parent_variable_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id,
        step_1.for_each_variable_namespace_id, step_1.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_1
    ON (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
     = (run_1.namespace_id, run_1.id, bound_1.child_variable_namespace_id, bound_1.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_1
        WHERE (later_load_1.procedure_namespace_id, later_load_1.procedure_id, later_load_1.variable_namespace_id, later_load_1.variable_id)
              = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.variable_namespace_id, load_value_1.variable_id)
          AND later_load_1.version > load_value_1.version)
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id)
JOIN public.procedure_template_steps step_2 ON (step_2.parent_template_namespace_id, step_2.parent_template_id, step_2.namespace_id, step_2.id)
    = (run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.step_namespace_id, run_2.step_id)
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_2
    ON run_2.for_each_asset_id IS NULL
    AND (bound_2.step_namespace_id, bound_2.step_id, bound_2.parent_template_namespace_id, bound_2.parent_template_id, bound_2.child_template_namespace_id, bound_2.child_template_id,
        bound_2.parent_variable_namespace_id, bound_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        step_2.for_each_variable_namespace_id, step_2.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_2
    ON (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
     = (run_2.namespace_id, run_2.id, bound_2.child_variable_namespace_id, bound_2.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_2
        WHERE (later_load_2.procedure_namespace_id, later_load_2.procedure_id, later_load_2.variable_namespace_id, later_load_2.variable_id)
              = (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.variable_namespace_id, load_value_2.variable_id)
          AND later_load_2.version > load_value_2.version)
JOIN public.procedures run_3 ON (run_3.parent_procedure_namespace_id, run_3.parent_procedure_id) = (run_2.namespace_id, run_2.id)
JOIN public.procedure_template_steps step_3 ON (step_3.parent_template_namespace_id, step_3.parent_template_id, step_3.namespace_id, step_3.id)
    = (run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.step_namespace_id, run_3.step_id)
JOIN public.procedure_template_call_bindings binding_3
    ON (binding_3.step_namespace_id, binding_3.step_id, binding_3.parent_template_namespace_id, binding_3.parent_template_id, binding_3.child_template_namespace_id, binding_3.child_template_id,
        binding_3.parent_variable_namespace_id, binding_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        binding_2.child_variable_namespace_id, binding_2.child_variable_id)
    AND binding_3.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_3
    ON run_3.for_each_asset_id IS NULL
    AND (bound_3.step_namespace_id, bound_3.step_id, bound_3.parent_template_namespace_id, bound_3.parent_template_id, bound_3.child_template_namespace_id, bound_3.child_template_id,
        bound_3.parent_variable_namespace_id, bound_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        step_3.for_each_variable_namespace_id, step_3.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_3
    ON (load_value_3.procedure_namespace_id, load_value_3.procedure_id, load_value_3.variable_namespace_id, load_value_3.variable_id)
     = (run_3.namespace_id, run_3.id, bound_3.child_variable_namespace_id, bound_3.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_3
        WHERE (later_load_3.procedure_namespace_id, later_load_3.procedure_id, later_load_3.variable_namespace_id, later_load_3.variable_id)
              = (load_value_3.procedure_namespace_id, load_value_3.procedure_id, load_value_3.variable_namespace_id, load_value_3.variable_id)
          AND later_load_3.version > load_value_3.version)
JOIN public.procedures run_4 ON (run_4.parent_procedure_namespace_id, run_4.parent_procedure_id) = (run_3.namespace_id, run_3.id)
JOIN public.procedure_template_steps step_4 ON (step_4.parent_template_namespace_id, step_4.parent_template_id, step_4.namespace_id, step_4.id)
    = (run_4.parent_template_namespace_id, run_4.parent_template_id, run_4.step_namespace_id, run_4.step_id)
JOIN public.procedure_template_call_bindings binding_4
    ON (binding_4.step_namespace_id, binding_4.step_id, binding_4.parent_template_namespace_id, binding_4.parent_template_id, binding_4.child_template_namespace_id, binding_4.child_template_id,
        binding_4.parent_variable_namespace_id, binding_4.parent_variable_id)
     = (run_4.step_namespace_id, run_4.step_id, run_4.parent_template_namespace_id, run_4.parent_template_id, run_4.procedure_template_namespace_id, run_4.procedure_template_id,
        binding_3.child_variable_namespace_id, binding_3.child_variable_id)
    AND binding_4.child_direction_id = 'output'
LEFT JOIN public.procedure_template_call_bindings bound_4
    ON run_4.for_each_asset_id IS NULL
    AND (bound_4.step_namespace_id, bound_4.step_id, bound_4.parent_template_namespace_id, bound_4.parent_template_id, bound_4.child_template_namespace_id, bound_4.child_template_id,
        bound_4.parent_variable_namespace_id, bound_4.parent_variable_id)
     = (run_4.step_namespace_id, run_4.step_id, run_4.parent_template_namespace_id, run_4.parent_template_id, run_4.procedure_template_namespace_id, run_4.procedure_template_id,
        step_4.for_each_variable_namespace_id, step_4.for_each_variable_id)
LEFT JOIN public.procedure_values load_value_4
    ON (load_value_4.procedure_namespace_id, load_value_4.procedure_id, load_value_4.variable_namespace_id, load_value_4.variable_id)
     = (run_4.namespace_id, run_4.id, bound_4.child_variable_namespace_id, bound_4.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_load_4
        WHERE (later_load_4.procedure_namespace_id, later_load_4.procedure_id, later_load_4.variable_namespace_id, later_load_4.variable_id)
              = (load_value_4.procedure_namespace_id, load_value_4.procedure_id, load_value_4.variable_namespace_id, load_value_4.variable_id)
          AND later_load_4.version > load_value_4.version)
LEFT JOIN public.procedure_values recorded
    ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
     = (run_4.namespace_id, run_4.id, binding_4.child_variable_namespace_id, binding_4.child_variable_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values later_pass
        WHERE (later_pass.procedure_namespace_id, later_pass.procedure_id, later_pass.variable_namespace_id, later_pass.variable_id)
              = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later_pass.iteration > recorded.iteration)
LEFT JOIN public.asset_property_values written
    ON (written.writing_procedure_namespace_id, written.writing_procedure_id, written.writing_variable_namespace_id, written.writing_variable_id)
     = (run_4.namespace_id, run_4.id, binding_4.child_variable_namespace_id, binding_4.child_variable_id)
LEFT JOIN public.procedure_load_samples held_3
    ON (held_3.load_resource_namespace_id, held_3.load_resource_id, held_3.load_namespace_id, held_3.load_id)
     = (load_value_3.procedure_namespace_id, load_value_3.procedure_id, load_value_3.namespace_id, load_value_3.id)
    AND held_3.asset_namespace_id = CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_namespace_id END
    AND held_3.asset_id = CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END
LEFT JOIN public.procedure_load_samples held_2
    ON (held_2.load_resource_namespace_id, held_2.load_resource_id, held_2.load_namespace_id, held_2.load_id)
     = (load_value_2.procedure_namespace_id, load_value_2.procedure_id, load_value_2.namespace_id, load_value_2.id)
    AND held_2.asset_namespace_id = CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_namespace_id END END
    AND held_2.asset_id = CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END
LEFT JOIN public.procedure_load_samples held_1
    ON (held_1.load_resource_namespace_id, held_1.load_resource_id, held_1.load_namespace_id, held_1.load_id)
     = (load_value_1.procedure_namespace_id, load_value_1.procedure_id, load_value_1.namespace_id, load_value_1.id)
    AND held_1.asset_namespace_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_namespace_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_namespace_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_namespace_id END END END
    AND held_1.asset_id = CASE WHEN run_2.for_each_asset_id IS NOT NULL THEN run_2.for_each_asset_id ELSE CASE WHEN run_3.for_each_asset_id IS NOT NULL THEN run_3.for_each_asset_id ELSE CASE WHEN run_4.for_each_asset_id IS NOT NULL THEN run_4.for_each_asset_id END END END
WHERE recorded.id IS NOT NULL OR written.id IS NOT NULL;
-- The values recorded in the frame of a run, each read of a shared load once per sample.
CREATE VIEW frame_values_recorded WITH (security_invoker = true) AS
SELECT frame.procedure_namespace_id, frame.procedure_id, frame.variable_namespace_id, frame.variable_id, frame.value_namespace_id, frame.value_id,
    frame.value_resource_namespace_id, frame.value_resource_id, frame.version,
    frame.source_procedure_namespace_id, frame.source_procedure_id, frame.status_id, frame.aborted,
    coalesce(frame.sample_asset_namespace_id, shared.asset_namespace_id) AS sample_asset_namespace_id,
    coalesce(frame.sample_asset_id, shared.asset_id) AS sample_asset_id,
    coalesce(frame.iteration, shared.iteration) AS iteration
FROM (SELECT * FROM public.frame_values_depth_0
    UNION ALL SELECT * FROM public.frame_values_depth_1
    UNION ALL SELECT * FROM public.frame_values_depth_2
    UNION ALL SELECT * FROM public.frame_values_depth_3
    UNION ALL SELECT * FROM public.frame_values_depth_4) frame
LEFT JOIN public.procedure_load_samples shared ON (shared.load_resource_namespace_id, shared.load_resource_id, shared.load_namespace_id, shared.load_id)
    = (frame.shared_load_resource_namespace_id, frame.shared_load_resource_id, frame.shared_load_namespace_id, frame.shared_load_id);
-- The property each reading variable of a run reads, of the model or the asset its asset variable holds.
CREATE VIEW frame_values_read WITH (security_invoker = true) AS
SELECT held.procedure_namespace_id, held.procedure_id, property.variable_namespace_id, property.variable_id,
    coalesce(measured.namespace_id, modelled.namespace_id) AS value_namespace_id, coalesce(measured.id, modelled.id) AS value_id,
    coalesce(measured.asset_namespace_id, modelled.asset_model_namespace_id) AS value_resource_namespace_id,
    coalesce(measured.asset_id, modelled.asset_model_id) AS value_resource_id, coalesce(measured.version, 1) AS version,
    measured.writing_procedure_namespace_id AS source_procedure_namespace_id, measured.writing_procedure_id AS source_procedure_id,
    held.status_id, held.aborted, held.sample_asset_namespace_id, held.sample_asset_id, held.iteration
FROM public.procedures run
JOIN public.procedure_template_property_variables property ON (property.resource_namespace_id, property.resource_id)
    = (run.procedure_template_namespace_id, run.procedure_template_id) AND NOT property.writes
JOIN public.model_property_declarations declared ON (declared.model_namespace_id, declared.model_id, declared.namespace_id, declared.id)
    = (property.property_model_namespace_id, property.property_model_id, property.property_namespace_id, property.property_id)
JOIN public.frame_values_recorded held ON (held.procedure_namespace_id, held.procedure_id, held.variable_namespace_id, held.variable_id)
    = (run.namespace_id, run.id, property.asset_variable_namespace_id, property.asset_variable_id)
JOIN public.values bound ON (bound.resource_namespace_id, bound.resource_id, bound.namespace_id, bound.id)
    = (held.value_resource_namespace_id, held.value_resource_id, held.value_namespace_id, held.value_id)
LEFT JOIN public.asset_property_values measured ON declared.applies_to_assets AND property.asset_variable_kind_id = 'asset'
    AND (measured.asset_namespace_id, measured.asset_id, measured.declaration_namespace_id, measured.declaration_id)
        = (bound.bound_asset_namespace_id, bound.bound_asset_id, property.property_namespace_id, property.property_id)
    AND measured.holds_from <= run.started_at
    AND NOT EXISTS (
        SELECT 1 FROM public.asset_property_values later
        WHERE (later.asset_namespace_id, later.asset_id, later.declaration_namespace_id, later.declaration_id)
              = (measured.asset_namespace_id, measured.asset_id, measured.declaration_namespace_id, measured.declaration_id)
          AND later.holds_from <= run.started_at
          AND (later.holds_from > measured.holds_from OR (later.holds_from = measured.holds_from AND later.version > measured.version)))
LEFT JOIN public.asset_model_ancestors line ON NOT (declared.applies_to_assets AND property.asset_variable_kind_id = 'asset')
    AND (line.descendant_model_namespace_id, line.descendant_model_id) = (bound.bound_asset_model_namespace_id, bound.bound_asset_model_id)
LEFT JOIN public.model_property_values modelled
    ON (modelled.asset_model_namespace_id, modelled.asset_model_id, modelled.declaration_namespace_id, modelled.declaration_id)
        = (line.ancestor_model_namespace_id, line.ancestor_model_id, property.property_namespace_id, property.property_id)
    AND NOT EXISTS (
        SELECT 1 FROM public.model_property_values nearer
        JOIN public.asset_model_ancestors nearer_line ON (nearer_line.ancestor_model_namespace_id, nearer_line.ancestor_model_id)
            = (nearer.asset_model_namespace_id, nearer.asset_model_id)
        JOIN public.asset_model_ancestors below ON (below.descendant_model_namespace_id, below.descendant_model_id)
            = (nearer.asset_model_namespace_id, nearer.asset_model_id)
        WHERE (nearer.declaration_namespace_id, nearer.declaration_id) = (modelled.declaration_namespace_id, modelled.declaration_id)
          AND (nearer_line.descendant_model_namespace_id, nearer_line.descendant_model_id) = (bound.bound_asset_model_namespace_id, bound.bound_asset_model_id)
          AND (below.ancestor_model_namespace_id, below.ancestor_model_id) = (modelled.asset_model_namespace_id, modelled.asset_model_id)
          AND (nearer.asset_model_namespace_id, nearer.asset_model_id) <> (modelled.asset_model_namespace_id, modelled.asset_model_id))
WHERE (measured.id IS NOT NULL OR modelled.id IS NOT NULL)
    AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values current
        JOIN public.procedure_values corrected ON (corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id)
            = (current.procedure_namespace_id, current.procedure_id, current.variable_namespace_id, current.variable_id) AND corrected.version > current.version
        WHERE (current.procedure_namespace_id, current.procedure_id, current.namespace_id, current.id)
            = (held.source_procedure_namespace_id, held.source_procedure_id, held.value_namespace_id, held.value_id));
CREATE VIEW frame_values WITH (security_invoker = true) AS
SELECT * FROM public.frame_values_recorded UNION ALL SELECT * FROM public.frame_values_read;
COMMENT ON VIEW frame_values IS 'Each value a run reads under a variable of its template, recorded by the run itself, bound from an earlier run, handed up as an output by a run up to four calls below, or read from a property of an asset or a model.';
REVOKE ALL ON frame_values_depth_0, frame_values_depth_1, frame_values_depth_2, frame_values_depth_3, frame_values_depth_4, frame_values_recorded, frame_values_read, frame_values FROM PUBLIC;
GRANT SELECT ON frame_values_depth_0, frame_values_depth_1, frame_values_depth_2, frame_values_depth_3, frame_values_depth_4, frame_values_recorded, frame_values_read, frame_values TO aps_writer;

-- The collections a run holds, recorded by the run itself or handed up as an output by a run up to four calls below, in any version. An aborted run hands nothing up and keeps its own.
CREATE VIEW sample_step_batch_values WITH (security_invoker = true) AS
SELECT recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id, recorded.namespace_id AS value_namespace_id, recorded.id AS value_id,
    recorded.procedure_namespace_id AS value_resource_namespace_id, recorded.procedure_id AS value_resource_id
FROM public.procedure_values recorded
UNION ALL
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id, recorded.namespace_id, recorded.id,
    recorded.procedure_namespace_id, recorded.procedure_id
FROM public.procedures run_1
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output' AND binding_1.child_value_kind_id = 'asset_collection'
JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
    = (run_1.namespace_id, run_1.id, binding_1.child_variable_namespace_id, binding_1.child_variable_id)
WHERE run_1.status_id <> 'aborted'
UNION ALL
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id, recorded.namespace_id, recorded.id,
    recorded.procedure_namespace_id, recorded.procedure_id
FROM public.procedures run_1
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output' AND binding_1.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id) AND run_2.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output' AND binding_2.child_value_kind_id = 'asset_collection'
JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
    = (run_2.namespace_id, run_2.id, binding_2.child_variable_namespace_id, binding_2.child_variable_id)
WHERE run_1.status_id <> 'aborted'
UNION ALL
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id, recorded.namespace_id, recorded.id,
    recorded.procedure_namespace_id, recorded.procedure_id
FROM public.procedures run_1
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output' AND binding_1.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id) AND run_2.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output' AND binding_2.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_3 ON (run_3.parent_procedure_namespace_id, run_3.parent_procedure_id) = (run_2.namespace_id, run_2.id) AND run_3.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_3
    ON (binding_3.step_namespace_id, binding_3.step_id, binding_3.parent_template_namespace_id, binding_3.parent_template_id, binding_3.child_template_namespace_id, binding_3.child_template_id,
        binding_3.parent_variable_namespace_id, binding_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        binding_2.child_variable_namespace_id, binding_2.child_variable_id)
    AND binding_3.child_direction_id = 'output' AND binding_3.child_value_kind_id = 'asset_collection'
JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
    = (run_3.namespace_id, run_3.id, binding_3.child_variable_namespace_id, binding_3.child_variable_id)
WHERE run_1.status_id <> 'aborted'
UNION ALL
SELECT run_1.parent_procedure_namespace_id, run_1.parent_procedure_id, binding_1.parent_variable_namespace_id, binding_1.parent_variable_id, recorded.namespace_id, recorded.id,
    recorded.procedure_namespace_id, recorded.procedure_id
FROM public.procedures run_1
JOIN public.procedure_template_call_bindings binding_1
    ON (binding_1.step_namespace_id, binding_1.step_id, binding_1.parent_template_namespace_id, binding_1.parent_template_id, binding_1.child_template_namespace_id, binding_1.child_template_id)
     = (run_1.step_namespace_id, run_1.step_id, run_1.parent_template_namespace_id, run_1.parent_template_id, run_1.procedure_template_namespace_id, run_1.procedure_template_id)
    AND binding_1.child_direction_id = 'output' AND binding_1.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_2 ON (run_2.parent_procedure_namespace_id, run_2.parent_procedure_id) = (run_1.namespace_id, run_1.id) AND run_2.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_2
    ON (binding_2.step_namespace_id, binding_2.step_id, binding_2.parent_template_namespace_id, binding_2.parent_template_id, binding_2.child_template_namespace_id, binding_2.child_template_id,
        binding_2.parent_variable_namespace_id, binding_2.parent_variable_id)
     = (run_2.step_namespace_id, run_2.step_id, run_2.parent_template_namespace_id, run_2.parent_template_id, run_2.procedure_template_namespace_id, run_2.procedure_template_id,
        binding_1.child_variable_namespace_id, binding_1.child_variable_id)
    AND binding_2.child_direction_id = 'output' AND binding_2.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_3 ON (run_3.parent_procedure_namespace_id, run_3.parent_procedure_id) = (run_2.namespace_id, run_2.id) AND run_3.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_3
    ON (binding_3.step_namespace_id, binding_3.step_id, binding_3.parent_template_namespace_id, binding_3.parent_template_id, binding_3.child_template_namespace_id, binding_3.child_template_id,
        binding_3.parent_variable_namespace_id, binding_3.parent_variable_id)
     = (run_3.step_namespace_id, run_3.step_id, run_3.parent_template_namespace_id, run_3.parent_template_id, run_3.procedure_template_namespace_id, run_3.procedure_template_id,
        binding_2.child_variable_namespace_id, binding_2.child_variable_id)
    AND binding_3.child_direction_id = 'output' AND binding_3.child_value_kind_id = 'asset_collection'
JOIN public.procedures run_4 ON (run_4.parent_procedure_namespace_id, run_4.parent_procedure_id) = (run_3.namespace_id, run_3.id) AND run_4.status_id <> 'aborted'
JOIN public.procedure_template_call_bindings binding_4
    ON (binding_4.step_namespace_id, binding_4.step_id, binding_4.parent_template_namespace_id, binding_4.parent_template_id, binding_4.child_template_namespace_id, binding_4.child_template_id,
        binding_4.parent_variable_namespace_id, binding_4.parent_variable_id)
     = (run_4.step_namespace_id, run_4.step_id, run_4.parent_template_namespace_id, run_4.parent_template_id, run_4.procedure_template_namespace_id, run_4.procedure_template_id,
        binding_3.child_variable_namespace_id, binding_3.child_variable_id)
    AND binding_4.child_direction_id = 'output' AND binding_4.child_value_kind_id = 'asset_collection'
JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id)
    = (run_4.namespace_id, run_4.id, binding_4.child_variable_namespace_id, binding_4.child_variable_id)
WHERE run_1.status_id <> 'aborted';
COMMENT ON VIEW sample_step_batch_values IS 'Each version of a value a run records or a run below it hands up as a collection, by the variable that holds it.';
-- The samples of the batch of each step with a `for each` under each run, in the current version of the batch.
CREATE VIEW sample_step_batches WITH (security_invoker = true) AS
SELECT DISTINCT parent.namespace_id AS parent_procedure_namespace_id, parent.id AS parent_procedure_id, step.namespace_id AS step_namespace_id, step.id AS step_id,
    step.repeated, step.optional, step.blocking, element.asset_namespace_id, element.asset_id
FROM public.procedures parent
JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (parent.procedure_template_namespace_id, parent.procedure_template_id)
    AND step.for_each_variable_id IS NOT NULL
JOIN public.sample_step_batch_values frame
    ON (frame.procedure_namespace_id, frame.procedure_id, frame.variable_namespace_id, frame.variable_id)
        = (parent.namespace_id, parent.id, step.for_each_variable_namespace_id, step.for_each_variable_id)
JOIN public.asset_collection_elements element
    ON (element.collection_resource_namespace_id, element.collection_resource_id, element.collection_namespace_id, element.collection_id)
        = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id)
WHERE NOT EXISTS (
    SELECT 1 FROM public.procedure_values current
    JOIN public.procedure_values corrected ON (corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id)
        = (current.procedure_namespace_id, current.procedure_id, current.variable_namespace_id, current.variable_id) AND corrected.version > current.version
    WHERE (current.procedure_namespace_id, current.procedure_id, current.namespace_id, current.id)
        = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id));
COMMENT ON VIEW sample_step_batches IS 'Each sample of the batch a step iterates under a run, in the current version of the batch.';
-- What each sample went through at each step. `attempt` and `decided` hold four times a pass plus a code, so the highest names the latest.
CREATE VIEW sample_step_progress WITH (security_invoker = true) AS
SELECT batch.*,
    coalesce((SELECT max(event.attempt) FROM (
        SELECT run.iteration * 4 + (CASE run.status_id WHEN 'in_progress' THEN 3 WHEN 'completed' THEN 2 ELSE 1 END)::BIGINT AS attempt
        FROM public.procedures run
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, run.for_each_asset_namespace_id, run.for_each_asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id)
          AND run.started_at IS NOT NULL
        UNION ALL
        SELECT held.iteration * 4 + (CASE run.status_id WHEN 'in_progress' THEN 3 WHEN 'completed' THEN 2 ELSE 1 END)::BIGINT
        FROM public.procedure_load_samples held
        JOIN public.procedures run ON (run.namespace_id, run.id) = (held.load_resource_namespace_id, held.load_resource_id)
        WHERE (held.asset_namespace_id, held.asset_id) = (batch.asset_namespace_id, batch.asset_id)
          AND (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id) = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id)
          AND run.started_at IS NOT NULL AND run.for_each_asset_id IS NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values current
              JOIN public.procedure_values corrected ON (corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id)
                  = (current.procedure_namespace_id, current.procedure_id, current.variable_namespace_id, current.variable_id) AND corrected.version > current.version
              WHERE (current.procedure_namespace_id, current.procedure_id, current.namespace_id, current.id)
                  = (held.load_resource_namespace_id, held.load_resource_id, held.load_namespace_id, held.load_id))
    ) event), 0) AS attempt,
    coalesce((SELECT max(decision.iteration * 4 + (CASE looped.outcome_id WHEN 'again' THEN 1 WHEN 'done' THEN 2 ELSE 3 END)::BIGINT)
        FROM public.procedure_decisions decision
        JOIN public.procedure_loop_decisions looped ON (looped.namespace_id, looped.id) = (decision.namespace_id, decision.id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id)), 0) AS decided,
    (EXISTS (SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_loop_decisions looped ON (looped.namespace_id, looped.id) = (decision.namespace_id, decision.id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id) AND looped.outcome_id = 'failed')
    OR EXISTS (SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_failure_decisions failure ON (failure.namespace_id, failure.id) = (decision.namespace_id, decision.id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id) AND failure.failed)
    OR EXISTS (SELECT 1 FROM public.procedure_step_stops stop
        JOIN public.procedure_step_stop_samples stopped ON (stopped.stop_namespace_id, stopped.stop_id) = (stop.namespace_id, stop.id)
        WHERE (stop.parent_procedure_namespace_id, stop.parent_procedure_id, stop.step_namespace_id, stop.step_id, stopped.asset_namespace_id, stopped.asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_stop_reversals reversal
              WHERE (reversal.stop_sample_namespace_id, reversal.stop_sample_id) = (stopped.namespace_id, stopped.id)))) AS failed,
    EXISTS (SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_skip_decisions skipped ON (skipped.namespace_id, skipped.id) = (decision.namespace_id, decision.id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
            = (batch.parent_procedure_namespace_id, batch.parent_procedure_id, batch.step_namespace_id, batch.step_id, batch.asset_namespace_id, batch.asset_id)) AS skipped
FROM public.sample_step_batches batch;
COMMENT ON VIEW sample_step_progress IS 'The latest attempt and decision of each sample at each step, and whether it failed or was skipped there. A run counts from its start.';
-- Whether each sample left the flow, by a failure at the step or at a step before it, and whether the step closed for it.
-- The step that takes the samples failed at each step, named by the failure statement of that step or else by the one of its template.
CREATE VIEW procedure_template_failure_steps WITH (security_invoker = true) AS
SELECT covered.parent_template_namespace_id, covered.parent_template_id, covered.namespace_id AS step_namespace_id, covered.id AS step_id,
    statement.statement_step_namespace_id AS failure_step_namespace_id, statement.statement_step_id AS failure_step_id
FROM public.procedure_template_steps covered
JOIN public.procedure_template_statements statement ON (statement.procedure_template_namespace_id, statement.procedure_template_id) = (covered.parent_template_namespace_id, covered.parent_template_id)
WHERE statement.case_id = 'failure' AND statement.statement_step_id IS NOT NULL
  AND ((statement.step_namespace_id, statement.step_id) = (covered.namespace_id, covered.id)
    OR (statement.step_id IS NULL AND (statement.statement_step_namespace_id, statement.statement_step_id) <> (covered.namespace_id, covered.id) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_template_statements own
        WHERE (own.procedure_template_namespace_id, own.procedure_template_id, own.step_namespace_id, own.step_id)
            = (covered.parent_template_namespace_id, covered.parent_template_id, covered.namespace_id, covered.id) AND own.case_id = 'failure')));
COMMENT ON VIEW procedure_template_failure_steps IS 'The step that takes the samples failed at each step of a template, such as a disposal.';
REVOKE ALL ON procedure_template_failure_steps FROM PUBLIC;
GRANT SELECT ON procedure_template_failure_steps TO aps_writer;

-- `failed_steps` names the steps the sample failed at under the run, so that the batch is read once.
CREATE VIEW sample_step_outcomes WITH (security_invoker = true) AS
SELECT progress.parent_procedure_namespace_id, progress.parent_procedure_id, progress.step_namespace_id, progress.step_id, progress.repeated, progress.optional, progress.blocking,
    progress.asset_namespace_id, progress.asset_id, progress.attempt, progress.decided, progress.failed, progress.skipped,
    progress.failed OR (EXISTS (
        SELECT 1 FROM public.procedure_template_failure_steps answer
        WHERE (answer.failure_step_namespace_id, answer.failure_step_id) = (progress.step_namespace_id, progress.step_id)
    ) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_template_failure_steps answer
        WHERE (answer.failure_step_namespace_id, answer.failure_step_id) = (progress.step_namespace_id, progress.step_id)
          AND (answer.step_namespace_id::TEXT || answer.step_id::TEXT) = ANY (progress.failed_steps))
    ) OR (progress.failed_steps IS NOT NULL AND EXISTS (
        WITH RECURSIVE upstream (step_namespace_id, step_id) AS (
            SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id
            FROM public.procedure_template_step_edges edge
            WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (progress.step_namespace_id, progress.step_id)
            UNION
            SELECT edge.predecessor_step_namespace_id, edge.predecessor_step_id
            FROM public.procedure_template_step_edges edge
            JOIN upstream ON (edge.successor_step_namespace_id, edge.successor_step_id) = (upstream.step_namespace_id, upstream.step_id))
        SELECT 1 FROM upstream
        WHERE (upstream.step_namespace_id::TEXT || upstream.step_id::TEXT) = ANY (progress.failed_steps))) AS lost,
    progress.skipped OR (progress.attempt % 4 = 2 AND (NOT progress.repeated OR progress.decided = progress.attempt)) AS closed
FROM (
    SELECT sample.*, array_agg(sample.step_namespace_id::TEXT || sample.step_id::TEXT) FILTER (WHERE sample.failed)
        OVER (PARTITION BY sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.asset_namespace_id, sample.asset_id) AS failed_steps
    FROM public.sample_step_progress sample
) progress;
COMMENT ON VIEW sample_step_outcomes IS 'Whether each step closed for each sample, and whether the sample left the flow at that step or before it.';
-- Where each sample stands at each step, S0 not reached, S1 ready, S2 in a run, S3 awaiting its decision, S4 decided again, S5 closed, S6 ready for a new attempt, S7 skipped and S8 failed.
-- `batch_steps` names the steps whose batch holds the sample, and `open_steps` those of them still to close for it.
CREATE VIEW sample_step_states WITH (security_invoker = true) AS
SELECT sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id, sample.asset_namespace_id, sample.asset_id,
    CASE WHEN sample.attempt > 0 THEN sample.attempt / 4 ELSE 1 END AS iteration,
    CASE
        WHEN sample.failed THEN 'S8'
        WHEN sample.skipped THEN 'S7'
        WHEN sample.attempt % 4 = 3 THEN 'S2'
        WHEN sample.attempt % 4 = 1 THEN 'S6'
        WHEN sample.closed THEN 'S5'
        WHEN sample.attempt > 0 AND sample.decided = sample.attempt - 1 THEN 'S4'
        WHEN sample.attempt > 0 THEN 'S3'
        WHEN sample.lost OR EXISTS (
            SELECT 1 FROM public.procedure_template_step_edges edge
            JOIN public.procedure_template_steps before
                ON (before.namespace_id, before.id, before.parent_template_namespace_id, before.parent_template_id, before.position, before.organization_namespace_id, before.organization_id)
                    = (edge.predecessor_step_namespace_id, edge.predecessor_step_id, edge.parent_template_namespace_id, edge.parent_template_id, edge.predecessor_position,
                        edge.organization_namespace_id, edge.organization_id)
            WHERE (edge.successor_step_namespace_id, edge.successor_step_id) = (sample.step_namespace_id, sample.step_id) AND before.blocking
              AND CASE WHEN before.for_each_variable_id IS NULL THEN
                  NOT EXISTS (SELECT 1 FROM public.procedures run
                      WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id) = (sample.parent_procedure_namespace_id, sample.parent_procedure_id, before.namespace_id, before.id)
                        AND run.status_id IN ('completed', 'skipped'))
                  AND (NOT before.optional OR EXISTS (SELECT 1 FROM public.procedures run
                      WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id) = (sample.parent_procedure_namespace_id, sample.parent_procedure_id, before.namespace_id, before.id)
                        AND run.status_id = 'in_progress'))
              WHEN (before.namespace_id::TEXT || before.id::TEXT) = ANY (sample.batch_steps) THEN
                  coalesce((before.namespace_id::TEXT || before.id::TEXT) = ANY (sample.open_steps), FALSE)
              ELSE EXISTS (SELECT 1 FROM public.sample_step_outcomes earlier
                  WHERE (earlier.parent_procedure_namespace_id, earlier.parent_procedure_id, earlier.step_namespace_id, earlier.step_id) = (sample.parent_procedure_namespace_id, sample.parent_procedure_id, before.namespace_id, before.id)
                    AND NOT earlier.lost AND NOT earlier.closed AND (NOT before.optional OR earlier.attempt % 4 = 3))
              END) THEN 'S0'
        ELSE 'S1'
    END AS situation_id,
    sample.lost, sample.closed
FROM (
    SELECT outcome.*,
        array_agg(outcome.step_namespace_id::TEXT || outcome.step_id::TEXT)
            OVER (PARTITION BY outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.asset_namespace_id, outcome.asset_id) AS batch_steps,
        array_agg(outcome.step_namespace_id::TEXT || outcome.step_id::TEXT) FILTER (WHERE NOT outcome.lost AND NOT outcome.closed AND (NOT outcome.optional OR outcome.attempt % 4 = 3))
            OVER (PARTITION BY outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.asset_namespace_id, outcome.asset_id) AS open_steps
    FROM public.sample_step_outcomes outcome
) sample;
COMMENT ON VIEW sample_step_states IS 'Where each sample of the batch of a step stands at that step under a run, with its pass, from not reached to closed, skipped or failed.';
-- When the time of each sample not yet taken at a limited step runs out, the
-- earliest over the limits of the step. A limit counts from the end of the
-- completed run that took the sample at its earlier step, in the last pass. A
-- duration the call hands over but nobody recorded yet gives no instant, since
-- the default would be the wrong one. Neither does one of over a thousand years,
-- which no instant can hold.
CREATE VIEW sample_time_limits WITH (security_invoker = true) AS
SELECT clock.parent_procedure_namespace_id, clock.parent_procedure_id, clock.step_namespace_id, clock.step_id, clock.asset_namespace_id, clock.asset_id,
    to_timestamp(min(extract(epoch FROM clock.ended_at)::DOUBLE PRECISION + clock.seconds)) AS runs_out_at
FROM (
    SELECT sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id, sample.asset_namespace_id, sample.asset_id,
        CASE WHEN earlier.for_each_variable_id IS NULL THEN (
            SELECT max(run.ended_at) FROM public.procedures run
            WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id)
                = (parent.namespace_id, parent.id, earlier.namespace_id, earlier.id) AND run.status_id = 'completed')
        ELSE (
            SELECT max(run.ended_at) FROM public.sample_step_progress progress
            JOIN public.procedures run ON (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id)
                = (progress.parent_procedure_namespace_id, progress.parent_procedure_id, progress.step_namespace_id, progress.step_id) AND run.status_id = 'completed'
            WHERE (progress.parent_procedure_namespace_id, progress.parent_procedure_id, progress.step_namespace_id, progress.step_id, progress.asset_namespace_id, progress.asset_id)
                = (parent.namespace_id, parent.id, earlier.namespace_id, earlier.id, sample.asset_namespace_id, sample.asset_id)
              AND progress.attempt % 4 = 2 AND NOT progress.skipped
              AND (((run.for_each_asset_namespace_id, run.for_each_asset_id) = (sample.asset_namespace_id, sample.asset_id) AND run.iteration = progress.attempt / 4)
                OR (run.for_each_asset_id IS NULL AND EXISTS (
                    SELECT 1 FROM public.procedure_load_samples held
                    WHERE (held.load_resource_namespace_id, held.load_resource_id) = (run.namespace_id, run.id)
                      AND (held.asset_namespace_id, held.asset_id) = (sample.asset_namespace_id, sample.asset_id) AND held.iteration = progress.attempt / 4
                      AND NOT EXISTS (
                          SELECT 1 FROM public.procedure_values current
                          JOIN public.procedure_values corrected ON (corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id)
                              = (current.procedure_namespace_id, current.procedure_id, current.variable_namespace_id, current.variable_id) AND corrected.version > current.version
                          WHERE (current.procedure_namespace_id, current.procedure_id, current.namespace_id, current.id)
                              = (held.load_resource_namespace_id, held.load_resource_id, held.load_namespace_id, held.load_id)))))
        ) END AS ended_at,
        coalesce((
            SELECT stored.float_value FROM public.frame_values frame
            JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id)
            WHERE (frame.procedure_namespace_id, frame.procedure_id, frame.variable_namespace_id, frame.variable_id)
                = (parent.namespace_id, parent.id, time_limit.duration_variable_namespace_id, time_limit.duration_variable_id)
              AND NOT frame.aborted AND frame.status_id <> 'failed'
              AND (frame.sample_asset_id IS NULL OR (frame.sample_asset_namespace_id, frame.sample_asset_id) = (sample.asset_namespace_id, sample.asset_id))
            ORDER BY frame.iteration DESC, frame.version DESC LIMIT 1),
        (
            SELECT declared.default_float FROM public.value_declarations declared
            WHERE (declared.namespace_id, declared.id) = (time_limit.duration_variable_namespace_id, time_limit.duration_variable_id)
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_call_bindings binding
                  WHERE (binding.step_namespace_id, binding.step_id, binding.parent_template_namespace_id, binding.parent_template_id, binding.child_template_namespace_id, binding.child_template_id)
                      = (parent.step_namespace_id, parent.step_id, parent.parent_template_namespace_id, parent.parent_template_id, parent.procedure_template_namespace_id, parent.procedure_template_id)
                    AND (binding.child_variable_namespace_id, binding.child_variable_id) = (declared.namespace_id, declared.id) AND binding.child_direction_id = 'input')
              AND NOT EXISTS (
                  SELECT 1 FROM public.procedure_template_argument_values fixed
                  WHERE (fixed.step_namespace_id, fixed.step_id, fixed.parent_template_namespace_id, fixed.parent_template_id, fixed.child_template_namespace_id, fixed.child_template_id)
                      = (parent.step_namespace_id, parent.step_id, parent.parent_template_namespace_id, parent.parent_template_id, parent.procedure_template_namespace_id, parent.procedure_template_id)
                    AND (fixed.child_variable_namespace_id, fixed.child_variable_id) = (declared.namespace_id, declared.id)))) AS seconds
    FROM public.sample_step_outcomes sample
    JOIN public.procedures parent ON (parent.namespace_id, parent.id) = (sample.parent_procedure_namespace_id, sample.parent_procedure_id)
    JOIN public.procedure_template_step_time_limits time_limit ON (time_limit.parent_template_namespace_id, time_limit.parent_template_id, time_limit.step_namespace_id, time_limit.step_id)
        = (parent.procedure_template_namespace_id, parent.procedure_template_id, sample.step_namespace_id, sample.step_id)
    JOIN public.procedure_template_steps earlier ON (earlier.parent_template_namespace_id, earlier.parent_template_id, earlier.namespace_id, earlier.id)
        = (time_limit.parent_template_namespace_id, time_limit.parent_template_id, time_limit.from_step_namespace_id, time_limit.from_step_id)
    WHERE sample.attempt IN (0, 5) AND NOT sample.failed AND NOT sample.skipped AND NOT sample.lost
) clock
WHERE clock.ended_at IS NOT NULL AND clock.seconds BETWEEN 0 AND 31557600000
GROUP BY clock.parent_procedure_namespace_id, clock.parent_procedure_id, clock.step_namespace_id, clock.step_id, clock.asset_namespace_id, clock.asset_id;
COMMENT ON VIEW sample_time_limits IS 'When the time to start each limited step runs out for each sample, whether that instant is ahead or past. A sample already taken, failed or skipped there has none.';
REVOKE ALL ON sample_step_batch_values, sample_step_batches, sample_step_progress, sample_step_outcomes, sample_step_states, sample_time_limits FROM PUBLIC;
GRANT SELECT ON sample_step_batch_values, sample_step_batches, sample_step_progress, sample_step_outcomes, sample_step_states, sample_time_limits TO aps_writer;
GRANT SELECT ON procedure_step_stops, procedure_stop_reversals TO aps_writer;

-- Whether the step closed under the parent. A step without a flow slot
-- closes with its completed or skipped run, and a step with one once it
-- closed for every binding of the slot that did not fail on the way.
CREATE FUNCTION step_closed(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE WHEN step.flow_slot_id IS NULL AND step.for_each_variable_id IS NULL THEN EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.parent_template_namespace_id, run.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
          AND (run.step_namespace_id, run.step_id) = (step.namespace_id, step.id) AND run.status_id IN ('completed', 'skipped')
    ) WHEN step.for_each_variable_id IS NOT NULL THEN NOT EXISTS (
        SELECT 1 FROM public.sample_step_outcomes sample
        WHERE (sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id)
            = (checked_parent_namespace_id, checked_parent_id, step.namespace_id, step.id) AND NOT sample.lost AND NOT sample.closed
    ) ELSE NOT EXISTS (
        SELECT 1 FROM public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, step.namespace_id, step.id) flowing
        WHERE NOT public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, step.namespace_id, step.id, flowing.namespace_id, flowing.id)
          AND NOT public.binding_closed_at(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, step.namespace_id, step.id, flowing.namespace_id, flowing.id)
    ) END
    FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id)
$$;
ALTER FUNCTION step_closed(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION step_closed(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Whether a predecessor step lets a successor take the parent's binding,
-- NULL for a successor without a flow slot. The predecessor closed for the
-- binding when it flows the binding's slot, or as a whole otherwise. A
-- non-blocking predecessor counts as closed, and an optional predecessor
-- without a run in progress over the binding counts as skipped.
CREATE FUNCTION predecessor_closed_for(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_predecessor_namespace_id UUID, checked_predecessor_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    WITH flowing_assets AS (
        SELECT binding.asset_namespace_id, binding.asset_id
        FROM public.procedure_assets binding
        WHERE (binding.namespace_id, binding.id) = (checked_flowing_namespace_id, checked_flowing_id)
        UNION
        SELECT checked_flowing_namespace_id, checked_flowing_id
    )
    SELECT CASE WHEN flow.shared
            THEN public.binding_closed_at(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, predecessor.namespace_id, predecessor.id, checked_flowing_namespace_id, checked_flowing_id)
            ELSE public.step_closed(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, predecessor.namespace_id, predecessor.id) END
        OR NOT predecessor.blocking
        OR (predecessor.optional AND NOT EXISTS (
            SELECT 1 FROM public.procedures run
            WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.parent_template_namespace_id, run.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
              AND (run.step_namespace_id, run.step_id) = (predecessor.namespace_id, predecessor.id) AND run.status_id = 'in_progress'
              AND (NOT flow.shared OR EXISTS (
                  SELECT 1 FROM flowing_assets asset
                  CROSS JOIN LATERAL (
                      SELECT run.iteration
                      UNION
                      SELECT sample.iteration FROM public.procedure_load_samples sample
                      WHERE (sample.load_resource_namespace_id, sample.load_resource_id) = (run.namespace_id, run.id)
                        AND (sample.asset_namespace_id, sample.asset_id) = (checked_flowing_namespace_id, checked_flowing_id)
                  ) sampled
                  WHERE (checked_flowing_namespace_id, checked_flowing_id, asset.asset_namespace_id, asset.asset_id, sampled.iteration)
                      IN (SELECT * FROM public.run_flow_samples(run.namespace_id, run.id))
              ))
        ))
    FROM public.procedure_template_steps predecessor
    CROSS JOIN LATERAL (SELECT EXISTS (
        SELECT 1 FROM flowing_assets asset
        WHERE (checked_flowing_namespace_id, checked_flowing_id, asset.asset_namespace_id, asset.asset_id)
            IN (SELECT * FROM public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, predecessor.namespace_id, predecessor.id))
    ) AS shared) flow
    WHERE (predecessor.parent_template_namespace_id, predecessor.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (predecessor.namespace_id, predecessor.id) = (checked_predecessor_namespace_id, checked_predecessor_id)
$$;
ALTER FUNCTION predecessor_closed_for(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION predecessor_closed_for(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Why the parent's binding cannot take an iteration of a step with a flow
-- slot, NULL when it can. `failed` when it failed on the way, `iteration`
-- when the previous iteration did not decide again, `predecessor` when a
-- predecessor did not close for it, and, with `whole_batch` on a step
-- waiting for its batch, `batch` when a predecessor did not close for
-- another binding of the slot that did not fail on the way.
CREATE FUNCTION flow_refusal(checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID, checked_iteration BIGINT, whole_batch BOOLEAN) RETURNS TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE
        WHEN public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id, checked_flowing_namespace_id, checked_flowing_id)
            THEN 'failed'
        WHEN checked_iteration > 1 AND NOT EXISTS (
            SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
            WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.parent_template_namespace_id, outcome.parent_template_id) = (checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id)
              AND (outcome.step_namespace_id, outcome.step_id) = (checked_step_namespace_id, checked_step_id)
              AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (SELECT sample.asset_namespace_id, sample.asset_id FROM public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id) sample WHERE (sample.namespace_id, sample.id) = (checked_flowing_namespace_id, checked_flowing_id))
              AND outcome.iteration = checked_iteration - 1 AND loop_decision.outcome_id = 'again'
        ) THEN 'iteration'
        WHEN EXISTS (
            SELECT 1 FROM public.procedure_template_step_edges edge
            WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (edge.successor_step_namespace_id, edge.successor_step_id) = (checked_step_namespace_id, checked_step_id)
              AND NOT public.predecessor_closed_for(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id,
                  checked_flowing_namespace_id, checked_flowing_id)
        ) THEN 'predecessor'
        WHEN whole_batch AND EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            JOIN public.procedure_template_step_edges edge ON (edge.parent_template_namespace_id, edge.parent_template_id, edge.successor_step_namespace_id, edge.successor_step_id) = (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            JOIN LATERAL public.step_flow_samples(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, step.namespace_id, step.id) other ON TRUE
            WHERE (step.parent_template_namespace_id, step.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id) AND step.waits_for_batch
              AND (other.namespace_id, other.id) <> (checked_flowing_namespace_id, checked_flowing_id)
              AND NOT public.binding_failed_through(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, step.namespace_id, step.id, other.namespace_id, other.id)
              AND NOT public.predecessor_closed_for(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id,
                  other.namespace_id, other.id)
        ) THEN 'batch'
    END
$$;
ALTER FUNCTION flow_refusal(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION flow_refusal(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) FROM PUBLIC;

-- Rejects a run taking the parent's binding at its iteration of a step with
-- a flow slot, for the reason `flow_refusal` names.
CREATE FUNCTION require_flow_ready(run_id UUID, checked_parent_namespace_id UUID, checked_parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_flowing_namespace_id UUID, checked_flowing_id UUID, checked_iteration BIGINT, whole_batch BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    refusal TEXT := public.flow_refusal(checked_parent_namespace_id, checked_parent_id, checked_template_namespace_id, checked_template_id, checked_step_namespace_id, checked_step_id,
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
ALTER FUNCTION require_flow_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_flow_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT, BOOLEAN) FROM PUBLIC;

-- Checks every parent binding a run takes through its step's flow slot, for
-- a run starting with `whole_batch` and for a run skipped without it.
CREATE FUNCTION require_run_flow_ready(run_namespace_id UUID, run_id UUID, whole_batch BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    taken_parent_namespace_id UUID;
    taken_parent_id UUID;
    taken_template_namespace_id UUID;
    taken_template_id UUID;
    taken_step_namespace_id UUID;
    taken_step_id UUID;
    taken_iteration BIGINT;
    taken_flowing_namespace_id UUID;
    taken_flowing_id UUID;
BEGIN
    FOR taken_parent_namespace_id, taken_parent_id, taken_template_namespace_id, taken_template_id, taken_step_namespace_id, taken_step_id, taken_iteration,
        taken_flowing_namespace_id, taken_flowing_id IN
        SELECT run.parent_procedure_namespace_id, run.parent_procedure_id, run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id, sample.iteration,
            sample.namespace_id AS flowing_namespace_id, sample.id AS flowing_id
        FROM public.procedures run
        JOIN LATERAL public.run_flow_samples(run.namespace_id, run.id) sample ON TRUE
        WHERE (run.namespace_id, run.id) = (run_namespace_id, run_id)
        ORDER BY sample.namespace_id, sample.id
    LOOP
        PERFORM public.require_flow_ready(run_id, taken_parent_namespace_id, taken_parent_id, taken_template_namespace_id, taken_template_id, taken_step_namespace_id, taken_step_id,
            taken_flowing_namespace_id, taken_flowing_id, taken_iteration, whole_batch);
    END LOOP;
END;
$$;
ALTER FUNCTION require_run_flow_ready(UUID, UUID, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_run_flow_ready(UUID, UUID, BOOLEAN) FROM PUBLIC;

-- Rejects starting a step without a flow slot before each of its
-- predecessors under the same parent closed.
CREATE FUNCTION require_predecessors_closed(procedure_id UUID, parent_namespace_id UUID, parent_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, current_step_namespace_id UUID, current_step_id UUID)
RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_edges edge
        WHERE (edge.parent_template_namespace_id, edge.parent_template_id) = (checked_template_namespace_id, checked_template_id) AND (edge.successor_step_namespace_id, edge.successor_step_id) = (current_step_namespace_id, current_step_id)
          AND NOT public.predecessor_closed_for(parent_namespace_id, parent_id, checked_template_namespace_id, checked_template_id, edge.predecessor_step_namespace_id, edge.predecessor_step_id, NULL, NULL)
    ) THEN
        RAISE EXCEPTION 'procedure % starts before a predecessor step closed', procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_predecessors_closed(UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

GRANT SELECT ON asset_value_inheritances TO aps_writer;
GRANT UPDATE (bound_asset_namespace_id, bound_asset_id) ON public.values TO aps_writer;

-- Whether a model is or descends from the model a declaration names, or from the one a run chose for a declaration typed by a variable.
CREATE FUNCTION satisfies_declared_model(held_model_namespace_id UUID, held_model_id UUID, declaration_owner_namespace_id UUID, declaration_owner_id UUID,
    declaration_namespace_id UUID, declaration_id UUID, run_namespace_id UUID, run_id UUID) RETURNS BOOLEAN LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.value_declarations declaration
        JOIN public.asset_model_ancestors ancestry ON (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = ($1, $2)
        WHERE (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id) = ($3, $4, $5, $6)
          AND ((ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (declaration.asset_model_namespace_id, declaration.asset_model_id)
            OR EXISTS (
                SELECT 1 FROM public.frame_values chosen
                JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                    = (chosen.value_resource_namespace_id, chosen.value_resource_id, chosen.value_namespace_id, chosen.value_id)
                WHERE (chosen.procedure_namespace_id, chosen.procedure_id, chosen.variable_namespace_id, chosen.variable_id)
                      = ($7, $8, declaration.typing_declaration_namespace_id, declaration.typing_declaration_id)
                  AND (stored.bound_asset_model_namespace_id, stored.bound_asset_model_id) = (ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id)
                  AND NOT chosen.aborted
                  AND NOT EXISTS (
                      SELECT 1 FROM public.frame_values later
                      WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                            = (chosen.procedure_namespace_id, chosen.procedure_id, chosen.variable_namespace_id, chosen.variable_id)
                        AND later.version > chosen.version AND NOT later.aborted))))
$$;
ALTER FUNCTION satisfies_declared_model(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION satisfies_declared_model(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Refuses an asset outside the model its run chose for it.
CREATE FUNCTION guard_typed_value_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.value_declarations declaration
        WHERE (declaration.owner_namespace_id, declaration.owner_id) = (NEW.declaration_owner_namespace_id, NEW.declaration_owner_id)
          AND (declaration.namespace_id, declaration.id) = (NEW.declaration_namespace_id, NEW.declaration_id)
          AND declaration.typing_declaration_id IS NOT NULL
    ) AND NOT public.satisfies_declared_model(NEW.bound_asset_model_namespace_id, NEW.bound_asset_model_id, NEW.declaration_owner_namespace_id, NEW.declaration_owner_id,
        NEW.declaration_namespace_id, NEW.declaration_id, NEW.resource_namespace_id, NEW.resource_id) THEN
        RAISE EXCEPTION 'Asset model does not satisfy its declaration' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_typed_value_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_typed_value_model() FROM PUBLIC;
-- Rejects an asset of another model than the one its run chose.
CREATE TRIGGER values_typed_model AFTER INSERT ON public.values
    FOR EACH ROW WHEN (NEW.table_name_id = 'procedure_values'::public.table_kind AND NEW.storage_id = 'asset'::public.value_storage) EXECUTE FUNCTION guard_typed_value_model();

-- Names the asset of a value known by its model, once and while its run is open, and carries the name to the values sharing the asset.
CREATE FUNCTION fill_value_asset() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF OLD.bound_asset_id IS NOT NULL THEN
        RAISE EXCEPTION 'Asset value already names its asset' USING ERRCODE = 'check_violation';
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.resource_namespace_id, NEW.resource_id);
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.namespace_id, run.id) = (NEW.resource_namespace_id, NEW.resource_id) AND run.status_id IN ('completed', 'aborted', 'skipped', 'failed')
    ) AND NOT EXISTS (
        SELECT 1 FROM public.asset_value_inheritances shared
        JOIN public.values relative ON (relative.bound_asset_namespace_id, relative.bound_asset_id) = (NEW.bound_asset_namespace_id, NEW.bound_asset_id)
            AND (((shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id) = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
                AND (relative.resource_namespace_id, relative.resource_id, relative.namespace_id, relative.id)
                    = (shared.parent_resource_namespace_id, shared.parent_resource_id, shared.parent_value_namespace_id, shared.parent_value_id))
              OR ((shared.parent_resource_namespace_id, shared.parent_resource_id, shared.parent_value_namespace_id, shared.parent_value_id)
                    = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
                AND (relative.resource_namespace_id, relative.resource_id, relative.namespace_id, relative.id)
                    = (shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id)))
    ) THEN
        RAISE EXCEPTION 'Asset is filled only while its run is open' USING ERRCODE = 'check_violation';
    END IF;
    UPDATE public.values stored SET bound_asset_namespace_id = NEW.bound_asset_namespace_id, bound_asset_id = NEW.bound_asset_id
        FROM public.asset_value_inheritances shared
        WHERE (shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id) = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
          AND (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
              = (shared.parent_resource_namespace_id, shared.parent_resource_id, shared.parent_value_namespace_id, shared.parent_value_id)
          AND stored.bound_asset_id IS NULL;
    UPDATE public.values stored SET bound_asset_namespace_id = NEW.bound_asset_namespace_id, bound_asset_id = NEW.bound_asset_id
        FROM public.asset_value_inheritances shared
        WHERE (shared.parent_resource_namespace_id, shared.parent_resource_id, shared.parent_value_namespace_id, shared.parent_value_id)
              = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
          AND (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
              = (shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id)
          AND stored.bound_asset_id IS NULL;
    IF EXISTS (
        SELECT 1 FROM public.asset_value_inheritances shared
        JOIN public.values parent ON (parent.resource_namespace_id, parent.resource_id, parent.namespace_id, parent.id)
            = (shared.parent_resource_namespace_id, shared.parent_resource_id, shared.parent_value_namespace_id, shared.parent_value_id)
        WHERE (shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id) = (NEW.resource_namespace_id, NEW.resource_id, NEW.namespace_id, NEW.id)
          AND (parent.bound_asset_namespace_id, parent.bound_asset_id) IS DISTINCT FROM (NEW.bound_asset_namespace_id, NEW.bound_asset_id)
    ) THEN
        RAISE EXCEPTION 'Inherited value holds another asset' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION fill_value_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION fill_value_asset() FROM PUBLIC;
-- Rejects a second name and a name given to a closed run, and shares the name with the runs that hold the same asset.
CREATE TRIGGER values_fill AFTER UPDATE OF bound_asset_namespace_id, bound_asset_id ON public.values
    FOR EACH ROW WHEN (NEW.table_name_id = 'procedure_values'::public.table_kind
        AND (OLD.bound_asset_namespace_id, OLD.bound_asset_id) IS DISTINCT FROM (NEW.bound_asset_namespace_id, NEW.bound_asset_id)) EXECUTE FUNCTION fill_value_asset();

-- Refuses an inheritance from outside the frame of the caller, and one between values that hold no common asset or whose roles do not fit.
CREATE FUNCTION guard_asset_value_inheritance() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    child public.values%ROWTYPE;
    parent public.values%ROWTYPE;
    caller_namespace_id UUID;
    caller_id UUID;
BEGIN
    SELECT run.parent_procedure_namespace_id, run.parent_procedure_id INTO caller_namespace_id, caller_id
        FROM public.procedures run WHERE (run.namespace_id, run.id) = (NEW.resource_namespace_id, NEW.resource_id);
    IF caller_id IS NOT NULL THEN
        PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, caller_namespace_id, caller_id);
    END IF;
    SELECT * INTO child FROM public.values stored
        WHERE (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id) = (NEW.resource_namespace_id, NEW.resource_id, NEW.value_namespace_id, NEW.value_id);
    SELECT * INTO parent FROM public.values stored
        WHERE (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (NEW.parent_resource_namespace_id, NEW.parent_resource_id, NEW.parent_value_namespace_id, NEW.parent_value_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.frame_values held
        WHERE (held.procedure_namespace_id, held.procedure_id) = (caller_namespace_id, caller_id)
          AND (held.value_resource_namespace_id, held.value_resource_id, held.value_namespace_id, held.value_id)
              = (NEW.parent_resource_namespace_id, NEW.parent_resource_id, NEW.parent_value_namespace_id, NEW.parent_value_id)
    ) THEN
        RAISE EXCEPTION 'Inherited value is outside the frame of the caller' USING ERRCODE = 'check_violation';
    END IF;
    IF child.storage_id = 'asset'::public.value_storage AND parent.storage_id = 'asset'::public.value_storage THEN
        IF (child.bound_asset_model_namespace_id, child.bound_asset_model_id) IS DISTINCT FROM (parent.bound_asset_model_namespace_id, parent.bound_asset_model_id) THEN
            RAISE EXCEPTION 'Inherited value holds another model' USING ERRCODE = 'check_violation';
        END IF;
        IF (child.bound_asset_namespace_id, child.bound_asset_id) IS DISTINCT FROM (parent.bound_asset_namespace_id, parent.bound_asset_id) THEN
            RAISE EXCEPTION 'Inherited value holds another asset' USING ERRCODE = 'check_violation';
        END IF;
        IF NOT EXISTS (
            SELECT 1 FROM public.frame_values held
            JOIN public.value_declarations declaration ON (declaration.namespace_id, declaration.id) = (held.variable_namespace_id, held.variable_id)
            JOIN public.slot_role_pairs allowed ON (allowed.child_role_id, allowed.parent_role_id) = (child.role_id, declaration.role_id)
            WHERE (held.procedure_namespace_id, held.procedure_id) = (caller_namespace_id, caller_id)
              AND (held.value_resource_namespace_id, held.value_resource_id, held.value_namespace_id, held.value_id)
                  = (NEW.parent_resource_namespace_id, NEW.parent_resource_id, NEW.parent_value_namespace_id, NEW.parent_value_id)
        ) THEN
            RAISE EXCEPTION 'Inherited value has an incompatible role' USING ERRCODE = 'check_violation';
        END IF;
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_asset_value_inheritance() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_asset_value_inheritance() FROM PUBLIC;
-- Rejects an inheritance the frame of the caller does not hold.
CREATE TRIGGER asset_value_inheritances_guard AFTER INSERT ON asset_value_inheritances
    FOR EACH ROW EXECUTE FUNCTION guard_asset_value_inheritance();

-- Refuses a second current value naming one asset as produced. A run that was aborted or failed produced nothing, and an inherited value is the product of its caller.
CREATE FUNCTION check_produced_once() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_asset(NEW.bound_asset_namespace_id, NEW.bound_asset_id);
    IF (
        SELECT count(*) FROM public.values stored
        JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
            = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
        JOIN public.procedures run ON (run.namespace_id, run.id) = (recorded.procedure_namespace_id, recorded.procedure_id)
        WHERE (stored.bound_asset_namespace_id, stored.bound_asset_id) = (NEW.bound_asset_namespace_id, NEW.bound_asset_id)
          AND stored.role_id = 'produced' AND run.status_id NOT IN ('aborted', 'failed')
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values later
              WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
          AND NOT EXISTS (
              SELECT 1 FROM public.asset_value_inheritances shared
              WHERE (shared.resource_namespace_id, shared.resource_id, shared.value_namespace_id, shared.value_id)
                    = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id))
    ) > 1 THEN
        RAISE EXCEPTION 'Asset is produced by another value' USING ERRCODE = 'unique_violation', CONSTRAINT = 'values_produced_once';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_produced_once() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_produced_once() FROM PUBLIC;
-- Rejects a transaction that leaves one asset produced twice.
CREATE CONSTRAINT TRIGGER values_produced_once AFTER INSERT OR UPDATE OF bound_asset_namespace_id, bound_asset_id ON public.values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.table_name_id = 'procedure_values'::public.table_kind AND NEW.role_id = 'produced' AND NEW.bound_asset_id IS NOT NULL) EXECUTE FUNCTION check_produced_once();

-- Refuses a run that ends completed while a value demanding its asset holds a model alone.
CREATE FUNCTION check_required_assets() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_values recorded
        JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (stored.declaration_owner_namespace_id, stored.declaration_owner_id, stored.declaration_namespace_id, stored.declaration_id)
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (NEW.namespace_id, NEW.id)
          AND declaration.requires_asset AND stored.bound_asset_id IS NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values later
              WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
    ) THEN
        RAISE EXCEPTION 'Asset variable requires its asset' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_required_assets() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_required_assets() FROM PUBLIC;
-- Rejects a completion that leaves a demanded asset unnamed.
CREATE CONSTRAINT TRIGGER procedures_required_assets AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_required_assets();

-- Refuses an element of another model than its collection declares, one added to a recorded collection, and a new sample once a step waiting for the batch started.
CREATE FUNCTION guard_collection_element() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.values collection
        JOIN public.assets asset ON (asset.namespace_id, asset.id) = (NEW.asset_namespace_id, NEW.asset_id)
        WHERE (collection.resource_namespace_id, collection.resource_id, collection.namespace_id, collection.id)
              = (NEW.collection_resource_namespace_id, NEW.collection_resource_id, NEW.collection_namespace_id, NEW.collection_id)
          AND NOT public.satisfies_declared_model(asset.model_namespace_id, asset.model_id, collection.declaration_owner_namespace_id, collection.declaration_owner_id,
              collection.declaration_namespace_id, collection.declaration_id, collection.resource_namespace_id, collection.resource_id)
    ) THEN
        RAISE EXCEPTION 'Collection element has incompatible model' USING ERRCODE = 'check_violation';
    END IF;
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.collection_resource_namespace_id, NEW.collection_resource_id);
    IF EXISTS (
        SELECT 1 FROM public.procedure_values recorded
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
              = (NEW.collection_resource_namespace_id, NEW.collection_resource_id, NEW.collection_namespace_id, NEW.collection_id) AND recorded.recorded_at < now()
    ) THEN
        RAISE EXCEPTION 'Recorded collections require a new version' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.values collection
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (collection.declaration_owner_namespace_id, collection.declaration_owner_id, collection.declaration_namespace_id, collection.declaration_id)
        WHERE (collection.resource_namespace_id, collection.resource_id, collection.namespace_id, collection.id)
              = (NEW.collection_resource_namespace_id, NEW.collection_resource_id, NEW.collection_namespace_id, NEW.collection_id)
          AND declaration.maximum_count::BIGINT < (
              SELECT count(*) FROM public.asset_collection_elements listed
              WHERE (listed.collection_resource_namespace_id, listed.collection_resource_id, listed.collection_namespace_id, listed.collection_id)
                    = (collection.resource_namespace_id, collection.resource_id, collection.namespace_id, collection.id))
    ) THEN
        RAISE EXCEPTION 'Collection cardinality does not satisfy its declaration' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_values recorded
        JOIN public.procedures run ON (run.parent_procedure_namespace_id, run.parent_procedure_id) = (recorded.procedure_namespace_id, recorded.procedure_id)
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            = (run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id)
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
              = (NEW.collection_resource_namespace_id, NEW.collection_resource_id, NEW.collection_namespace_id, NEW.collection_id)
          AND recorded.version > 1 AND run.started_at IS NOT NULL AND step.waits_for_batch
          AND (step.for_each_variable_namespace_id, step.for_each_variable_id) = (recorded.variable_namespace_id, recorded.variable_id)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values earlier
              JOIN public.asset_collection_elements listed ON (listed.collection_resource_namespace_id, listed.collection_resource_id, listed.collection_namespace_id, listed.collection_id)
                  = (earlier.procedure_namespace_id, earlier.procedure_id, earlier.namespace_id, earlier.id)
              WHERE (earlier.procedure_namespace_id, earlier.procedure_id, earlier.variable_namespace_id, earlier.variable_id, earlier.version)
                    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id, recorded.version - 1)
                AND (listed.asset_namespace_id, listed.asset_id) = (NEW.asset_namespace_id, NEW.asset_id))
    ) THEN
        RAISE EXCEPTION 'Batch step already started' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION guard_collection_element() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_collection_element() FROM PUBLIC;
-- Rejects an element its collection cannot take.
CREATE TRIGGER asset_collection_elements_guard AFTER INSERT ON asset_collection_elements
    FOR EACH ROW EXECUTE FUNCTION guard_collection_element();

-- Refuses a run taking a sample the step cannot take at that pass. Called before the row is stored, so that it does not count as an attempt itself.
CREATE FUNCTION require_sample_ready(run_id UUID, checked_parent_namespace_id UUID, checked_parent_id UUID, checked_step_namespace_id UUID, checked_step_id UUID,
    checked_template_namespace_id UUID, checked_template_id UUID, checked_asset_namespace_id UUID, checked_asset_id UUID, checked_pass BIGINT) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp SET jit = off SET plan_cache_mode = force_generic_plan AS $$
DECLARE
    situation TEXT;
    next_pass BIGINT;
    left_flow BOOLEAN;
BEGIN
    SELECT state.situation_id, state.iteration + (CASE state.situation_id WHEN 'S4' THEN 1 ELSE 0 END)::BIGINT, state.lost INTO situation, next_pass, left_flow
    FROM public.sample_step_states state
    WHERE (state.parent_procedure_namespace_id, state.parent_procedure_id, state.step_namespace_id, state.step_id, state.asset_namespace_id, state.asset_id)
        = (checked_parent_namespace_id, checked_parent_id, checked_step_namespace_id, checked_step_id, checked_asset_namespace_id, checked_asset_id);
    IF situation IS NULL THEN
        RAISE EXCEPTION 'For each run requires its parent collection element' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S0' AND left_flow THEN
        IF EXISTS (SELECT 1 FROM public.procedure_template_failure_steps answer
            WHERE (answer.failure_step_namespace_id, answer.failure_step_id) = (checked_step_namespace_id, checked_step_id)) THEN
            RAISE EXCEPTION 'Sample failed at no step this step answers' USING ERRCODE = 'check_violation';
        END IF;
        RAISE EXCEPTION 'Sample failed at a predecessor step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S0' THEN
        RAISE EXCEPTION 'procedure % takes a sample before a predecessor step closed for it', run_id USING ERRCODE = 'check_violation';
    ELSIF situation = 'S2' THEN
        RAISE EXCEPTION 'Sample is already in a run of this step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S3' THEN
        RAISE EXCEPTION 'Sample awaits its decision at this step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S5' THEN
        RAISE EXCEPTION 'Sample is closed at this step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S7' THEN
        RAISE EXCEPTION 'Sample skipped at this step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S8' THEN
        RAISE EXCEPTION 'Sample failed at this step' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_step_alternatives other
        WHERE (other.step_namespace_id, other.step_id) = (checked_step_namespace_id, checked_step_id)
          AND (other.child_template_namespace_id, other.child_template_id) <> (checked_template_namespace_id, checked_template_id)
    ) AND NOT EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_branch_decisions branch ON (branch.namespace_id, branch.id) = (decision.namespace_id, decision.id)
        WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
                = (checked_parent_namespace_id, checked_parent_id, checked_step_namespace_id, checked_step_id, checked_asset_namespace_id, checked_asset_id)
          AND (branch.chosen_template_namespace_id, branch.chosen_template_id) = (checked_template_namespace_id, checked_template_id)
    ) THEN
        RAISE EXCEPTION 'procedure % takes a sample through an alternative step without its branch decision', run_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_call_bindings taken
        JOIN public.value_declarations needed ON (needed.owner_namespace_id, needed.owner_id, needed.namespace_id, needed.id)
            = (taken.child_template_namespace_id, taken.child_template_id, taken.child_variable_namespace_id, taken.child_variable_id) AND NOT needed.nullable
        WHERE (taken.step_namespace_id, taken.step_id, taken.child_template_namespace_id, taken.child_template_id)
                = (checked_step_namespace_id, checked_step_id, checked_template_namespace_id, checked_template_id)
          AND taken.child_direction_id = 'input' AND taken.child_value_kind_id = 'asset' AND taken.parent_value_kind_id = 'asset'
          AND EXISTS (
              SELECT 1 FROM public.procedure_template_call_bindings given
              WHERE (given.parent_template_namespace_id, given.parent_template_id, given.parent_variable_namespace_id, given.parent_variable_id)
                    = (taken.parent_template_namespace_id, taken.parent_template_id, taken.parent_variable_namespace_id, taken.parent_variable_id)
                AND given.child_direction_id = 'output'
                AND (given.step_namespace_id, given.step_id) IN (
                    SELECT decision.step_namespace_id, decision.step_id FROM public.procedure_decisions decision
                    WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
                            = (checked_parent_namespace_id, checked_parent_id, checked_asset_namespace_id, checked_asset_id)
                      AND decision.decision_kind_id = 'skip'))
          AND NOT EXISTS (
              SELECT 1 FROM public.frame_values held
              WHERE (held.procedure_namespace_id, held.procedure_id, held.variable_namespace_id, held.variable_id)
                    = (checked_parent_namespace_id, checked_parent_id, taken.parent_variable_namespace_id, taken.parent_variable_id)
                AND NOT held.aborted AND held.status_id <> 'failed'
                AND (held.sample_asset_id IS NULL OR (held.sample_asset_namespace_id, held.sample_asset_id) = (checked_asset_namespace_id, checked_asset_id)))
    ) THEN
        RAISE EXCEPTION 'Sample lacks the asset of a skipped step' USING ERRCODE = 'check_violation';
    END IF;
    IF checked_pass <> next_pass THEN
        RAISE EXCEPTION 'procedure % takes a sample at pass % of step %, whose next pass is %', run_id, checked_pass, checked_step_id, next_pass USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (SELECT 1 FROM public.procedure_template_steps step WHERE (step.namespace_id, step.id) = (checked_step_namespace_id, checked_step_id) AND step.waits_for_batch) THEN
        IF EXISTS (
            SELECT 1 FROM public.sample_step_states other
            WHERE (other.parent_procedure_namespace_id, other.parent_procedure_id, other.step_namespace_id, other.step_id)
                    = (checked_parent_namespace_id, checked_parent_id, checked_step_namespace_id, checked_step_id)
              AND other.situation_id = 'S0' AND NOT other.lost
        ) THEN
            RAISE EXCEPTION 'procedure % takes a sample before every sample of its batch closed at the predecessor steps', run_id USING ERRCODE = 'check_violation';
        END IF;
    END IF;
END;
$$;
ALTER FUNCTION require_sample_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_sample_ready(UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, UUID, BIGINT) FROM PUBLIC;

-- Checks the samples of a run when it starts.
CREATE FUNCTION guard_run_samples() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    held_asset_namespace_id UUID;
    held_asset_id UUID;
    held_pass BIGINT;
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    IF NEW.for_each_asset_id IS NOT NULL THEN
        PERFORM public.require_sample_ready(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
            NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.for_each_asset_namespace_id, NEW.for_each_asset_id, NEW.iteration);
        RETURN NEW;
    END IF;
    FOR held_asset_namespace_id, held_asset_id, held_pass IN
        SELECT held.asset_namespace_id, held.asset_id, held.iteration
        FROM public.procedure_load_samples held
        JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
            = (held.load_resource_namespace_id, held.load_resource_id, held.load_namespace_id, held.load_id)
        WHERE (held.load_resource_namespace_id, held.load_resource_id) = (NEW.namespace_id, NEW.id)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values later
              WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
        ORDER BY held.asset_namespace_id, held.asset_id
    LOOP
        PERFORM public.require_sample_ready(NEW.id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id,
            NEW.procedure_template_namespace_id, NEW.procedure_template_id, held_asset_namespace_id, held_asset_id, held_pass);
    END LOOP;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_run_samples() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_run_samples() FROM PUBLIC;
-- Refuses inserting a run in progress over a sample its step cannot take.
CREATE TRIGGER procedures_samples BEFORE INSERT ON procedures
    FOR EACH ROW WHEN (NEW.status_id = 'in_progress' AND NEW.for_each_asset_id IS NOT NULL) EXECUTE FUNCTION guard_run_samples();
-- Refuses starting a planned run over a sample its step cannot take.
CREATE TRIGGER procedures_samples_start BEFORE UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id = 'planned' AND NEW.status_id = 'in_progress' AND NEW.step_id IS NOT NULL) EXECUTE FUNCTION guard_run_samples();

-- Checks a sample of a load against its run, its batch and, once the run started, its situation at the step.
CREATE FUNCTION guard_load_sample() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    run public.procedures;
BEGIN
    SELECT * INTO run FROM public.procedures loaded WHERE (loaded.namespace_id, loaded.id) = (NEW.load_resource_namespace_id, NEW.load_resource_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_values recorded
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            = (run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id)
        JOIN public.procedure_template_call_bindings binding ON (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
                = (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            AND (binding.child_template_namespace_id, binding.child_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
                = (run.procedure_template_namespace_id, run.procedure_template_id, step.for_each_variable_namespace_id, step.for_each_variable_id)
            AND (binding.child_variable_namespace_id, binding.child_variable_id) = (recorded.variable_namespace_id, recorded.variable_id)
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
            = (NEW.load_resource_namespace_id, NEW.load_resource_id, NEW.load_namespace_id, NEW.load_id) AND run.for_each_asset_id IS NULL
    ) THEN
        RAISE EXCEPTION 'Load is not the bound input of a run of this step' USING ERRCODE = 'check_violation';
    END IF;
    IF run.iteration <> 1 THEN
        RAISE EXCEPTION 'Run of a load holds no pass of its own' USING ERRCODE = 'check_violation';
    END IF;
    PERFORM public.lock_procedure(run.organization_namespace_id, run.organization_id, run.parent_procedure_namespace_id, run.parent_procedure_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        JOIN public.sample_step_batch_values batch ON (batch.variable_namespace_id, batch.variable_id) = (step.for_each_variable_namespace_id, step.for_each_variable_id)
        WHERE (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
          AND (batch.procedure_namespace_id, batch.procedure_id) = (run.parent_procedure_namespace_id, run.parent_procedure_id)
          AND (batch.value_namespace_id, batch.value_id) = (NEW.batch_namespace_id, NEW.batch_id)
    ) THEN
        RAISE EXCEPTION 'Load sample comes from another batch than its step iterates' USING ERRCODE = 'check_violation';
    END IF;
    IF run.status_id = 'in_progress' THEN
        PERFORM public.require_sample_ready(run.id, run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id,
            run.procedure_template_namespace_id, run.procedure_template_id, NEW.asset_namespace_id, NEW.asset_id, NEW.iteration);
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_load_sample() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_load_sample() FROM PUBLIC;
-- Refuses a sample its load, batch or step does not take.
CREATE TRIGGER procedure_load_samples_guard BEFORE INSERT ON procedure_load_samples
    FOR EACH ROW EXECUTE FUNCTION guard_load_sample();

-- Refuses a run of a step with a `for each` that names no sample although its template takes one.
CREATE FUNCTION check_run_sample() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            = (run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id)
        JOIN public.procedure_template_call_bindings binding ON (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
                = (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            AND (binding.child_template_namespace_id, binding.child_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
                = (run.procedure_template_namespace_id, run.procedure_template_id, step.for_each_variable_namespace_id, step.for_each_variable_id)
        WHERE (run.namespace_id, run.id) = (NEW.namespace_id, NEW.id) AND (run.for_each_asset_id IS NULL) = (binding.child_value_kind_id = 'asset')
    ) THEN
        RAISE EXCEPTION 'For each run requires its parent collection element' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_run_sample() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_run_sample() FROM PUBLIC;
-- Rejects at commit a run without the sample its template takes.
CREATE CONSTRAINT TRIGGER procedures_run_sample AFTER INSERT ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.step_id IS NOT NULL) EXECUTE FUNCTION check_run_sample();

-- Counts what each collection of a completed run holds, added assets included and samples failed at that pass left out, against its minimum.
CREATE FUNCTION check_collection_minimum() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    short_fails BOOLEAN;
BEGIN
    SELECT bool_or(declaration.shortfall_fails) INTO short_fails
    FROM public.procedure_values recorded
    JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
        = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
    JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
        = (stored.declaration_owner_namespace_id, stored.declaration_owner_id, stored.declaration_namespace_id, stored.declaration_id)
    WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (NEW.namespace_id, NEW.id)
      AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values later
              WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
      AND (declaration.shortfall_fails OR NOT EXISTS (
          SELECT 1 FROM public.value_deviations deviation
          WHERE (deviation.resource_namespace_id, deviation.resource_id, deviation.value_namespace_id, deviation.value_id)
              = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)))
      AND declaration.minimum_count::BIGINT > (
          SELECT count(*) FROM public.asset_collection_elements element
          WHERE (element.collection_resource_namespace_id, element.collection_resource_id, element.collection_namespace_id, element.collection_id)
              = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            AND NOT EXISTS (
                SELECT 1 FROM public.procedure_decisions decision
                LEFT JOIN public.procedure_failure_decisions failure ON (failure.namespace_id, failure.id) = (decision.namespace_id, decision.id)
                LEFT JOIN public.procedure_loop_decisions looped ON (looped.namespace_id, looped.id) = (decision.namespace_id, decision.id)
                WHERE (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
                        = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id, element.asset_namespace_id, element.asset_id)
                  AND decision.iteration IN (
                      SELECT held.iteration FROM public.procedure_load_samples held
                      WHERE (held.load_namespace_id, held.load_id, held.load_resource_namespace_id, held.load_resource_id, held.asset_namespace_id, held.asset_id)
                          = (element.collection_namespace_id, element.collection_id, element.collection_resource_namespace_id, element.collection_resource_id, element.asset_namespace_id, element.asset_id))
                  AND (failure.failed OR looped.outcome_id = 'failed')));
    IF short_fails THEN
        RAISE EXCEPTION 'Load below its minimum count fails its run' USING ERRCODE = 'check_violation';
    ELSIF NOT short_fails THEN
        RAISE EXCEPTION 'Load below its minimum count needs a deviation' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_collection_minimum() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_collection_minimum() FROM PUBLIC;
GRANT SELECT ON value_deviations TO aps_writer;
-- Rejects at commit a completed run left with fewer assets than a collection of it needs.
CREATE CONSTRAINT TRIGGER procedures_collection_minimum AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_collection_minimum();

-- Refuses a version of a collection that leaves out a sample with a run, a load, a decision or a stop.
CREATE FUNCTION check_collection_history() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF EXISTS (
        SELECT 1 FROM public.procedure_values earlier
        JOIN public.asset_collection_elements dropped ON (dropped.collection_resource_namespace_id, dropped.collection_resource_id, dropped.collection_namespace_id, dropped.collection_id)
            = (earlier.procedure_namespace_id, earlier.procedure_id, earlier.namespace_id, earlier.id)
        WHERE (earlier.procedure_namespace_id, earlier.procedure_id, earlier.variable_namespace_id, earlier.variable_id, earlier.version)
              = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id, NEW.version - 1)
          AND NOT EXISTS (
              SELECT 1 FROM public.asset_collection_elements kept
              WHERE (kept.collection_resource_namespace_id, kept.collection_resource_id, kept.collection_namespace_id, kept.collection_id)
                    = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.namespace_id, NEW.id)
                AND (kept.asset_namespace_id, kept.asset_id) = (dropped.asset_namespace_id, dropped.asset_id))
          AND (EXISTS (
                  SELECT 1 FROM public.procedures run
                  JOIN public.procedure_values batch ON (batch.procedure_namespace_id, batch.procedure_id, batch.namespace_id, batch.id)
                      = (run.parent_procedure_namespace_id, run.parent_procedure_id, run.for_each_value_namespace_id, run.for_each_value_id)
                  WHERE (batch.procedure_namespace_id, batch.procedure_id, batch.variable_namespace_id, batch.variable_id)
                          = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id)
                    AND (run.for_each_asset_namespace_id, run.for_each_asset_id) = (dropped.asset_namespace_id, dropped.asset_id))
              OR EXISTS (
                  SELECT 1 FROM public.procedure_load_samples loaded
                  JOIN public.procedure_values batch ON (batch.procedure_namespace_id, batch.procedure_id, batch.namespace_id, batch.id)
                      = (loaded.batch_resource_namespace_id, loaded.batch_resource_id, loaded.batch_namespace_id, loaded.batch_id)
                  WHERE (batch.procedure_namespace_id, batch.procedure_id, batch.variable_namespace_id, batch.variable_id)
                          = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id)
                    AND (loaded.asset_namespace_id, loaded.asset_id) = (dropped.asset_namespace_id, dropped.asset_id))
              OR EXISTS (
                  SELECT 1 FROM public.procedure_decisions decision
                  JOIN public.procedure_values batch ON (batch.procedure_namespace_id, batch.procedure_id, batch.namespace_id, batch.id)
                      = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.for_each_value_namespace_id, decision.for_each_value_id)
                  WHERE (batch.procedure_namespace_id, batch.procedure_id, batch.variable_namespace_id, batch.variable_id)
                          = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id)
                    AND (decision.for_each_asset_namespace_id, decision.for_each_asset_id) = (dropped.asset_namespace_id, dropped.asset_id))
              OR EXISTS (
                  SELECT 1 FROM public.procedure_step_stop_samples stopped
                  JOIN public.procedure_values batch ON (batch.procedure_namespace_id, batch.procedure_id, batch.namespace_id, batch.id)
                      = (stopped.parent_procedure_namespace_id, stopped.parent_procedure_id, stopped.for_each_value_namespace_id, stopped.for_each_value_id)
                  WHERE (batch.procedure_namespace_id, batch.procedure_id, batch.variable_namespace_id, batch.variable_id)
                          = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id)
                    AND (stopped.asset_namespace_id, stopped.asset_id) = (dropped.asset_namespace_id, dropped.asset_id)))
    ) THEN
        RAISE EXCEPTION 'Sample has a history in this run' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
GRANT SELECT ON procedure_step_stop_samples TO aps_writer;
ALTER FUNCTION check_collection_history() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_collection_history() FROM PUBLIC;
-- Rejects a version of a batch that drops a sample a run already worked on.
CREATE CONSTRAINT TRIGGER procedure_values_collection_history AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.version > 1) EXECUTE FUNCTION check_collection_history();

GRANT SELECT ON procedure_value_corrections, procedure_decision_evaluations, procedure_decision_evaluation_inputs TO aps_writer;

-- Refuses a binding of a variable its run does not record itself, or of a value in other units.
CREATE FUNCTION guard_bound_value() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.procedure_namespace_id, NEW.procedure_id);
    IF NOT EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_template_variables variable ON (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
            = (run.procedure_template_namespace_id, run.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id)
        WHERE (run.namespace_id, run.id) = (NEW.procedure_namespace_id, NEW.procedure_id) AND variable.previous_of_variable_id IS NULL
          AND (variable.direction_id = 'local' OR (variable.direction_id = 'input' AND run.parent_procedure_id IS NULL))
    ) OR EXISTS (
        SELECT 1 FROM public.procedure_template_call_bindings binding
        WHERE (binding.parent_template_namespace_id, binding.parent_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
              = (NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id) AND binding.child_direction_id = 'output'
    ) OR EXISTS (
        SELECT 1 FROM public.procedure_template_derived_variables derived
        WHERE (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
              = (NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id)
    ) OR EXISTS (
        SELECT 1 FROM public.procedure_template_property_variables property
        WHERE (property.resource_namespace_id, property.resource_id, property.variable_namespace_id, property.variable_id)
              = (NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id)
    ) THEN
        RAISE EXCEPTION 'Bound variable is not one its run records' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.value_declarations taking
        JOIN public.value_declarations source ON (source.owner_namespace_id, source.owner_id, source.namespace_id, source.id)
            = (NEW.source_procedure_template_namespace_id, NEW.source_procedure_template_id, NEW.source_variable_namespace_id, NEW.source_variable_id)
        WHERE (taking.owner_namespace_id, taking.owner_id, taking.namespace_id, taking.id)
              = (NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id)
          AND source.value_kind_id NOT IN ('asset', 'asset_model', 'asset_collection')
          AND (taking.value_kind_id <> source.value_kind_id OR taking.quantity_kind_id <> source.quantity_kind_id
            OR (taking.value_kind_id = 'number' AND public.ucum_is_commensurable(coalesce(taking.unit, '1'), coalesce(source.unit, '1')) IS NOT TRUE))
    ) THEN
        RAISE EXCEPTION 'Bound value kinds differ' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_bound_value() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_bound_value() FROM PUBLIC;
GRANT SELECT ON procedure_bound_values TO aps_writer;
-- Rejects a binding of a variable its run does not record, or of another kind of value. It locks the run for the check below.
CREATE TRIGGER procedure_bound_values_guard BEFORE INSERT ON procedure_bound_values
    FOR EACH ROW EXECUTE FUNCTION guard_bound_value();

-- Rejects a binding its two runs do not allow. It runs as the writer, who reads both, so a device checks it too.
CREATE FUNCTION guard_bound_runs() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        WHERE (run.namespace_id, run.id) = (NEW.procedure_namespace_id, NEW.procedure_id) AND run.status_id IN ('completed', 'aborted', 'skipped', 'failed')
    ) THEN
        RAISE EXCEPTION 'Closed frame does not accept this variable' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_values own
        WHERE (own.procedure_namespace_id, own.procedure_id, own.variable_namespace_id, own.variable_id)
              = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id)
    ) THEN
        RAISE EXCEPTION 'Bound variable is not one its run records' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_values source
        JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (source.procedure_namespace_id, source.procedure_id, source.namespace_id, source.id)
        WHERE (source.procedure_namespace_id, source.procedure_id, source.variable_namespace_id, source.variable_id)
              = (NEW.source_procedure_namespace_id, NEW.source_procedure_id, NEW.source_variable_namespace_id, NEW.source_variable_id)
          AND stored.value_kind_id IN ('asset', 'asset_model', 'asset_collection')
    ) THEN
        RAISE EXCEPTION 'Bound value cannot be an asset' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedures source
        JOIN public.procedures run ON (run.namespace_id, run.id) = (NEW.procedure_namespace_id, NEW.procedure_id)
        WHERE (source.namespace_id, source.id) = (NEW.source_procedure_namespace_id, NEW.source_procedure_id) AND source.status_id = 'completed'
          AND (source.root_procedure_namespace_id, source.root_procedure_id) <> (run.root_procedure_namespace_id, run.root_procedure_id)
    ) THEN
        RAISE EXCEPTION 'Bound value needs a completed run of another root procedure' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_values source
        WHERE (source.procedure_namespace_id, source.procedure_id, source.variable_namespace_id, source.variable_id)
              = (NEW.source_procedure_namespace_id, NEW.source_procedure_id, NEW.source_variable_namespace_id, NEW.source_variable_id)
    ) THEN
        RAISE EXCEPTION 'Bound value source holds no value' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.version > 1 AND NOT EXISTS (
        SELECT 1 FROM public.procedure_bound_values previous
        WHERE (previous.procedure_namespace_id, previous.procedure_id, previous.variable_namespace_id, previous.variable_id, previous.version)
              = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id, NEW.version - 1)
    ) THEN
        RAISE EXCEPTION 'Version follows no previous version' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a binding in a closed run, of an asset, of no value, of a run still open or under the same root, after an own value, or out of order.
CREATE TRIGGER procedure_bound_values_runs BEFORE INSERT ON procedure_bound_values
    FOR EACH ROW EXECUTE FUNCTION guard_bound_runs();

-- Refuses a version of a value that skips one, and one without the correction that explains it.
CREATE FUNCTION check_value_correction() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.procedure_values stored
        WHERE (stored.procedure_namespace_id, stored.procedure_id, stored.namespace_id, stored.id) = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.namespace_id, NEW.id)) THEN
        RETURN NULL;
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_values previous
        WHERE (previous.procedure_namespace_id, previous.procedure_id, previous.variable_namespace_id, previous.variable_id, previous.iteration, previous.version)
            = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id, NEW.iteration, NEW.version - 1)
    ) THEN
        RAISE EXCEPTION 'Version follows no previous version' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_value_corrections correction
        WHERE (correction.procedure_namespace_id, correction.procedure_id, correction.variable_namespace_id, correction.variable_id, correction.iteration, correction.version)
            = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id, NEW.iteration, NEW.version)
    ) THEN
        RAISE EXCEPTION 'Correction requires a reason' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_value_correction() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_value_correction() FROM PUBLIC;
-- Rejects at commit a corrected value that follows no earlier version or states no reason.
CREATE CONSTRAINT TRIGGER procedure_values_correction AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.version > 1) EXECUTE FUNCTION check_value_correction();

-- Whether each evaluation changes the outcome of its decision, with the correction it answers and whether the corrector confirmed it.
CREATE VIEW procedure_decision_flips WITH (security_invoker = true) AS
SELECT evaluation.namespace_id, evaluation.id, corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id, corrected.iteration, corrected.version,
    CASE decision.decision_kind_id
        WHEN 'branch' THEN (evaluation.chosen_template_namespace_id, evaluation.chosen_template_id) IS DISTINCT FROM (branch.chosen_template_namespace_id, branch.chosen_template_id)
        WHEN 'loop' THEN evaluation.outcome_id IS DISTINCT FROM looped.outcome_id
        WHEN 'failure' THEN evaluation.failed IS DISTINCT FROM failure.failed
        ELSE FALSE
    END AS flipped,
    (corrected.recorded_by_id IS NOT NULL AND corrected.recorded_by_id = evaluation.confirmed_by_id)
        OR (corrected.recorded_by_installation_id IS NOT NULL
            AND (corrected.recorded_by_installation_namespace_id, corrected.recorded_by_installation_id) = (evaluation.confirmed_by_installation_namespace_id, evaluation.confirmed_by_installation_id))
        AS by_corrector
FROM public.procedure_decision_evaluations evaluation
JOIN public.procedure_decisions decision ON (decision.namespace_id, decision.id) = (evaluation.decision_namespace_id, evaluation.decision_id)
LEFT JOIN public.procedure_branch_decisions branch ON (branch.namespace_id, branch.id) = (decision.namespace_id, decision.id)
LEFT JOIN public.procedure_loop_decisions looped ON (looped.namespace_id, looped.id) = (decision.namespace_id, decision.id)
LEFT JOIN public.procedure_failure_decisions failure ON (failure.namespace_id, failure.id) = (decision.namespace_id, decision.id)
LEFT JOIN public.procedure_values corrected ON (corrected.procedure_namespace_id, corrected.procedure_id, corrected.namespace_id, corrected.id)
    = (evaluation.value_resource_namespace_id, evaluation.value_resource_id, evaluation.value_namespace_id, evaluation.value_id);
COMMENT ON VIEW procedure_decision_flips IS 'Whether each evaluation of a decision changes its outcome, and whether the person who corrected the value confirmed it.';
REVOKE ALL ON procedure_decision_flips FROM PUBLIC;
GRANT SELECT ON procedure_decision_flips TO aps_writer;

-- Refuses a correction whose flag disagrees with the evaluations its corrector confirmed.
CREATE FUNCTION check_correction_flag() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NEW.flips_decisions <> EXISTS (
        SELECT 1 FROM public.procedure_decision_flips flip
        WHERE (flip.procedure_namespace_id, flip.procedure_id, flip.variable_namespace_id, flip.variable_id, flip.iteration, flip.version)
            = (NEW.procedure_namespace_id, NEW.procedure_id, NEW.variable_namespace_id, NEW.variable_id, NEW.iteration, NEW.version) AND flip.flipped AND flip.by_corrector
    ) THEN
        IF NEW.flips_decisions THEN
            RAISE EXCEPTION 'Correction flips a decision without its confirmed evaluation' USING ERRCODE = 'check_violation';
        END IF;
        RAISE EXCEPTION 'Correction flips a decision without its flag' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_correction_flag() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_correction_flag() FROM PUBLIC;
-- Rejects at commit a correction flagged without a confirmed evaluation, and one confirmed without its flag.
CREATE CONSTRAINT TRIGGER procedure_value_corrections_flag AFTER INSERT ON procedure_value_corrections DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_correction_flag();

-- Refuses an evaluation that changes an outcome without a reason.
CREATE FUNCTION check_decision_evaluation() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NEW.reason IS NULL AND EXISTS (
        SELECT 1 FROM public.procedure_decision_flips flip WHERE (flip.namespace_id, flip.id) = (NEW.namespace_id, NEW.id) AND flip.flipped
    ) THEN
        RAISE EXCEPTION 'Evaluation flips a decision without a reason' USING ERRCODE = 'check_violation', CONSTRAINT = 'procedure_decision_evaluations_reason_on_flip';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_decision_evaluation() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_decision_evaluation() FROM PUBLIC;
-- Rejects at commit an evaluation that changes an outcome without its reason.
CREATE CONSTRAINT TRIGGER procedure_decision_evaluations_flip AFTER INSERT ON procedure_decision_evaluations DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_decision_evaluation();

-- Refuses an evaluation reading a value that a later version replaced.
CREATE FUNCTION check_evaluation_input() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_values read
        JOIN public.procedure_values later ON (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
            = (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id) AND later.iteration = read.iteration AND later.version > read.version
        WHERE (read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)
            = (NEW.value_resource_namespace_id, NEW.value_resource_id, NEW.value_namespace_id, NEW.value_id)
    ) OR EXISTS (
        SELECT 1 FROM public.asset_property_values read
        JOIN public.asset_property_values later ON (later.asset_namespace_id, later.asset_id, later.declaration_namespace_id, later.declaration_id, later.holds_from)
            = (read.asset_namespace_id, read.asset_id, read.declaration_namespace_id, read.declaration_id, read.holds_from) AND later.version > read.version
        WHERE (read.asset_namespace_id, read.asset_id, read.namespace_id, read.id)
            = (NEW.value_resource_namespace_id, NEW.value_resource_id, NEW.value_namespace_id, NEW.value_id)
    ) THEN
        RAISE EXCEPTION 'Evaluation input is not the current version' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_evaluation_input() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_evaluation_input() FROM PUBLIC;
-- Rejects at commit an evaluation of an outdated version.
CREATE CONSTRAINT TRIGGER procedure_decision_evaluation_inputs_current AFTER INSERT ON procedure_decision_evaluation_inputs DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.value_id IS NOT NULL) EXECUTE FUNCTION check_evaluation_input();

-- Rejects a completed run whose current value lies outside a strict range without its reason.
CREATE FUNCTION require_strict_ranges(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_values recorded ON (recorded.procedure_namespace_id, recorded.procedure_id) = (run.namespace_id, run.id)
        JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
            AND (stored.organization_namespace_id, stored.organization_id) = (run.organization_namespace_id, run.organization_id)
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (stored.declaration_owner_namespace_id, stored.declaration_owner_id, stored.declaration_namespace_id, stored.declaration_id)
        WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id) AND run.status_id = 'completed'
          AND declaration.range_enforcement_id = 'strict'
          AND (stored.float_value < declaration.minimum_float OR stored.float_value > declaration.maximum_float
              OR stored.integer_value < declaration.minimum_integer OR stored.integer_value > declaration.maximum_integer)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_values later
              WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                  = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
          AND NOT EXISTS (
              SELECT 1 FROM public.value_deviations deviation
              WHERE (deviation.resource_namespace_id, deviation.resource_id, deviation.value_namespace_id, deviation.value_id)
                  = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id))
    ) THEN
        RAISE EXCEPTION 'Strict range deviation requires a reason' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_strict_ranges(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_strict_ranges(UUID, UUID) FROM PUBLIC;
CREATE FUNCTION check_run_strict_ranges() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_strict_ranges(NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_run_strict_ranges() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_run_strict_ranges() FROM PUBLIC;
-- Rejects completing a run with an unexplained value outside a strict range.
CREATE CONSTRAINT TRIGGER procedures_strict_ranges AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.status_id = 'completed') EXECUTE FUNCTION check_run_strict_ranges();
CREATE FUNCTION check_value_strict_range() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_strict_ranges(NEW.procedure_namespace_id, NEW.procedure_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_value_strict_range() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_value_strict_range() FROM PUBLIC;
-- Rejects such a value recorded once its run completed.
CREATE CONSTRAINT TRIGGER procedure_values_strict_range AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_value_strict_range();

-- Recomputes every derived value of a run from its current inputs, one row per pass, NULL while an input is missing.
-- A derived argument counts only while it is complete itself. Each view is read once, since planning one takes most of a second.
-- SQLite expands a WITH query again at each reference, materialized or not, and refuses a statement of 50000 table references, so the later queries read the earlier ones as few times as they can.
CREATE FUNCTION recomputed_values(run_namespace_id UUID, run_id UUID)
RETURNS TABLE (variable_namespace_id UUID, variable_id UUID, iteration BIGINT, float_value DOUBLE PRECISION)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp SET jit = off SET plan_cache_mode = force_generic_plan AS $$
    -- SQLite reads the run in no subquery of a FROM list, and the queries below that depend on it in FROM lists alone.
    WITH RECURSIVE calls AS MATERIALIZED (
        SELECT argument.derived_variable_namespace_id AS variable_namespace_id, argument.derived_variable_id AS variable_id, argument.catalog_function_id, argument.position,
            argument.argument_variable_namespace_id, argument.argument_variable_id, parameter.over_for_each, declaration.default_float,
            EXISTS (SELECT 1 FROM public.procedure_template_derived_variables inner_call
                WHERE (inner_call.resource_namespace_id, inner_call.resource_id, inner_call.variable_namespace_id, inner_call.variable_id)
                    = (argument.resource_namespace_id, argument.resource_id, argument.argument_variable_namespace_id, argument.argument_variable_id)) AS of_derived
        FROM public.procedures run
        JOIN public.procedure_template_derived_arguments argument ON (argument.resource_namespace_id, argument.resource_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
        JOIN public.catalog_function_parameters parameter ON (parameter.catalog_function_id, parameter.position) = (argument.catalog_function_id, argument.position)
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (argument.resource_namespace_id, argument.resource_id, argument.argument_variable_namespace_id, argument.argument_variable_id)
        WHERE (run.namespace_id, run.id) = (run_namespace_id, run_id)
    ),
    -- What the run holds under each argument no function computes, in its current version.
    held AS MATERIALIZED (
        SELECT frame.variable_namespace_id, frame.variable_id, frame.sample_asset_namespace_id, frame.sample_asset_id, frame.iteration, frame.status_id, stored.float_value,
            row_number() OVER (PARTITION BY frame.variable_namespace_id, frame.variable_id, frame.sample_asset_namespace_id, frame.sample_asset_id, frame.iteration ORDER BY frame.version DESC) AS place
        FROM (SELECT DISTINCT call.argument_variable_namespace_id, call.argument_variable_id FROM calls call WHERE NOT call.of_derived) asked
        JOIN public.frame_values frame ON (frame.variable_namespace_id, frame.variable_id) = (asked.argument_variable_namespace_id, asked.argument_variable_id)
        JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id)
        WHERE (frame.procedure_namespace_id, frame.procedure_id) = (run_namespace_id, run_id) AND NOT frame.aborted
          AND (frame.sample_asset_id IS NULL OR frame.status_id = 'completed')
    ),
    -- The pass each sample of a step has yet to record, or recorded last. A sample decided `again` owes the next one.
    step_samples AS MATERIALIZED (
        SELECT state.step_namespace_id, state.step_id, state.asset_namespace_id, state.asset_id,
            state.iteration + (CASE state.situation_id WHEN 'S4' THEN 1 ELSE 0 END)::BIGINT AS iteration,
            state.situation_id IN ('S7', 'S8') OR state.lost AS left_out
        FROM (SELECT DISTINCT call.over_for_each FROM calls call WHERE call.over_for_each) asked
        CROSS JOIN public.sample_step_states state
        WHERE (state.parent_procedure_namespace_id, state.parent_procedure_id) = (run_namespace_id, run_id)
    ),
    -- Each pass a step reached.
    step_passes AS MATERIALIZED (
        SELECT other.step_namespace_id, other.step_id, other.iteration FROM step_samples other
        UNION
        SELECT child.step_namespace_id, child.step_id, child.iteration FROM public.procedures child
        WHERE (child.parent_procedure_namespace_id, child.parent_procedure_id) = (run_namespace_id, run_id) AND child.for_each_asset_id IS NOT NULL
    ),
    means AS MATERIALIZED (
        SELECT call.variable_namespace_id, call.variable_id, reached.iteration,
            CASE WHEN count(*) = count(reading.float_value) THEN avg(reading.float_value) END AS float_value
        FROM calls call
        JOIN public.procedures run ON (run.namespace_id, run.id) = (run_namespace_id, run_id)
        JOIN (SELECT DISTINCT binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id, binding.parent_variable_namespace_id, binding.parent_variable_id
                FROM public.procedure_template_call_bindings binding WHERE binding.child_direction_id = 'output') fed
            ON (fed.parent_template_namespace_id, fed.parent_template_id, fed.parent_variable_namespace_id, fed.parent_variable_id)
                = (run.procedure_template_namespace_id, run.procedure_template_id, call.argument_variable_namespace_id, call.argument_variable_id)
        JOIN step_samples sample ON (sample.step_namespace_id, sample.step_id) = (fed.step_namespace_id, fed.step_id)
        JOIN step_passes reached
            ON (reached.step_namespace_id, reached.step_id) = (fed.step_namespace_id, fed.step_id)
        LEFT JOIN held reading ON reading.place = 1 AND (reading.variable_namespace_id, reading.variable_id, reading.sample_asset_namespace_id, reading.sample_asset_id)
                = (call.argument_variable_namespace_id, call.argument_variable_id, sample.asset_namespace_id, sample.asset_id)
            AND reading.iteration = least(reached.iteration, sample.iteration)
        WHERE call.over_for_each AND NOT (sample.left_out AND reached.iteration >= sample.iteration)
        GROUP BY call.variable_namespace_id, call.variable_id, reached.iteration
    ),
    -- Each pass of each derived variable, with the mean it has where it is one.
    passes (variable_namespace_id, variable_id, iteration, mean_value) AS (
        SELECT mean.variable_namespace_id, mean.variable_id, mean.iteration, mean.float_value FROM means mean
        UNION
        SELECT call.variable_namespace_id, call.variable_id, 1::BIGINT, NULL::DOUBLE PRECISION FROM calls call WHERE NOT call.over_for_each
        UNION
        SELECT call.variable_namespace_id, call.variable_id, reached.iteration, NULL::DOUBLE PRECISION
        FROM passes reached
        JOIN calls call ON (call.argument_variable_namespace_id, call.argument_variable_id) = (reached.variable_namespace_id, reached.variable_id) AND NOT call.over_for_each
    ),
    -- What each argument holds at each pass, a derived one at its last pass up to it. The passes of a variable run from 1 without a gap.
    arguments AS MATERIALIZED (
        SELECT part.variable_namespace_id, part.variable_id, part.iteration, part.catalog_function_id, part.position, part.over_for_each, part.of_derived,
            part.argument_variable_namespace_id, part.argument_variable_id, least(part.iteration, part.last_argument_pass) AS argument_iteration,
            CASE WHEN part.over_for_each THEN part.mean_value
                WHEN part.of_derived THEN (
                    SELECT stored.float_value
                    FROM public.procedure_values recorded
                    JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                        = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
                    WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id, recorded.iteration)
                            = (run_namespace_id, run_id, part.argument_variable_namespace_id, part.argument_variable_id, least(part.iteration, part.last_argument_pass))
                    ORDER BY recorded.version DESC LIMIT 1)
                ELSE coalesce(held_value.float_value, part.default_float) END AS float_value
        FROM (
            SELECT call.*, reached.iteration, reached.mean_value, (reached.variable_namespace_id, reached.variable_id) = (call.variable_namespace_id, call.variable_id) AS own,
                max(CASE WHEN (reached.variable_namespace_id, reached.variable_id) = (call.argument_variable_namespace_id, call.argument_variable_id) THEN reached.iteration END)
                    OVER (PARTITION BY call.variable_namespace_id, call.variable_id, call.position) AS last_argument_pass
            FROM calls call
            JOIN passes reached ON (reached.variable_namespace_id, reached.variable_id) = (call.variable_namespace_id, call.variable_id)
                OR (reached.variable_namespace_id, reached.variable_id) = (call.argument_variable_namespace_id, call.argument_variable_id)
        ) part
        LEFT JOIN held held_value ON held_value.place = 1 AND held_value.sample_asset_id IS NULL AND NOT part.over_for_each
            AND (held_value.variable_namespace_id, held_value.variable_id) = (part.argument_variable_namespace_id, part.argument_variable_id)
        WHERE part.own
    ),
    incomplete (variable_namespace_id, variable_id, iteration) AS (
        SELECT argument.variable_namespace_id, argument.variable_id, argument.iteration FROM arguments argument WHERE argument.float_value IS NULL
        UNION
        SELECT argument.variable_namespace_id, argument.variable_id, argument.iteration
        FROM incomplete missing
        JOIN arguments argument ON argument.of_derived
            AND (argument.argument_variable_namespace_id, argument.argument_variable_id, argument.argument_iteration) = (missing.variable_namespace_id, missing.variable_id, missing.iteration)
    )
    SELECT argument.variable_namespace_id, argument.variable_id, argument.iteration,
        CASE WHEN count(missing.variable_id) > 0 THEN NULL
            WHEN argument.over_for_each THEN max(argument.float_value)
            WHEN argument.catalog_function_id = 'sum' THEN max(argument.float_value) FILTER (WHERE argument.position = 1) + max(argument.float_value) FILTER (WHERE argument.position = 2)
            WHEN argument.catalog_function_id = 'product' THEN max(argument.float_value) FILTER (WHERE argument.position = 1) * max(argument.float_value) FILTER (WHERE argument.position = 2) END
    FROM arguments argument
    LEFT JOIN incomplete missing ON (missing.variable_namespace_id, missing.variable_id, missing.iteration) = (argument.variable_namespace_id, argument.variable_id, argument.iteration)
    GROUP BY argument.variable_namespace_id, argument.variable_id, argument.iteration, argument.catalog_function_id, argument.over_for_each
$$;
REVOKE ALL ON FUNCTION recomputed_values(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION recomputed_values(UUID, UUID) TO authenticated, bot_installation, delegated, aps_writer;
GRANT SELECT ON procedure_template_derived_variables, procedure_template_derived_arguments, catalog_function_parameters, sample_step_states TO aps_writer;

-- The last pass of a derived value, up to a given one where it is given, NULL while an input of that pass is missing.
CREATE FUNCTION readable_derived_pass(run_namespace_id UUID, run_id UUID, read_variable_namespace_id UUID, read_variable_id UUID, up_to BIGINT) RETURNS BIGINT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE WHEN computed.float_value IS NOT NULL THEN computed.iteration END
    FROM public.recomputed_values(run_namespace_id, run_id) computed
    WHERE (computed.variable_namespace_id, computed.variable_id) = (read_variable_namespace_id, read_variable_id) AND (up_to IS NULL OR computed.iteration <= up_to)
    ORDER BY computed.iteration DESC LIMIT 1
$$;
-- Whether a value is a derived one that is read as empty, its inputs being incomplete or its pass over.
CREATE FUNCTION reads_as_empty(run_namespace_id UUID, run_id UUID, read_value_namespace_id UUID, read_value_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT 1 FROM public.procedure_values recorded
        JOIN public.procedure_template_derived_variables derived ON (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
            = (recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.variable_namespace_id, recorded.variable_id)
        WHERE (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id) = (run_namespace_id, run_id, read_value_namespace_id, read_value_id)
          AND recorded.iteration IS DISTINCT FROM public.readable_derived_pass(recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id, NULL::BIGINT))
$$;
-- Whether a step hands up a variable, or an argument a derived variable is computed from.
CREATE FUNCTION step_feeds(feeding_step_namespace_id UUID, feeding_step_id UUID, fed_variable_namespace_id UUID, fed_variable_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    WITH RECURSIVE sources (variable_namespace_id, variable_id) AS (
        SELECT fed_variable_namespace_id, fed_variable_id
        UNION
        SELECT argument.argument_variable_namespace_id, argument.argument_variable_id
        FROM sources
        JOIN public.procedure_template_derived_arguments argument ON (argument.derived_variable_namespace_id, argument.derived_variable_id) = (sources.variable_namespace_id, sources.variable_id)
    )
    SELECT count(*) > 0 FROM sources
    JOIN public.procedure_template_call_bindings binding ON (binding.parent_variable_namespace_id, binding.parent_variable_id) = (sources.variable_namespace_id, sources.variable_id)
    WHERE (binding.step_namespace_id, binding.step_id) = (feeding_step_namespace_id, feeding_step_id) AND binding.child_direction_id = 'output'
$$;
REVOKE ALL ON FUNCTION readable_derived_pass(UUID, UUID, UUID, UUID, BIGINT), reads_as_empty(UUID, UUID, UUID, UUID), step_feeds(UUID, UUID, UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION readable_derived_pass(UUID, UUID, UUID, UUID, BIGINT), reads_as_empty(UUID, UUID, UUID, UUID), step_feeds(UUID, UUID, UUID, UUID) TO authenticated, bot_installation, delegated, aps_writer;

-- The value a call instructed for each input its run recorded, a fixed argument, else the bound value of the caller, one pass earlier for a previous variable, else the default.
CREATE VIEW instructed_values WITH (security_invoker = true) AS
SELECT effective.procedure_namespace_id, effective.procedure_id, effective.variable_namespace_id, effective.variable_id, effective.value_namespace_id, effective.value_id,
    effective.instructed_float, effective.instructed_integer, effective.instructed_boolean, effective.instructed_text, effective.instructed_instant, effective.instructed_uuid,
    effective.instructed_resource_namespace_id, effective.instructed_resource_id, effective.instructed_value_namespace_id, effective.instructed_value_id,
    coalesce(abs(effective.float_value - effective.instructed_float) > abs(effective.instructed_float) * coalesce(effective.tolerance_percentage, 0.0) / 100.0, FALSE)
        OR coalesce(effective.integer_value <> effective.instructed_integer, FALSE) OR coalesce(effective.boolean_value <> effective.instructed_boolean, FALSE)
        OR coalesce(effective.text_value <> effective.instructed_text, FALSE) OR coalesce(effective.instant_value <> effective.instructed_instant, FALSE)
        OR coalesce(effective.uuid_value <> effective.instructed_uuid, FALSE) AS deviates
FROM (
    SELECT recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id, recorded.namespace_id AS value_namespace_id, recorded.id AS value_id,
        stored.float_value, stored.integer_value, stored.boolean_value, stored.text_value, stored.instant_value, stored.uuid_value, declaration.tolerance_percentage,
        CASE WHEN instructed.id IS NULL OR public.reads_as_empty(instructed.resource_namespace_id, instructed.resource_id, instructed.namespace_id, instructed.id) THEN coalesce((
            SELECT computed_value.float_value
            FROM public.procedure_template_derived_variables instructing
            JOIN public.procedure_values computed ON (computed.procedure_namespace_id, computed.procedure_id, computed.variable_namespace_id, computed.variable_id)
                = (recorded.procedure_namespace_id, recorded.procedure_id, instructing.variable_namespace_id, instructing.variable_id)
            JOIN public.values computed_value ON (computed_value.resource_namespace_id, computed_value.resource_id, computed_value.namespace_id, computed_value.id)
                = (computed.procedure_namespace_id, computed.procedure_id, computed.namespace_id, computed.id)
            WHERE (instructing.resource_namespace_id, instructing.resource_id, instructing.instructs_variable_namespace_id, instructing.instructs_variable_id)
                    = (recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.variable_namespace_id, recorded.variable_id)
              AND NOT public.reads_as_empty(computed.procedure_namespace_id, computed.procedure_id, computed.namespace_id, computed.id)
            ORDER BY computed.iteration DESC, computed.version DESC LIMIT 1), declaration.default_float) ELSE instructed.float_value END AS instructed_float,
        CASE WHEN instructed.id IS NULL THEN declaration.default_integer ELSE instructed.integer_value END AS instructed_integer,
        CASE WHEN instructed.id IS NULL THEN declaration.default_boolean ELSE instructed.boolean_value END AS instructed_boolean,
        CASE WHEN instructed.id IS NULL THEN declaration.default_text ELSE instructed.text_value END AS instructed_text,
        instructed.instant_value AS instructed_instant, instructed.uuid_value AS instructed_uuid,
        instructed.resource_namespace_id AS instructed_resource_namespace_id, instructed.resource_id AS instructed_resource_id,
        instructed.namespace_id AS instructed_value_namespace_id, instructed.id AS instructed_value_id
    FROM public.procedure_values recorded
    JOIN public.procedures run ON (run.namespace_id, run.id) = (recorded.procedure_namespace_id, recorded.procedure_id)
    JOIN public.procedure_template_variables variable ON (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
        = (recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.variable_namespace_id, recorded.variable_id) AND variable.direction_id = 'input'
    JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
        = (recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.variable_namespace_id, recorded.variable_id)
        AND declaration.value_kind_id NOT IN ('asset', 'asset_model', 'asset_collection')
    JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
        = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
    LEFT JOIN public.procedure_template_argument_values fixed
        ON (fixed.step_namespace_id, fixed.step_id, fixed.parent_template_namespace_id, fixed.parent_template_id, fixed.child_template_namespace_id, fixed.child_template_id,
            fixed.child_variable_namespace_id, fixed.child_variable_id)
        = (run.step_namespace_id, run.step_id, run.parent_template_namespace_id, run.parent_template_id, run.procedure_template_namespace_id, run.procedure_template_id,
            recorded.variable_namespace_id, recorded.variable_id)
    LEFT JOIN public.procedure_template_call_bindings binding
        ON (binding.step_namespace_id, binding.step_id, binding.parent_template_namespace_id, binding.parent_template_id, binding.child_template_namespace_id, binding.child_template_id,
            binding.child_variable_namespace_id, binding.child_variable_id)
        = (run.step_namespace_id, run.step_id, run.parent_template_namespace_id, run.parent_template_id, run.procedure_template_namespace_id, run.procedure_template_id,
            recorded.variable_namespace_id, recorded.variable_id)
    LEFT JOIN public.procedure_template_variables given ON (given.procedure_template_namespace_id, given.procedure_template_id, given.namespace_id, given.id)
        = (run.parent_template_namespace_id, run.parent_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
    LEFT JOIN (SELECT DISTINCT bound.step_namespace_id, bound.step_id, bound.parent_variable_namespace_id, bound.parent_variable_id
            FROM public.procedure_template_call_bindings bound WHERE bound.child_direction_id = 'output') written
        ON (written.step_namespace_id, written.step_id, written.parent_variable_namespace_id, written.parent_variable_id)
            = (run.step_namespace_id, run.step_id, given.previous_of_variable_namespace_id, given.previous_of_variable_id)
    LEFT JOIN public.frame_values passed
        ON (passed.procedure_namespace_id, passed.procedure_id, passed.variable_namespace_id, passed.variable_id)
            = (run.parent_procedure_namespace_id, run.parent_procedure_id, coalesce(given.previous_of_variable_namespace_id, given.namespace_id), coalesce(given.previous_of_variable_id, given.id))
        AND NOT passed.aborted
        AND ((passed.sample_asset_id IS NULL AND given.previous_of_variable_id IS NULL)
            OR (passed.sample_asset_namespace_id, passed.sample_asset_id) = (run.for_each_asset_namespace_id, run.for_each_asset_id))
        AND (given.previous_of_variable_id IS NULL OR passed.iteration + 1 = CASE WHEN written.step_id IS NOT NULL THEN run.iteration ELSE (
            SELECT max(latest.iteration) FROM public.frame_values latest
            WHERE (latest.procedure_namespace_id, latest.procedure_id, latest.variable_namespace_id, latest.variable_id, latest.sample_asset_namespace_id, latest.sample_asset_id)
                = (passed.procedure_namespace_id, passed.procedure_id, passed.variable_namespace_id, passed.variable_id, passed.sample_asset_namespace_id, passed.sample_asset_id)
              AND NOT latest.aborted) END)
        AND NOT EXISTS (
            SELECT 1 FROM public.frame_values newer
            WHERE (newer.procedure_namespace_id, newer.procedure_id, newer.variable_namespace_id, newer.variable_id)
                = (passed.procedure_namespace_id, passed.procedure_id, passed.variable_namespace_id, passed.variable_id) AND NOT newer.aborted
              AND (newer.sample_asset_id IS NULL OR (newer.sample_asset_namespace_id, newer.sample_asset_id) = (run.for_each_asset_namespace_id, run.for_each_asset_id))
              AND ((given.previous_of_variable_id IS NULL AND coalesce(newer.iteration, 0) > coalesce(passed.iteration, 0))
                  OR (coalesce(newer.iteration, 0) = coalesce(passed.iteration, 0) AND newer.version > passed.version)))
    LEFT JOIN public.values instructed ON (instructed.resource_namespace_id, instructed.resource_id, instructed.namespace_id, instructed.id)
        = (CASE WHEN fixed.id IS NOT NULL THEN fixed.parent_template_namespace_id ELSE passed.value_resource_namespace_id END,
            CASE WHEN fixed.id IS NOT NULL THEN fixed.parent_template_id ELSE passed.value_resource_id END,
            coalesce(fixed.namespace_id, passed.value_namespace_id), coalesce(fixed.id, passed.value_id))
) effective;
COMMENT ON VIEW instructed_values IS 'What the call of a run, or else a derived value of the run, instructed for each input the run recorded, and whether the recorded value deviates from it beyond the tolerance.';
REVOKE ALL ON instructed_values FROM PUBLIC;

-- The assets each run holds under a role, in the current version of its values, one by one or in a collection, or as the sample it runs for.
CREATE VIEW held_assets WITH (security_invoker = true) AS
SELECT recorded.procedure_namespace_id, recorded.procedure_id, stored.role_id, stored.bound_asset_namespace_id AS asset_namespace_id, stored.bound_asset_id AS asset_id,
    recorded.variable_namespace_id, recorded.variable_id
FROM public.procedure_values recorded
JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
WHERE stored.bound_asset_id IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM public.procedure_values later
    WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
          = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
UNION ALL
SELECT recorded.procedure_namespace_id, recorded.procedure_id, stored.role_id, element.asset_namespace_id, element.asset_id,
    recorded.variable_namespace_id, recorded.variable_id
FROM public.procedure_values recorded
JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
JOIN public.asset_collection_elements element ON (element.collection_resource_namespace_id, element.collection_resource_id, element.collection_namespace_id, element.collection_id)
    = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
WHERE NOT EXISTS (
    SELECT 1 FROM public.procedure_values later
    WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
          = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
UNION ALL
SELECT recorded.procedure_namespace_id, recorded.procedure_id, stored.role_id, loaded.asset_namespace_id, loaded.asset_id,
    recorded.variable_namespace_id, recorded.variable_id
FROM public.procedure_values recorded
JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
    = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.namespace_id, recorded.id)
JOIN public.procedure_load_samples loaded ON (loaded.load_resource_namespace_id, loaded.load_resource_id, loaded.load_namespace_id, loaded.load_id)
    = (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
WHERE NOT EXISTS (
    SELECT 1 FROM public.procedure_values later
    WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
          = (recorded.procedure_namespace_id, recorded.procedure_id, recorded.variable_namespace_id, recorded.variable_id) AND later.version > recorded.version)
UNION ALL
SELECT run.namespace_id, run.id, binding.child_role_id, run.for_each_asset_namespace_id, run.for_each_asset_id,
    binding.child_variable_namespace_id, binding.child_variable_id
FROM public.procedures run
JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
    = (run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id)
JOIN public.procedure_template_call_bindings binding ON (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
        = (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
    AND (binding.child_template_namespace_id, binding.child_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
        = (run.procedure_template_namespace_id, run.procedure_template_id, step.for_each_variable_namespace_id, step.for_each_variable_id)
WHERE run.for_each_asset_id IS NOT NULL;
-- What each asset was made from, every asset that the run producing it consumed or took as input.
CREATE VIEW asset_sources WITH (security_invoker = true) AS
SELECT DISTINCT product.asset_namespace_id, product.asset_id, source.asset_namespace_id AS source_asset_namespace_id, source.asset_id AS source_asset_id,
    product.procedure_namespace_id, product.procedure_id
FROM public.held_assets product
JOIN public.procedures run ON (run.namespace_id, run.id) = (product.procedure_namespace_id, product.procedure_id) AND run.status_id NOT IN ('aborted', 'failed')
JOIN public.held_assets source ON (source.procedure_namespace_id, source.procedure_id) = (product.procedure_namespace_id, product.procedure_id) AND source.role_id IN ('consumed', 'input')
WHERE product.role_id = 'produced';
COMMENT ON VIEW held_assets IS 'Each asset a run holds under a role, in the current version of its values, one by one, in a collection or a load, or as the sample the run is for.';
COMMENT ON VIEW asset_sources IS 'Each asset with an asset it was made from, one that the run producing it consumed or took as input.';
REVOKE ALL ON held_assets, asset_sources FROM PUBLIC;
GRANT SELECT ON held_assets, asset_sources TO aps_writer;
GRANT SELECT ON held_assets, asset_sources TO authenticated, bot_installation, delegated;

-- Each input whose recorded value equals the one its call passed, with the passed value.
CREATE VIEW passed_values WITH (security_invoker = true) AS
SELECT told.procedure_namespace_id, told.procedure_id, told.value_namespace_id, told.value_id,
    given.resource_namespace_id AS passed_resource_namespace_id, given.resource_id AS passed_resource_id, given.namespace_id AS passed_value_namespace_id, given.id AS passed_value_id
FROM public.instructed_values told
JOIN public.values taken ON (taken.resource_namespace_id, taken.resource_id, taken.namespace_id, taken.id)
    = (told.procedure_namespace_id, told.procedure_id, told.value_namespace_id, told.value_id)
JOIN public.values given ON (given.resource_namespace_id, given.resource_id, given.namespace_id, given.id)
    = (told.instructed_resource_namespace_id, told.instructed_resource_id, told.instructed_value_namespace_id, told.instructed_value_id)
WHERE taken.float_value IS NOT DISTINCT FROM given.float_value AND taken.integer_value IS NOT DISTINCT FROM given.integer_value
    AND taken.boolean_value IS NOT DISTINCT FROM given.boolean_value AND taken.text_value IS NOT DISTINCT FROM given.text_value
    AND taken.instant_value IS NOT DISTINCT FROM given.instant_value AND taken.uuid_value IS NOT DISTINCT FROM given.uuid_value;
COMMENT ON VIEW passed_values IS 'Each recorded input that equals the value its call passed, with that value, which shares its origin.';

-- What each variable of a run holds, in the current version, with its name and the model of an asset. A value made inside a loop or for a sample names its pass and its sample.
CREATE VIEW recorded_readings WITH (security_invoker = true) AS
SELECT held.procedure_namespace_id, held.procedure_id, variable.name, held.asset_namespace_id, held.asset_id,
    held.asset_model_namespace_id, held.asset_model_id, held.float_value,
    held.variable_namespace_id, held.variable_id, held.sample_asset_namespace_id, held.sample_asset_id, held.iteration,
    held.value_resource_namespace_id, held.value_resource_id, held.value_namespace_id, held.value_id
FROM (
    SELECT frame.procedure_namespace_id, frame.procedure_id, frame.variable_namespace_id, frame.variable_id,
        frame.sample_asset_namespace_id, frame.sample_asset_id, frame.iteration,
        stored.bound_asset_namespace_id AS asset_namespace_id, stored.bound_asset_id AS asset_id,
        stored.bound_asset_model_namespace_id AS asset_model_namespace_id, stored.bound_asset_model_id AS asset_model_id,
        stored.float_value, stored.resource_namespace_id AS value_resource_namespace_id, stored.resource_id AS value_resource_id, stored.namespace_id AS value_namespace_id, stored.id AS value_id
    FROM public.frame_values frame
    JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
        = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id)
    WHERE NOT frame.aborted AND NOT EXISTS (
        SELECT 1 FROM public.procedure_values current
        JOIN public.procedure_values later ON (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
            = (current.procedure_namespace_id, current.procedure_id, current.variable_namespace_id, current.variable_id)
            AND (later.iteration > current.iteration OR (later.iteration = current.iteration AND later.version > current.version))
        WHERE (current.procedure_namespace_id, current.procedure_id, current.namespace_id, current.id)
            = (frame.value_resource_namespace_id, frame.value_resource_id, frame.value_namespace_id, frame.value_id))
    UNION ALL
    SELECT run.namespace_id, run.id, binding.child_variable_namespace_id, binding.child_variable_id, NULL::UUID, NULL::UUID, NULL::BIGINT,
        sample.namespace_id, sample.id, sample.model_namespace_id, sample.model_id, NULL::DOUBLE PRECISION, NULL::UUID, NULL::UUID, NULL::UUID, NULL::UUID
    FROM public.procedures run
    JOIN public.assets sample ON (sample.namespace_id, sample.id) = (run.for_each_asset_namespace_id, run.for_each_asset_id)
    JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
        = (run.parent_template_namespace_id, run.parent_template_id, run.step_namespace_id, run.step_id)
    JOIN public.procedure_template_call_bindings binding ON (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
            = (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
        AND (binding.child_template_namespace_id, binding.child_template_id, binding.parent_variable_namespace_id, binding.parent_variable_id)
            = (run.procedure_template_namespace_id, run.procedure_template_id, step.for_each_variable_namespace_id, step.for_each_variable_id)
) held
JOIN public.procedures run ON (run.namespace_id, run.id) = (held.procedure_namespace_id, held.procedure_id)
JOIN public.procedure_template_variables variable ON (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
    = (run.procedure_template_namespace_id, run.procedure_template_id, held.variable_namespace_id, held.variable_id);
COMMENT ON VIEW recorded_readings IS 'What each variable of a run holds in its current version, with the value that holds it, a derived value with incomplete inputs included.';
CREATE VIEW procedure_readings WITH (security_invoker = true) AS
SELECT reading.procedure_namespace_id, reading.procedure_id, reading.name, reading.asset_namespace_id, reading.asset_id, reading.asset_model_namespace_id, reading.asset_model_id,
    CASE WHEN reading.float_value IS NOT NULL AND NOT public.reads_as_empty(reading.value_resource_namespace_id, reading.value_resource_id, reading.value_namespace_id, reading.value_id)
        THEN reading.float_value END AS float_value,
    reading.variable_namespace_id, reading.variable_id, reading.sample_asset_namespace_id, reading.sample_asset_id, reading.iteration
FROM public.recorded_readings reading;
COMMENT ON VIEW procedure_readings IS 'What each variable of a run holds in its current version, the sample the run is for included. A derived value whose inputs are incomplete holds no number.';

REVOKE ALL ON passed_values, recorded_readings, procedure_readings FROM PUBLIC;
GRANT SELECT ON passed_values, recorded_readings, procedure_readings TO authenticated, bot_installation, delegated;
GRANT SELECT ON recorded_readings, procedure_readings, model_property_values TO aps_writer;

-- Whether a function of the catalog usable as a constraint holds over two arguments, numbers compared in the SI unit they are stored in. NULL while an argument is unknown.
CREATE FUNCTION constraint_holds(judged_function_id TEXT, subject_float DOUBLE PRECISION, subject_asset_namespace_id UUID, subject_asset_id UUID, subject_model_namespace_id UUID, subject_model_id UUID,
    bound_float DOUBLE PRECISION, bound_asset_namespace_id UUID, bound_asset_id UUID, bound_model_namespace_id UUID, bound_model_id UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT CASE
        WHEN judged_function_id = 'at_least' THEN subject_float >= bound_float
        WHEN judged_function_id = 'at_most' THEN subject_float <= bound_float
        WHEN judged_function_id = 'equals' THEN subject_float = bound_float
        WHEN judged_function_id IN ('same_asset', 'is_asset') THEN (subject_asset_namespace_id, subject_asset_id) = (bound_asset_namespace_id, bound_asset_id)
        -- NULL for a model whose ancestors the caller does not read, since every model is listed as its own ancestor.
        WHEN judged_function_id = 'descends_from' THEN (
            SELECT bool_or((ancestry.ancestor_model_namespace_id, ancestry.ancestor_model_id) = (bound_model_namespace_id, bound_model_id))
            FROM public.asset_model_ancestors ancestry
            WHERE (ancestry.descendant_model_namespace_id, ancestry.descendant_model_id) = (subject_model_namespace_id, subject_model_id))
        -- The model of the destination takes the `volume` of the nearest model above it that states one.
        WHEN judged_function_id = 'within_capacity' THEN subject_float <= (
            SELECT stored.float_value FROM public.asset_model_ancestors line
            JOIN public.model_property_values stated ON (stated.asset_model_namespace_id, stated.asset_model_id) = (line.ancestor_model_namespace_id, line.ancestor_model_id)
            JOIN public.model_property_declarations property ON (property.model_namespace_id, property.model_id, property.namespace_id, property.id)
                = (stated.declaration_model_namespace_id, stated.declaration_model_id, stated.declaration_namespace_id, stated.declaration_id) AND property.name = 'volume'
            JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                = (stated.asset_model_namespace_id, stated.asset_model_id, stated.namespace_id, stated.id)
            WHERE (line.descendant_model_namespace_id, line.descendant_model_id) = (bound_model_namespace_id, bound_model_id)
            ORDER BY (
                SELECT count(*) FROM public.asset_model_ancestors above
                WHERE (above.descendant_model_namespace_id, above.descendant_model_id) = (line.ancestor_model_namespace_id, line.ancestor_model_id)) DESC, stated.id
            LIMIT 1)
        ELSE FALSE
    END
$$;
ALTER FUNCTION constraint_holds(TEXT, DOUBLE PRECISION, UUID, UUID, UUID, UUID, DOUBLE PRECISION, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION constraint_holds(TEXT, DOUBLE PRECISION, UUID, UUID, UUID, UUID, DOUBLE PRECISION, UUID, UUID, UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION constraint_holds(TEXT, DOUBLE PRECISION, UUID, UUID, UUID, UUID, DOUBLE PRECISION, UUID, UUID, UUID, UUID) TO authenticated, bot_installation, delegated;

-- Requires the values of a run to keep the constraints of its template, by the values the caller reads. It lives in `authz` because a device registers every function clients may call in `public`. A loop is judged on its last pass, two values made per sample are compared within the sample, and an argument without a value is not judged.
CREATE FUNCTION authz.require_run_constraints(run_namespace_id UUID, run_id UUID, run_template_namespace_id UUID, run_template_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    broken_function_id TEXT;
    template_name TEXT;
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_constraints required
        WHERE (required.procedure_template_namespace_id, required.procedure_template_id) = (run_template_namespace_id, run_template_id)
    ) THEN
        RETURN;
    END IF;
    -- A loop over at most one row, so that a device reads the query once. Its copies in a SQLite trigger would exceed the tables one statement may read.
    FOR broken_function_id, template_name IN
        WITH readings AS (
            SELECT reading.variable_namespace_id, reading.variable_id, reading.sample_asset_namespace_id, reading.sample_asset_id, reading.float_value,
                reading.asset_namespace_id, reading.asset_id, reading.asset_model_namespace_id, reading.asset_model_id,
                reading.iteration IS NULL OR reading.iteration = max(reading.iteration) OVER (
                    PARTITION BY reading.variable_namespace_id, reading.variable_id, reading.sample_asset_namespace_id, reading.sample_asset_id) AS latest
            FROM public.procedure_readings reading
            WHERE (reading.procedure_namespace_id, reading.procedure_id) = (run_namespace_id, run_id)
        ),
        arguments AS (
            SELECT argument.constraint_namespace_id, argument.constraint_id, argument.position, reading.sample_asset_namespace_id, reading.sample_asset_id,
                reading.float_value, reading.asset_namespace_id, reading.asset_id, reading.asset_model_namespace_id, reading.asset_model_id
            FROM public.procedure_template_constraint_arguments argument
            JOIN readings reading ON (reading.variable_namespace_id, reading.variable_id) = (argument.variable_namespace_id, argument.variable_id)
            WHERE (argument.procedure_template_namespace_id, argument.procedure_template_id) = (run_template_namespace_id, run_template_id)
              AND reading.latest
            UNION ALL
            SELECT given.constraint_namespace_id, given.constraint_id, given.position, NULL::UUID, NULL::UUID,
                stored.float_value, stored.bound_asset_namespace_id, stored.bound_asset_id, stored.bound_asset_model_namespace_id, stored.bound_asset_model_id
            FROM public.procedure_template_constraint_argument_values given
            JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                = (given.procedure_template_namespace_id, given.procedure_template_id, given.namespace_id, given.id)
              AND (stored.organization_namespace_id, stored.organization_id) = (given.organization_namespace_id, given.organization_id)
            WHERE (given.procedure_template_namespace_id, given.procedure_template_id) = (run_template_namespace_id, run_template_id)
        )
        SELECT required.catalog_function_id, template.name
        FROM public.procedure_template_constraints required
        JOIN public.procedure_templates template ON (template.namespace_id, template.id) = (required.procedure_template_namespace_id, required.procedure_template_id)
        JOIN arguments subject ON (subject.constraint_namespace_id, subject.constraint_id) = (required.namespace_id, required.id) AND subject.position = 1
        JOIN arguments bound ON (bound.constraint_namespace_id, bound.constraint_id) = (required.namespace_id, required.id) AND bound.position = 2
            AND (subject.sample_asset_id IS NULL OR bound.sample_asset_id IS NULL
                OR (subject.sample_asset_namespace_id, subject.sample_asset_id) = (bound.sample_asset_namespace_id, bound.sample_asset_id))
        WHERE (required.procedure_template_namespace_id, required.procedure_template_id) = (run_template_namespace_id, run_template_id)
          AND NOT public.constraint_holds(required.catalog_function_id, subject.float_value, subject.asset_namespace_id, subject.asset_id, subject.asset_model_namespace_id, subject.asset_model_id,
              bound.float_value, bound.asset_namespace_id, bound.asset_id, bound.asset_model_namespace_id, bound.asset_model_id)
        ORDER BY required.id LIMIT 1
    LOOP
        RAISE EXCEPTION 'Constraint % of procedure template % does not hold', broken_function_id, template_name USING ERRCODE = 'check_violation';
    END LOOP;
END;
$$;
ALTER FUNCTION authz.require_run_constraints(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION authz.require_run_constraints(UUID, UUID, UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION authz.require_run_constraints(UUID, UUID, UUID, UUID) TO authenticated, bot_installation, delegated;

-- Rejects completing a run whose values break a constraint of its template.
CREATE FUNCTION check_run_constraints() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_run_constraints(NEW.namespace_id, NEW.id, NEW.procedure_template_namespace_id, NEW.procedure_template_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_run_constraints() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_run_constraints() FROM PUBLIC;
-- Judges the constraints at commit, once every value of the completing transaction is written.
CREATE CONSTRAINT TRIGGER procedures_constraints AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_run_constraints();

-- Rejects completing a run whose values, where its writer reads them, break a constraint of its template.
CREATE FUNCTION check_read_run_constraints() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_run_constraints(NEW.namespace_id, NEW.id, NEW.procedure_template_namespace_id, NEW.procedure_template_id);
    RETURN NULL;
END;
$$;
-- Judges the constraints on a device, which leaves the trigger reading every value to the server.
CREATE CONSTRAINT TRIGGER procedures_read_constraints AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_read_run_constraints();

-- Refuses a stored derived value that differs from the one its current inputs give, an uploaded one without all its inputs, and on completion one that is not stored.
CREATE FUNCTION authz.require_derived_values(run_namespace_id UUID, run_id UUID, uploaded_namespace_id UUID, uploaded_id UUID, completing BOOLEAN) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN public.procedure_template_derived_variables derived ON (derived.resource_namespace_id, derived.resource_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
        WHERE (run.namespace_id, run.id) = (run_namespace_id, run_id)
    ) THEN
        RETURN;
    END IF;
    IF EXISTS (
        WITH computed AS MATERIALIZED (
            SELECT * FROM public.recomputed_values(run_namespace_id, run_id)
        ),
        recorded AS (
            SELECT own.variable_namespace_id, own.variable_id, own.iteration, stored.float_value,
                coalesce((own.namespace_id, own.id) = (uploaded_namespace_id, uploaded_id), FALSE) AS uploaded
            FROM public.procedure_values own
            JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
                = (own.procedure_namespace_id, own.procedure_id, own.namespace_id, own.id)
            JOIN public.procedure_template_derived_variables derived ON (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
                = (own.procedure_template_namespace_id, own.procedure_template_id, own.variable_namespace_id, own.variable_id)
            WHERE (own.procedure_namespace_id, own.procedure_id) = (run_namespace_id, run_id)
              AND NOT EXISTS (
                SELECT 1 FROM public.procedure_values later
                WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id, later.iteration)
                    = (own.procedure_namespace_id, own.procedure_id, own.variable_namespace_id, own.variable_id, own.iteration) AND later.version > own.version)
        )
        SELECT 1 FROM recorded
        LEFT JOIN computed ON (computed.variable_namespace_id, computed.variable_id, computed.iteration) = (recorded.variable_namespace_id, recorded.variable_id, recorded.iteration)
        WHERE CASE WHEN computed.float_value IS NULL THEN recorded.uploaded
            ELSE abs(recorded.float_value - computed.float_value) > 1e-9 * greatest(abs(recorded.float_value), abs(computed.float_value)) END
        UNION ALL
        SELECT 1 FROM computed
        WHERE completing AND computed.float_value IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM recorded
            WHERE (recorded.variable_namespace_id, recorded.variable_id, recorded.iteration) = (computed.variable_namespace_id, computed.variable_id, computed.iteration))
    ) THEN
        RAISE EXCEPTION 'Derived value differs from its current inputs' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION authz.require_derived_values(UUID, UUID, UUID, UUID, BOOLEAN) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION authz.require_derived_values(UUID, UUID, UUID, UUID, BOOLEAN) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION authz.require_derived_values(UUID, UUID, UUID, UUID, BOOLEAN) TO authenticated, bot_installation, delegated;

-- Refuses a changed input that leaves a derived value of the run, of a run above it or of a run bound to it out of date, where the caller can write that run.
-- Elsewhere the old value stands until a writer of that run replaces it.
CREATE FUNCTION authz.require_followed_inputs(changed_namespace_id UUID, changed_id UUID) RETURNS VOID
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_derived_values(reader.namespace_id, reader.id, NULL::UUID, NULL::UUID, FALSE)
    FROM (
        WITH RECURSIVE readers (namespace_id, id) AS (
            SELECT changed_namespace_id, changed_id
            UNION
            SELECT above.namespace_id, above.id
            FROM readers
            JOIN LATERAL (
                SELECT run.parent_procedure_namespace_id AS namespace_id, run.parent_procedure_id AS id FROM public.procedures run
                WHERE (run.namespace_id, run.id) = (readers.namespace_id, readers.id) AND run.parent_procedure_id IS NOT NULL
                UNION ALL
                SELECT bound.procedure_namespace_id, bound.procedure_id FROM public.procedure_bound_values bound
                WHERE (bound.source_procedure_namespace_id, bound.source_procedure_id) = (readers.namespace_id, readers.id)) above ON TRUE)
        SELECT readers.namespace_id, readers.id FROM readers
    ) reader
    JOIN public.procedures run ON (run.namespace_id, run.id) = (reader.namespace_id, reader.id)
    WHERE EXISTS (
            SELECT 1 FROM public.procedure_template_derived_variables derived
            WHERE (derived.resource_namespace_id, derived.resource_id) = (run.procedure_template_namespace_id, run.procedure_template_id))
      AND ((run.organization_namespace_id, run.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (run.namespace_id, run.id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
END;
$$;
ALTER FUNCTION authz.require_followed_inputs(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION authz.require_followed_inputs(UUID, UUID) FROM PUBLIC;

-- Rejects an uploaded derived value its current inputs do not give.
CREATE FUNCTION check_derived_value() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_derived_variables derived
        WHERE (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
            = (NEW.procedure_template_namespace_id, NEW.procedure_template_id, NEW.variable_namespace_id, NEW.variable_id)
    ) THEN
        PERFORM authz.require_derived_values(NEW.procedure_namespace_id, NEW.procedure_id, NEW.namespace_id, NEW.id, FALSE);
    END IF;
    PERFORM authz.require_followed_inputs(NEW.procedure_namespace_id, NEW.procedure_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_derived_value() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_derived_value() FROM PUBLIC;
-- Judges a derived value at commit, once the inputs uploaded with it are written.
CREATE CONSTRAINT TRIGGER procedure_values_derived AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_derived_value();

-- Rejects a changed input that leaves a derived value behind.
CREATE FUNCTION check_followed_inputs() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_followed_inputs(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_followed_inputs() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_followed_inputs() FROM PUBLIC;
-- Judges the runs above a run that hands up its readings by completing.
CREATE CONSTRAINT TRIGGER procedures_followed_inputs AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed' AND NEW.parent_procedure_id IS NOT NULL) EXECUTE FUNCTION check_followed_inputs();
-- Judges the run of a sample that failed in a loop.
CREATE CONSTRAINT TRIGGER procedure_loop_decisions_followed_inputs AFTER INSERT ON procedure_loop_decisions DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.outcome_id = 'failed') EXECUTE FUNCTION check_followed_inputs();
-- Judges the run of a failed sample.
CREATE CONSTRAINT TRIGGER procedure_failure_decisions_followed_inputs AFTER INSERT ON procedure_failure_decisions DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.failed) EXECUTE FUNCTION check_followed_inputs();
-- Judges the run of a skipped sample.
CREATE CONSTRAINT TRIGGER procedure_skip_decisions_followed_inputs AFTER INSERT ON procedure_skip_decisions DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_followed_inputs();
-- Judges the run of a stopped sample.
CREATE CONSTRAINT TRIGGER procedure_step_stop_samples_followed_inputs AFTER INSERT ON procedure_step_stop_samples DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_followed_inputs();
-- Judges the run of a sample whose stop is reversed.
CREATE CONSTRAINT TRIGGER procedure_stop_reversals_followed_inputs AFTER INSERT ON procedure_stop_reversals DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_followed_inputs();

-- Rejects completing a run while a derived value its inputs give is not stored.
CREATE FUNCTION check_run_derived_values() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_derived_values(NEW.namespace_id, NEW.id, NULL::UUID, NULL::UUID, TRUE);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_run_derived_values() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_run_derived_values() FROM PUBLIC;
-- Judges the derived values at commit, once every value of the completing transaction is written.
CREATE CONSTRAINT TRIGGER procedures_derived_values AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_run_derived_values();

-- Rejects completing a run while a derived value the inputs its writer reads give is not stored.
CREATE FUNCTION check_read_run_derived_values() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.require_derived_values(NEW.namespace_id, NEW.id, NULL::UUID, NULL::UUID, TRUE);
    RETURN NULL;
END;
$$;
-- Judges the derived values on a device, which leaves the trigger reading every value to the server.
CREATE CONSTRAINT TRIGGER procedures_read_derived_values AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_read_run_derived_values();

-- Lists the origin requirements a run misses by the runs the caller reads. Under `required` the latest origin run counts, under `forbidden` any, under `hidden` any whose hidden variable the caller reads.
-- A condition counts once it is shown to hold, so a missing reading does not.
CREATE FUNCTION origin_misses(judged_namespace_id UUID, judged_id UUID)
RETURNS TABLE (requirement_template_namespace_id UUID, requirement_template_id UUID, requirement_namespace_id UUID, requirement_id UUID, presence_id TEXT, range_enforcement_id TEXT)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp SET jit = off SET plan_cache_mode = force_generic_plan AS $$
    WITH RECURSIVE asked AS (
        SELECT run.namespace_id AS run_namespace_id, run.id AS run_id, run.started_at, run.ended_at,
            requirement.procedure_template_namespace_id, requirement.procedure_template_id, requirement.namespace_id, requirement.id, requirement.presence_id, requirement.range_enforcement_id,
            requirement.input_variable_namespace_id, requirement.input_variable_id, requirement.input_value_kind_id, requirement.through_sources, requirement.maximum_age,
            requirement.required_template_namespace_id, requirement.required_template_id, requirement.required_variable_namespace_id, requirement.required_variable_id,
            requirement.hidden_variable_namespace_id, requirement.hidden_variable_id
        FROM public.procedures run
        JOIN public.procedure_template_origin_requirements requirement ON (requirement.procedure_template_namespace_id, requirement.procedure_template_id)
            = (run.procedure_template_namespace_id, run.procedure_template_id)
        WHERE (run.namespace_id, run.id) = (judged_namespace_id, judged_id)
    ),
    -- The value an input holds and every equal value passed down to it.
    passed (requirement_namespace_id, requirement_id, resource_namespace_id, resource_id, value_namespace_id, value_id) AS (
        SELECT asked.namespace_id, asked.id, read.value_resource_namespace_id, read.value_resource_id, read.value_namespace_id, read.value_id
        FROM asked
        JOIN public.frame_values_depth_0 read ON (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id)
            = (asked.run_namespace_id, asked.run_id, asked.input_variable_namespace_id, asked.input_variable_id)
        WHERE asked.input_value_kind_id <> 'asset' AND NOT EXISTS (
            SELECT 1 FROM public.frame_values_depth_0 later
            WHERE (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
                  = (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id) AND later.version > read.version)
        UNION
        SELECT passed.requirement_namespace_id, passed.requirement_id, given.passed_resource_namespace_id, given.passed_resource_id, given.passed_value_namespace_id, given.passed_value_id
        FROM passed
        JOIN public.passed_values given ON (given.procedure_namespace_id, given.procedure_id, given.value_namespace_id, given.value_id)
            = (passed.resource_namespace_id, passed.resource_id, passed.value_namespace_id, passed.value_id)
    ),
    -- The run and the variable that wrote each value, and those its outputs were handed up to.
    written (requirement_namespace_id, requirement_id, procedure_namespace_id, procedure_id, variable_namespace_id, variable_id) AS (
        SELECT passed.requirement_namespace_id, passed.requirement_id, wrote.procedure_namespace_id, wrote.procedure_id, wrote.variable_namespace_id, wrote.variable_id
        FROM passed
        JOIN public.frame_values_depth_0 wrote ON (wrote.value_resource_namespace_id, wrote.value_resource_id, wrote.value_namespace_id, wrote.value_id)
            = (passed.resource_namespace_id, passed.resource_id, passed.value_namespace_id, passed.value_id)
            AND (wrote.source_procedure_namespace_id, wrote.source_procedure_id) = (wrote.procedure_namespace_id, wrote.procedure_id)
        UNION
        SELECT written.requirement_namespace_id, written.requirement_id, child.parent_procedure_namespace_id, child.parent_procedure_id,
            binding.parent_variable_namespace_id, binding.parent_variable_id
        FROM written
        JOIN public.procedures child ON (child.namespace_id, child.id) = (written.procedure_namespace_id, written.procedure_id)
        JOIN public.procedure_template_call_bindings binding
            ON (binding.parent_template_namespace_id, binding.parent_template_id, binding.step_namespace_id, binding.step_id)
                = (child.parent_template_namespace_id, child.parent_template_id, child.step_namespace_id, child.step_id)
            AND (binding.child_template_namespace_id, binding.child_template_id, binding.child_variable_namespace_id, binding.child_variable_id)
                = (child.procedure_template_namespace_id, child.procedure_template_id, written.variable_namespace_id, written.variable_id)
            AND binding.child_direction_id = 'output'
    ),
    -- The asset an input holds and, where the requirement reads them, all it was made from.
    traced (requirement_namespace_id, requirement_id, asset_namespace_id, asset_id, through_sources) AS (
        SELECT asked.namespace_id, asked.id, given.asset_namespace_id, given.asset_id, asked.through_sources
        FROM asked
        JOIN public.held_assets given ON (given.procedure_namespace_id, given.procedure_id, given.variable_namespace_id, given.variable_id)
            = (asked.run_namespace_id, asked.run_id, asked.input_variable_namespace_id, asked.input_variable_id)
        WHERE asked.input_value_kind_id = 'asset'
        UNION
        SELECT traced.requirement_namespace_id, traced.requirement_id, made.source_asset_namespace_id, made.source_asset_id, traced.through_sources
        FROM traced
        JOIN public.asset_sources made ON (made.asset_namespace_id, made.asset_id) = (traced.asset_namespace_id, traced.asset_id)
        WHERE traced.through_sources
    ),
    reached AS (
        SELECT written.requirement_namespace_id, written.requirement_id, written.procedure_namespace_id, written.procedure_id, written.variable_namespace_id, written.variable_id
        FROM written
        UNION
        SELECT traced.requirement_namespace_id, traced.requirement_id, treated.procedure_namespace_id, treated.procedure_id, treated.variable_namespace_id, treated.variable_id
        FROM traced
        JOIN public.held_assets treated ON (treated.asset_namespace_id, treated.asset_id) = (traced.asset_namespace_id, traced.asset_id)
    ),
    -- The completed runs of any version of the required template that hold or wrote it in the variable of that name, or the runs that tell what is hidden.
    origins AS (
        SELECT asked.namespace_id AS requirement_namespace_id, asked.id AS requirement_id, asked.presence_id, asked.run_namespace_id, asked.run_id, origin.namespace_id AS origin_namespace_id, origin.id AS origin_id,
            asked.maximum_age IS NULL OR extract(epoch FROM asked.started_at)::DOUBLE PRECISION - extract(epoch FROM origin.ended_at)::DOUBLE PRECISION <= asked.maximum_age::DOUBLE PRECISION AS recent,
            origin.ended_at = max(origin.ended_at) OVER (PARTITION BY asked.namespace_id, asked.id) AS latest
        FROM asked
        JOIN public.procedure_templates named ON (named.namespace_id, named.id) = (asked.required_template_namespace_id, asked.required_template_id)
        JOIN public.procedure_template_variables wanted ON (wanted.procedure_template_namespace_id, wanted.procedure_template_id, wanted.namespace_id, wanted.id)
            = (asked.required_template_namespace_id, asked.required_template_id, asked.required_variable_namespace_id, asked.required_variable_id)
        JOIN reached ON (reached.requirement_namespace_id, reached.requirement_id) = (asked.namespace_id, asked.id)
        JOIN public.procedures origin ON (origin.namespace_id, origin.id) = (reached.procedure_namespace_id, reached.procedure_id)
        JOIN public.procedure_templates edition ON (edition.namespace_id, edition.id) = (origin.procedure_template_namespace_id, origin.procedure_template_id)
            AND (edition.first_version_namespace_id, edition.first_version_id) = (named.first_version_namespace_id, named.first_version_id)
        JOIN public.procedure_template_variables held ON (held.procedure_template_namespace_id, held.procedure_template_id, held.namespace_id, held.id)
            = (origin.procedure_template_namespace_id, origin.procedure_template_id, reached.variable_namespace_id, reached.variable_id) AND held.name = wanted.name
        LEFT JOIN public.procedure_template_variables hidden ON (hidden.procedure_template_namespace_id, hidden.procedure_template_id, hidden.namespace_id, hidden.id)
            = (asked.required_template_namespace_id, asked.required_template_id, asked.hidden_variable_namespace_id, asked.hidden_variable_id)
        WHERE (origin.namespace_id, origin.id) <> (asked.run_namespace_id, asked.run_id)
          AND CASE WHEN asked.presence_id = 'hidden' THEN EXISTS (
                SELECT 1 FROM public.recorded_readings shown
                WHERE (shown.procedure_namespace_id, shown.procedure_id) = (origin.namespace_id, origin.id) AND shown.name = hidden.name)
            ELSE origin.status_id = 'completed' AND (asked.ended_at IS NULL OR origin.ended_at <= asked.ended_at) END
    ),
    conditions AS (
        SELECT asked.namespace_id AS requirement_namespace_id, asked.id AS requirement_id, condition.namespace_id, condition.id, condition.catalog_function_id
        FROM asked
        JOIN public.procedure_template_origin_conditions condition
            ON (condition.procedure_template_namespace_id, condition.procedure_template_id, condition.requirement_namespace_id, condition.requirement_id)
                = (asked.procedure_template_namespace_id, asked.procedure_template_id, asked.namespace_id, asked.id)
    ),
    -- What each argument of each condition is, a variable of either run by its name or a value the template fixes.
    arguments AS (
        SELECT argument.condition_namespace_id, argument.condition_id, argument.position, named.name, argument.origin_variable_id IS NOT NULL AS of_origin,
            NULL::UUID AS asset_namespace_id, NULL::UUID AS asset_id, NULL::UUID AS asset_model_namespace_id, NULL::UUID AS asset_model_id,
            NULL::DOUBLE PRECISION AS float_value
        FROM (SELECT DISTINCT asked.procedure_template_namespace_id, asked.procedure_template_id FROM asked) requiring
        JOIN public.procedure_template_origin_condition_arguments argument ON (argument.procedure_template_namespace_id, argument.procedure_template_id)
            = (requiring.procedure_template_namespace_id, requiring.procedure_template_id)
        JOIN public.procedure_template_variables named ON (named.namespace_id, named.id)
            = (coalesce(argument.origin_variable_namespace_id, argument.requiring_variable_namespace_id), coalesce(argument.origin_variable_id, argument.requiring_variable_id))
            AND (named.procedure_template_namespace_id, named.procedure_template_id)
                = (CASE WHEN argument.origin_variable_id IS NOT NULL THEN argument.required_template_namespace_id ELSE argument.procedure_template_namespace_id END,
                    CASE WHEN argument.origin_variable_id IS NOT NULL THEN argument.required_template_id ELSE argument.procedure_template_id END)
        UNION ALL
        SELECT given.condition_namespace_id, given.condition_id, given.position, NULL::TEXT, FALSE,
            stored.bound_asset_namespace_id, stored.bound_asset_id, stored.bound_asset_model_namespace_id, stored.bound_asset_model_id,
            stored.float_value
        FROM (SELECT DISTINCT asked.procedure_template_namespace_id, asked.procedure_template_id FROM asked) requiring
        JOIN public.procedure_template_origin_condition_values given ON (given.procedure_template_namespace_id, given.procedure_template_id)
            = (requiring.procedure_template_namespace_id, requiring.procedure_template_id)
        JOIN public.values stored ON (stored.resource_namespace_id, stored.resource_id, stored.namespace_id, stored.id)
            = (given.procedure_template_namespace_id, given.procedure_template_id, given.namespace_id, given.id)
    ),
    -- Every condition of each origin run that counts, with what its two arguments hold. It alone reads the origin runs, whose text a device repeats at every read.
    compared AS (
        SELECT origins.requirement_namespace_id, origins.requirement_id, origins.origin_namespace_id, origins.origin_id, conditions.id AS condition_id, conditions.catalog_function_id,
            coalesce(subject.asset_namespace_id, subject_reading.asset_namespace_id) AS subject_asset_namespace_id, coalesce(subject.asset_id, subject_reading.asset_id) AS subject_asset_id,
            coalesce(bound.asset_namespace_id, bound_reading.asset_namespace_id) AS bound_asset_namespace_id, coalesce(bound.asset_id, bound_reading.asset_id) AS bound_asset_id,
            coalesce(subject.asset_model_namespace_id, subject_reading.asset_model_namespace_id) AS subject_model_namespace_id, coalesce(subject.asset_model_id, subject_reading.asset_model_id) AS subject_model_id,
            coalesce(bound.asset_model_namespace_id, bound_reading.asset_model_namespace_id) AS bound_model_namespace_id, coalesce(bound.asset_model_id, bound_reading.asset_model_id) AS bound_model_id,
            coalesce(subject.float_value, CASE WHEN subject_reading.float_value IS NOT NULL
                AND NOT public.reads_as_empty(subject_reading.value_resource_namespace_id, subject_reading.value_resource_id, subject_reading.value_namespace_id, subject_reading.value_id)
                THEN subject_reading.float_value END) AS subject_float, coalesce(bound.float_value, CASE WHEN bound_reading.float_value IS NOT NULL
                AND NOT public.reads_as_empty(bound_reading.value_resource_namespace_id, bound_reading.value_resource_id, bound_reading.value_namespace_id, bound_reading.value_id)
                THEN bound_reading.float_value END) AS bound_float
        FROM origins
        LEFT JOIN conditions ON (conditions.requirement_namespace_id, conditions.requirement_id) = (origins.requirement_namespace_id, origins.requirement_id)
        LEFT JOIN arguments subject ON (subject.condition_namespace_id, subject.condition_id) = (conditions.namespace_id, conditions.id) AND subject.position = 1
        LEFT JOIN arguments bound ON (bound.condition_namespace_id, bound.condition_id) = (conditions.namespace_id, conditions.id) AND bound.position = 2
        LEFT JOIN public.recorded_readings subject_reading ON subject_reading.name = subject.name
            AND (subject_reading.procedure_namespace_id, subject_reading.procedure_id)
                = (CASE WHEN subject.of_origin THEN origins.origin_namespace_id ELSE origins.run_namespace_id END, CASE WHEN subject.of_origin THEN origins.origin_id ELSE origins.run_id END)
        LEFT JOIN public.recorded_readings bound_reading ON bound_reading.name = bound.name
            AND (bound_reading.procedure_namespace_id, bound_reading.procedure_id)
                = (CASE WHEN bound.of_origin THEN origins.origin_namespace_id ELSE origins.run_namespace_id END, CASE WHEN bound.of_origin THEN origins.origin_id ELSE origins.run_id END)
        WHERE origins.recent AND (origins.latest OR origins.presence_id <> 'required')
    ),
    -- The requirements with an origin run that proves every condition.
    fitting AS (
        SELECT DISTINCT compared.requirement_namespace_id, compared.requirement_id
        FROM compared
        GROUP BY compared.requirement_namespace_id, compared.requirement_id, compared.origin_namespace_id, compared.origin_id
        HAVING count(DISTINCT compared.condition_id) = count(DISTINCT CASE WHEN public.constraint_holds(compared.catalog_function_id,
            compared.subject_float, compared.subject_asset_namespace_id, compared.subject_asset_id, compared.subject_model_namespace_id, compared.subject_model_id,
            compared.bound_float, compared.bound_asset_namespace_id, compared.bound_asset_id, compared.bound_model_namespace_id, compared.bound_model_id)
            THEN compared.condition_id END)
    )
    SELECT asked.procedure_template_namespace_id, asked.procedure_template_id, asked.namespace_id, asked.id, asked.presence_id, asked.range_enforcement_id
    FROM asked
    LEFT JOIN fitting ON (fitting.requirement_namespace_id, fitting.requirement_id) = (asked.namespace_id, asked.id)
    WHERE (asked.presence_id <> 'required') = (fitting.requirement_id IS NOT NULL)
$$;
ALTER FUNCTION origin_misses(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION origin_misses(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION origin_misses(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Stores the judgement of the server on a requirement of a run its caller writes, naming the recorder under `hidden`. Clients judge as themselves, and only a trigger may store what they found. It lives in `authz` because a device registers every function clients may call in `public`.
CREATE FUNCTION authz.flag_origin_miss(flagged_namespace_id UUID, flagged_id UUID, missed_template_namespace_id UUID, missed_template_id UUID, missed_namespace_id UUID, missed_id UUID, recorder_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF pg_trigger_depth() = 0 THEN
        RAISE EXCEPTION 'Origin flags are written by the server' USING ERRCODE = 'insufficient_privilege';
    END IF;
    INSERT INTO public.procedure_origin_flags (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id,
        requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id, presence_id, person_id)
    SELECT run.namespace_id, gen_random_uuid(), run.organization_namespace_id, run.organization_id, run.namespace_id, run.id,
        missed_template_namespace_id, missed_template_id, missed_namespace_id, missed_id, requirement.presence_id, recorder_id
    FROM public.procedures run
    JOIN public.procedure_template_origin_requirements requirement ON (requirement.procedure_template_namespace_id, requirement.procedure_template_id, requirement.namespace_id, requirement.id)
        = (missed_template_namespace_id, missed_template_id, missed_namespace_id, missed_id)
    WHERE (run.namespace_id, run.id) = (flagged_namespace_id, flagged_id)
      AND ((run.organization_namespace_id, run.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (run.namespace_id, run.id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
    ON CONFLICT DO NOTHING;
END;
$$;
ALTER FUNCTION authz.flag_origin_miss(UUID, UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION authz.flag_origin_miss(UUID, UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION authz.flag_origin_miss(UUID, UUID, UUID, UUID, UUID, UUID, UUID) TO authenticated, bot_installation, delegated;
GRANT SELECT, INSERT ON procedure_origin_flags TO aps_writer;

-- Flags each strict origin requirement a completed run misses without a reason, by the runs its writer reads.
CREATE FUNCTION flag_missed_origins() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND requirement.presence_id IN ('required', 'forbidden') AND requirement.range_enforcement_id = 'strict'
    ) THEN
        RETURN NULL;
    END IF;
    PERFORM authz.flag_origin_miss(NEW.namespace_id, NEW.id, missed.requirement_template_namespace_id, missed.requirement_template_id,
        missed.requirement_namespace_id, missed.requirement_id, NULL::UUID)
    FROM public.origin_misses(NEW.namespace_id, NEW.id) missed
    WHERE missed.presence_id <> 'hidden' AND missed.range_enforcement_id = 'strict'
      AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations explained
            WHERE (explained.procedure_namespace_id, explained.procedure_id) = (NEW.namespace_id, NEW.id)
              AND (explained.requirement_template_namespace_id, explained.requirement_template_id, explained.requirement_namespace_id, explained.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id) AND explained.reason IS NOT NULL);
    RETURN NULL;
END;
$$;
-- Judges the origins of a run when it completes. The server alone flags, so an uploaded run always stands.
CREATE CONSTRAINT TRIGGER procedures_origin_flags AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.status_id = 'completed') EXECUTE FUNCTION flag_missed_origins();

-- Rejects completing a run that misses a strict origin requirement with neither a reason nor a flag, so on a device, where nothing flags.
CREATE FUNCTION check_missed_origins() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND requirement.presence_id IN ('required', 'forbidden') AND requirement.range_enforcement_id = 'strict'
    ) THEN
        RETURN NULL;
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.origin_misses(NEW.namespace_id, NEW.id) missed
        WHERE missed.presence_id <> 'hidden' AND missed.range_enforcement_id = 'strict'
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations explained
            WHERE (explained.procedure_namespace_id, explained.procedure_id) = (NEW.namespace_id, NEW.id)
              AND (explained.requirement_template_namespace_id, explained.requirement_template_id, explained.requirement_namespace_id, explained.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id) AND explained.reason IS NOT NULL)
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_flags flagged
            WHERE (flagged.procedure_namespace_id, flagged.procedure_id) = (NEW.namespace_id, NEW.id)
              AND (flagged.requirement_template_namespace_id, flagged.requirement_template_id, flagged.requirement_namespace_id, flagged.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id))
    ) THEN
        RAISE EXCEPTION 'Strict origin requirement needs a reason' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
-- Asks on the device for the reason of a missed strict origin. Its name sorts after the trigger that flags, whose flag satisfies it on the server.
CREATE CONSTRAINT TRIGGER procedures_origins AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.status_id = 'completed') EXECUTE FUNCTION check_missed_origins();

-- Names, on the server, the recorder of a value who reads what a requirement hides and did not answer for it.
CREATE FUNCTION flag_unblinded_value() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND requirement.presence_id = 'hidden'
    ) THEN
        RETURN NULL;
    END IF;
    PERFORM authz.flag_origin_miss(NEW.procedure_namespace_id, NEW.procedure_id, missed.requirement_template_namespace_id, missed.requirement_template_id,
        missed.requirement_namespace_id, missed.requirement_id, NEW.recorded_by_id)
    FROM public.origin_misses(NEW.procedure_namespace_id, NEW.procedure_id) missed
    WHERE missed.presence_id = 'hidden'
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations answered
            WHERE (answered.procedure_namespace_id, answered.procedure_id) = (NEW.procedure_namespace_id, NEW.procedure_id) AND answered.person_id = NEW.recorded_by_id
              AND (answered.requirement_template_namespace_id, answered.requirement_template_id, answered.requirement_namespace_id, answered.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id));
    RETURN NULL;
END;
$$;
CREATE CONSTRAINT TRIGGER procedure_values_blinding_flags AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.recorded_by_id IS NOT NULL) EXECUTE FUNCTION flag_unblinded_value();
-- Refuses a value whose recorder reads what a requirement hides and is named by neither an answer nor a flag, so on a device, where nothing flags. The answer is stored with the value because access changes later.
CREATE FUNCTION check_unblinded_value() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND requirement.presence_id = 'hidden'
    ) THEN
        RETURN NULL;
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.origin_misses(NEW.procedure_namespace_id, NEW.procedure_id) missed
        WHERE missed.presence_id = 'hidden'
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations answered
            WHERE (answered.procedure_namespace_id, answered.procedure_id) = (NEW.procedure_namespace_id, NEW.procedure_id) AND answered.person_id = NEW.recorded_by_id
              AND (answered.requirement_template_namespace_id, answered.requirement_template_id, answered.requirement_namespace_id, answered.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id))
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_flags flagged
            WHERE (flagged.procedure_namespace_id, flagged.procedure_id) = (NEW.procedure_namespace_id, NEW.procedure_id) AND flagged.person_id = NEW.recorded_by_id
              AND (flagged.requirement_template_namespace_id, flagged.requirement_template_id, flagged.requirement_namespace_id, flagged.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id))
    ) THEN
        RAISE EXCEPTION 'Recorder reads the hidden value' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
-- Its name sorts after the trigger that flags, whose flag satisfies it on the server.
CREATE CONSTRAINT TRIGGER procedure_values_blindings AFTER INSERT ON procedure_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.recorded_by_id IS NOT NULL) EXECUTE FUNCTION check_unblinded_value();

-- Names, on the server, the recorder of a property a run writes who reads what a requirement hides and did not answer for it.
CREATE FUNCTION flag_unblinded_property() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF (SELECT authz.user_id()) IS NULL OR NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.writing_procedure_template_namespace_id, NEW.writing_procedure_template_id) AND requirement.presence_id = 'hidden'
    ) THEN
        RETURN NULL;
    END IF;
    PERFORM authz.flag_origin_miss(NEW.writing_procedure_namespace_id, NEW.writing_procedure_id, missed.requirement_template_namespace_id, missed.requirement_template_id,
        missed.requirement_namespace_id, missed.requirement_id, (SELECT authz.user_id()))
    FROM public.origin_misses(NEW.writing_procedure_namespace_id, NEW.writing_procedure_id) missed
    WHERE missed.presence_id = 'hidden'
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations answered
            WHERE (answered.procedure_namespace_id, answered.procedure_id) = (NEW.writing_procedure_namespace_id, NEW.writing_procedure_id) AND answered.person_id = (SELECT authz.user_id())
              AND (answered.requirement_template_namespace_id, answered.requirement_template_id, answered.requirement_namespace_id, answered.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id));
    RETURN NULL;
END;
$$;
CREATE CONSTRAINT TRIGGER asset_property_values_blinding_flags AFTER INSERT ON asset_property_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.writing_procedure_id IS NOT NULL) EXECUTE FUNCTION flag_unblinded_property();
-- Refuses a property a run writes whose recorder reads what a requirement hides and is named by neither an answer nor a flag, so on a device, where nothing flags. The answer is stored with the value because access changes later.
CREATE FUNCTION check_unblinded_property() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF (SELECT authz.user_id()) IS NULL OR NOT EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.writing_procedure_template_namespace_id, NEW.writing_procedure_template_id) AND requirement.presence_id = 'hidden'
    ) THEN
        RETURN NULL;
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.origin_misses(NEW.writing_procedure_namespace_id, NEW.writing_procedure_id) missed
        WHERE missed.presence_id = 'hidden'
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_deviations answered
            WHERE (answered.procedure_namespace_id, answered.procedure_id) = (NEW.writing_procedure_namespace_id, NEW.writing_procedure_id) AND answered.person_id = (SELECT authz.user_id())
              AND (answered.requirement_template_namespace_id, answered.requirement_template_id, answered.requirement_namespace_id, answered.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id))
          AND NOT EXISTS (
            SELECT 1 FROM public.procedure_origin_flags flagged
            WHERE (flagged.procedure_namespace_id, flagged.procedure_id) = (NEW.writing_procedure_namespace_id, NEW.writing_procedure_id) AND flagged.person_id = (SELECT authz.user_id())
              AND (flagged.requirement_template_namespace_id, flagged.requirement_template_id, flagged.requirement_namespace_id, flagged.requirement_id)
                  = (missed.requirement_template_namespace_id, missed.requirement_template_id, missed.requirement_namespace_id, missed.requirement_id))
    ) THEN
        RAISE EXCEPTION 'Recorder reads the hidden value' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
-- Its name sorts after the trigger that flags, whose flag satisfies it on the server.
CREATE CONSTRAINT TRIGGER asset_property_values_blindings AFTER INSERT ON asset_property_values DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (NEW.writing_procedure_id IS NOT NULL) EXECUTE FUNCTION check_unblinded_property();

-- Refuses completing a run while a recorder who read what a strict requirement hides gave no reason. It is judged at once, so a flag raised by the same upload refuses nothing.
CREATE FUNCTION check_blinding_reasons() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_origin_requirements requirement
        WHERE (requirement.procedure_template_namespace_id, requirement.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND requirement.presence_id = 'hidden' AND requirement.range_enforcement_id = 'strict'
          AND (EXISTS (
                SELECT 1 FROM public.procedure_origin_deviations unexplained
                WHERE (unexplained.procedure_namespace_id, unexplained.procedure_id) = (NEW.namespace_id, NEW.id) AND unexplained.reason IS NULL
                  AND (unexplained.requirement_namespace_id, unexplained.requirement_id) = (requirement.namespace_id, requirement.id))
            OR EXISTS (
                SELECT 1 FROM public.procedure_origin_flags flagged
                WHERE (flagged.procedure_namespace_id, flagged.procedure_id) = (NEW.namespace_id, NEW.id)
                  AND (flagged.requirement_namespace_id, flagged.requirement_id) = (requirement.namespace_id, requirement.id)
                  AND NOT EXISTS (
                    SELECT 1 FROM public.procedure_origin_deviations explained
                    WHERE (explained.procedure_namespace_id, explained.procedure_id, explained.requirement_namespace_id, explained.requirement_id, explained.person_id)
                          = (flagged.procedure_namespace_id, flagged.procedure_id, flagged.requirement_namespace_id, flagged.requirement_id, flagged.person_id) AND explained.reason IS NOT NULL)))
    ) THEN
        RAISE EXCEPTION 'Strict blinding requirement needs a reason' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
CREATE TRIGGER procedures_blindings AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_blinding_reasons();

-- Refuses a run that ends completed while an output that is neither nullable nor defaulted has no value outside an aborted attempt.
CREATE FUNCTION check_required_outputs() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_variables variable
        JOIN public.value_declarations declaration ON (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id)
            = (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.namespace_id, variable.id)
        WHERE (variable.procedure_template_namespace_id, variable.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
          AND variable.direction_id = 'output' AND NOT declaration.nullable
          AND declaration.default_float IS NULL AND declaration.default_integer IS NULL AND declaration.default_boolean IS NULL AND declaration.default_text IS NULL
          AND NOT EXISTS (
              SELECT 1 FROM public.declaration_choices choice
              WHERE (choice.resource_namespace_id, choice.resource_id, choice.declaration_namespace_id, choice.declaration_id)
                    = (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id) AND choice.is_default)
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_template_derived_variables derived
              WHERE (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
                    = (declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id))
          AND NOT EXISTS (
              SELECT 1 FROM public.frame_values written
              WHERE (written.procedure_namespace_id, written.procedure_id) = (NEW.namespace_id, NEW.id)
                AND (written.variable_namespace_id, written.variable_id) = (variable.namespace_id, variable.id)
                AND NOT written.aborted)
    ) THEN
        RAISE EXCEPTION 'Required output is missing' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_required_outputs() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_required_outputs() FROM PUBLIC;
-- Rejects a completion that leaves a required output without a value.
CREATE CONSTRAINT TRIGGER procedures_required_outputs AFTER UPDATE OF status_id ON procedures DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.status_id <> 'completed' AND NEW.status_id = 'completed') EXECUTE FUNCTION check_required_outputs();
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
    WHERE ((child.namespace_id, child.id) = (checked_namespace_id, checked_id) OR (child.parent_procedure_namespace_id, child.parent_procedure_id) = (checked_namespace_id, checked_id)) AND child.started_at < parent.started_at
    LIMIT 1;
    IF inner_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % starts before its parent % started', inner_id, outer_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT child.id, parent.id INTO inner_id, outer_id
    FROM public.procedures child
    JOIN public.procedures parent ON (parent.namespace_id, parent.id) = (child.parent_procedure_namespace_id, child.parent_procedure_id) AND (parent.organization_namespace_id, parent.organization_id) = (child.organization_namespace_id, child.organization_id)
    JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (child.parent_template_namespace_id, child.parent_template_id) AND (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
    WHERE ((child.namespace_id, child.id) = (checked_namespace_id, checked_id) OR (child.parent_procedure_namespace_id, child.parent_procedure_id) = (checked_namespace_id, checked_id)) AND child.ended_at > parent.ended_at
      AND step.blocking
    LIMIT 1;
    IF inner_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % ends after its parent % ended', inner_id, outer_id
            USING ERRCODE = 'check_violation';
    END IF;
    -- The checked run is the successor of each pair of the first arm and the predecessor of each pair of the second.
    SELECT successor.id, predecessor.id INTO inner_id, outer_id
    FROM (
        SELECT checked.namespace_id AS successor_namespace_id, checked.id AS successor_id, sibling.namespace_id AS predecessor_namespace_id, sibling.id AS predecessor_id
        FROM public.procedures checked
        JOIN public.procedures sibling ON (sibling.parent_procedure_namespace_id, sibling.parent_procedure_id) = (checked.parent_procedure_namespace_id, checked.parent_procedure_id) AND (sibling.organization_namespace_id, sibling.organization_id) = (checked.organization_namespace_id, checked.organization_id)
        WHERE (checked.namespace_id, checked.id) = (checked_namespace_id, checked_id)
        UNION ALL
        SELECT sibling.namespace_id, sibling.id, checked.namespace_id, checked.id
        FROM public.procedures checked
        JOIN public.procedures sibling ON (sibling.parent_procedure_namespace_id, sibling.parent_procedure_id) = (checked.parent_procedure_namespace_id, checked.parent_procedure_id) AND (sibling.organization_namespace_id, sibling.organization_id) = (checked.organization_namespace_id, checked.organization_id)
        WHERE (checked.namespace_id, checked.id) = (checked_namespace_id, checked_id)
    ) pair
    JOIN public.procedures successor ON (successor.namespace_id, successor.id) = (pair.successor_namespace_id, pair.successor_id)
    JOIN public.procedures predecessor ON (predecessor.namespace_id, predecessor.id) = (pair.predecessor_namespace_id, pair.predecessor_id)
    WHERE predecessor.status_id <> 'aborted'
      AND successor.started_at < predecessor.ended_at
      AND EXISTS (
          SELECT 1 FROM public.procedure_template_steps successor_step, public.procedure_template_steps predecessor_step
          WHERE (successor_step.parent_template_namespace_id, successor_step.parent_template_id) = (successor.parent_template_namespace_id, successor.parent_template_id) AND (successor_step.namespace_id, successor_step.id) = (successor.step_namespace_id, successor.step_id)
            AND (predecessor_step.parent_template_namespace_id, predecessor_step.parent_template_id) = (predecessor.parent_template_namespace_id, predecessor.parent_template_id) AND (predecessor_step.namespace_id, predecessor_step.id) = (predecessor.step_namespace_id, predecessor.step_id) AND predecessor_step.blocking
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
            OR EXISTS (SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id) WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.for_each_asset_namespace_id, outcome.for_each_asset_id, outcome.organization_namespace_id, outcome.organization_id) = (OLD.procedure_namespace_id, OLD.procedure_id, OLD.asset_namespace_id, OLD.asset_id, OLD.organization_namespace_id, OLD.organization_id))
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
        WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND (slot.namespace_id, slot.id) = (NEW.slot_namespace_id, NEW.slot_id)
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
            JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (child.parent_template_namespace_id, child.parent_template_id) AND (step.namespace_id, step.id) = (child.step_namespace_id, child.step_id)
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
            PERFORM public.require_flow_ready(NEW.procedure_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.parent_template_namespace_id, NEW.parent_template_id, run_step_namespace_id, run_step_id,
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
-- Supports lookups by `asset_id` and the foreign key check from `assets`.
CREATE INDEX ON asset_uses (asset_namespace_id, asset_id);
-- Supports lookups by `procedure_id`.
CREATE INDEX ON asset_uses (procedure_namespace_id, procedure_id);
-- Supports lookups by `status_id`.
CREATE INDEX ON asset_uses (status_id);
INSERT INTO table_names (id) VALUES ('asset_uses');
REVOKE ALL ON asset_uses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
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
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM public.readable_runs()))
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
REVOKE ALL ON asset_lifecycle_facts FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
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
CREATE FUNCTION instructed_parameter_value(checked_procedure_namespace_id UUID, checked_procedure_id UUID, checked_template_namespace_id UUID, checked_template_id UUID, checked_parameter_namespace_id UUID, checked_parameter_id UUID,
    OUT number_value DOUBLE PRECISION, OUT text_value TEXT, OUT boolean_value BOOLEAN)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT coalesce(fixed.number_value, parameter.default_number), coalesce(fixed.text_value, parameter.default_text), coalesce(fixed.boolean_value, parameter.default_boolean)
    FROM public.procedures run
    JOIN public.procedure_template_parameters parameter
        ON (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
    LEFT JOIN public.procedure_template_step_parameters fixed
        ON (fixed.step_namespace_id, fixed.step_id, fixed.parent_template_namespace_id, fixed.parent_template_id) = (run.step_namespace_id, run.step_id, run.parent_template_namespace_id, run.parent_template_id)
        AND (fixed.child_template_namespace_id, fixed.child_template_id, fixed.parameter_namespace_id, fixed.parameter_id)
            = (parameter.procedure_template_namespace_id, parameter.procedure_template_id, parameter.namespace_id, parameter.id)
    WHERE (run.namespace_id, run.id) = (checked_procedure_namespace_id, checked_procedure_id)
      AND (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (checked_template_namespace_id, checked_template_id)
      AND (parameter.namespace_id, parameter.id) = (checked_parameter_namespace_id, checked_parameter_id)
$$;
ALTER FUNCTION instructed_parameter_value(UUID, UUID, UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION instructed_parameter_value(UUID, UUID, UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Copies into a new `procedure_parameter_values` row the value its run was
-- instructed to use.
CREATE FUNCTION initialize_procedure_parameter_values_instructed() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    instructed RECORD;
BEGIN
    SELECT * INTO instructed FROM public.instructed_parameter_value(NEW.procedure_namespace_id, NEW.procedure_id, NEW.procedure_template_namespace_id, NEW.procedure_template_id,
        NEW.parameter_namespace_id, NEW.parameter_id);
    NEW.instructed_number_value := instructed.number_value;
    NEW.instructed_text_value := instructed.text_value;
    NEW.instructed_boolean_value := instructed.boolean_value;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_procedure_parameter_values_instructed() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_procedure_parameter_values_instructed() FROM PUBLIC;
-- Gives a new parameter value the value its run was instructed to use.
CREATE TRIGGER procedure_parameter_values_instructed_initialize BEFORE INSERT ON procedure_parameter_values
    FOR EACH ROW EXECUTE FUNCTION initialize_procedure_parameter_values_instructed();

-- Rejects recording a parameter value on a closed procedure, except a value
-- of a parameter fillable after close on a completed one.
CREATE FUNCTION guard_procedure_parameter_value() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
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
            WHERE (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND (parameter.namespace_id, parameter.id) = (NEW.parameter_namespace_id, NEW.parameter_id) AND parameter.fillable_after_close
        )) THEN
        RAISE EXCEPTION 'procedure % is %, so its parameter values cannot change', NEW.procedure_id, NEW.status_id
            USING ERRCODE = 'check_violation';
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
    JOIN public.procedure_template_parameters parameter ON (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (recorded.procedure_template_namespace_id, recorded.procedure_template_id) AND (parameter.namespace_id, parameter.id) = (recorded.parameter_namespace_id, recorded.parameter_id)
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
                SELECT 1 FROM public.procedure_decisions outcome
        JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
                WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.step_namespace_id, outcome.step_id, outcome.iteration) = (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, run.iteration)
                  AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (binding.asset_namespace_id, binding.asset_id)
                  AND loop_decision.outcome_id = 'failed'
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
    JOIN public.procedure_template_parameters parameter ON (parameter.procedure_template_namespace_id, parameter.procedure_template_id) = (recorded.procedure_template_namespace_id, recorded.procedure_template_id) AND (parameter.namespace_id, parameter.id) = (recorded.parameter_namespace_id, recorded.parameter_id)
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

-- The values the frame of a decision holds for its sample. A loop decision reads what its own step wrote at the pass it decides, any other decision what the last pass wrote.
-- A previous variable reads the variable it follows one pass earlier.
CREATE VIEW procedure_decision_frames WITH (security_invoker = true) AS
SELECT decision.namespace_id, decision.id, reading.namespace_id AS variable_namespace_id, reading.id AS variable_id, held.value_namespace_id, held.value_id, held.value_resource_namespace_id, held.value_resource_id, held.version
FROM public.procedure_decisions decision
JOIN public.procedure_template_variables reading ON (reading.procedure_template_namespace_id, reading.procedure_template_id) = (decision.parent_template_namespace_id, decision.parent_template_id)
JOIN public.frame_values held ON (held.procedure_namespace_id, held.procedure_id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id)
    AND (held.variable_namespace_id, held.variable_id) = (coalesce(reading.previous_of_variable_namespace_id, reading.namespace_id), coalesce(reading.previous_of_variable_id, reading.id))
    AND NOT held.aborted AND held.status_id <> 'failed'
LEFT JOIN (SELECT DISTINCT binding.step_namespace_id, binding.step_id, binding.parent_variable_namespace_id, binding.parent_variable_id
        FROM public.procedure_template_call_bindings binding WHERE binding.child_direction_id = 'output') written
    ON (written.step_namespace_id, written.step_id, written.parent_variable_namespace_id, written.parent_variable_id)
        = (decision.step_namespace_id, decision.step_id, held.variable_namespace_id, held.variable_id)
LEFT JOIN public.procedure_template_derived_variables derived ON (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
    = (reading.procedure_template_namespace_id, reading.procedure_template_id, held.variable_namespace_id, held.variable_id)
WHERE (held.sample_asset_id IS NULL AND reading.previous_of_variable_id IS NULL AND (derived.variable_id IS NULL
        OR held.iteration = public.readable_derived_pass(decision.parent_procedure_namespace_id, decision.parent_procedure_id, held.variable_namespace_id, held.variable_id,
            CASE WHEN public.step_feeds(decision.step_namespace_id, decision.step_id, held.variable_namespace_id, held.variable_id) THEN decision.iteration END)))
    OR ((held.sample_asset_namespace_id, held.sample_asset_id) = (decision.for_each_asset_namespace_id, decision.for_each_asset_id)
        AND held.iteration + (CASE WHEN reading.previous_of_variable_id IS NULL THEN 0 ELSE 1 END)::BIGINT = CASE WHEN written.step_id IS NOT NULL AND decision.decision_kind_id = 'loop' THEN decision.iteration ELSE (
            SELECT max(latest.iteration) FROM public.frame_values latest
            WHERE (latest.procedure_namespace_id, latest.procedure_id, latest.variable_namespace_id, latest.variable_id, latest.sample_asset_namespace_id, latest.sample_asset_id)
                = (held.procedure_namespace_id, held.procedure_id, held.variable_namespace_id, held.variable_id, held.sample_asset_namespace_id, held.sample_asset_id)
              AND NOT latest.aborted AND latest.status_id <> 'failed' AND (written.step_id IS NULL OR latest.iteration <= decision.iteration)) END);
COMMENT ON VIEW procedure_decision_frames IS 'Each value a rule reads for the sample and pass of a decision, by the variable that holds it.';
-- The rules that propose each branch or loop decision, the rule of the repeated step or those of its alternatives.
CREATE VIEW procedure_decision_rules WITH (security_invoker = true) AS
SELECT decision.namespace_id, decision.id, step.decision_rule_namespace_id AS rule_namespace_id, step.decision_rule_id AS rule_id
FROM public.procedure_decisions decision
JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
    = (decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id)
WHERE decision.decision_kind_id = 'loop' AND step.decision_rule_id IS NOT NULL
UNION ALL
SELECT decision.namespace_id, decision.id, alternative.rule_namespace_id, alternative.rule_id
FROM public.procedure_decisions decision
JOIN public.procedure_template_step_alternatives alternative ON (alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.step_namespace_id, alternative.step_id)
    = (decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id)
WHERE decision.decision_kind_id = 'branch' AND alternative.rule_id IS NOT NULL;
COMMENT ON VIEW procedure_decision_rules IS 'Each rule that proposes the outcome of a branch or loop decision.';
-- The decisions a later value puts in question, until an evaluation answers that value.
CREATE VIEW procedure_decision_flags WITH (security_invoker = true) AS
SELECT flagged.* FROM (
    SELECT input.decision_namespace_id, input.decision_id, input.namespace_id AS input_namespace_id, input.id AS input_id,
        later.namespace_id AS value_namespace_id, later.id AS value_id, later.procedure_namespace_id AS value_resource_namespace_id, later.procedure_id AS value_resource_id
    FROM public.procedure_decision_inputs input
    JOIN public.procedure_values read ON (read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)
        = (input.value_resource_namespace_id, input.value_resource_id, input.value_namespace_id, input.value_id)
    JOIN public.procedure_values later ON (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id)
        = (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id) AND later.iteration = read.iteration AND later.version > read.version
    WHERE NOT EXISTS (SELECT 1 FROM public.procedure_values newest
        WHERE (newest.procedure_namespace_id, newest.procedure_id, newest.variable_namespace_id, newest.variable_id)
            = (later.procedure_namespace_id, later.procedure_id, later.variable_namespace_id, later.variable_id) AND newest.iteration = later.iteration AND newest.version > later.version)
      -- A correction in a run the deciding run no longer reads through its binding asks nothing.
      AND NOT EXISTS (SELECT 1 FROM public.procedure_decisions decision
        JOIN public.procedure_bound_values bound ON (bound.procedure_namespace_id, bound.procedure_id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id)
        WHERE (decision.namespace_id, decision.id) = (input.decision_namespace_id, input.decision_id)
          AND (bound.source_procedure_namespace_id, bound.source_procedure_id, bound.source_variable_namespace_id, bound.source_variable_id)
              = (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id)
          AND NOT EXISTS (SELECT 1 FROM public.procedure_decision_frames current
            WHERE (current.namespace_id, current.id, current.value_resource_namespace_id, current.value_resource_id, current.value_namespace_id, current.value_id)
                = (decision.namespace_id, decision.id, read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)))
    UNION ALL
    SELECT input.decision_namespace_id, input.decision_id, input.namespace_id, input.id, later.namespace_id, later.id, later.asset_namespace_id, later.asset_id
    FROM public.procedure_decision_inputs input
    JOIN public.asset_property_values read ON (read.asset_namespace_id, read.asset_id, read.namespace_id, read.id)
        = (input.value_resource_namespace_id, input.value_resource_id, input.value_namespace_id, input.value_id)
    JOIN public.asset_property_values later ON (later.asset_namespace_id, later.asset_id, later.declaration_namespace_id, later.declaration_id, later.holds_from)
        = (read.asset_namespace_id, read.asset_id, read.declaration_namespace_id, read.declaration_id, read.holds_from) AND later.version > read.version
    WHERE NOT EXISTS (SELECT 1 FROM public.asset_property_values newest
        WHERE (newest.asset_namespace_id, newest.asset_id, newest.declaration_namespace_id, newest.declaration_id, newest.holds_from)
            = (later.asset_namespace_id, later.asset_id, later.declaration_namespace_id, later.declaration_id, later.holds_from) AND newest.version > later.version)
    UNION ALL
    SELECT input.decision_namespace_id, input.decision_id, input.namespace_id, input.id, held.value_namespace_id, held.value_id, held.value_resource_namespace_id, held.value_resource_id
    FROM public.procedure_decision_inputs input
    JOIN public.procedure_decision_frames held ON (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id)
        = (input.decision_namespace_id, input.decision_id, input.unwritten_variable_namespace_id, input.unwritten_variable_id)
    WHERE NOT EXISTS (SELECT 1 FROM public.procedure_decision_frames newest
        WHERE (newest.namespace_id, newest.id, newest.variable_namespace_id, newest.variable_id, newest.value_resource_namespace_id, newest.value_resource_id)
            = (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id, held.value_resource_namespace_id, held.value_resource_id) AND newest.version > held.version)
    UNION ALL
    SELECT input.decision_namespace_id, input.decision_id, input.namespace_id, input.id, held.value_namespace_id, held.value_id, held.value_resource_namespace_id, held.value_resource_id
    FROM public.procedure_decision_inputs input
    JOIN public.procedure_decisions decision ON (decision.namespace_id, decision.id) = (input.decision_namespace_id, input.decision_id)
    JOIN public.procedure_values read ON (read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)
        = (input.value_resource_namespace_id, input.value_resource_id, input.value_namespace_id, input.value_id)
    JOIN public.procedure_bound_values bound ON (bound.procedure_namespace_id, bound.procedure_id, bound.source_procedure_namespace_id, bound.source_procedure_id, bound.source_variable_namespace_id, bound.source_variable_id)
        = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id)
    JOIN public.procedure_decision_frames held ON (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id)
        = (decision.namespace_id, decision.id, bound.variable_namespace_id, bound.variable_id)
    WHERE NOT EXISTS (SELECT 1 FROM public.procedure_decision_frames newer
        WHERE (newer.namespace_id, newer.id, newer.variable_namespace_id, newer.variable_id) = (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id)
          AND (newer.version > held.version
            OR (newer.value_resource_namespace_id, newer.value_resource_id, newer.value_namespace_id, newer.value_id) = (read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)))
) flagged
WHERE NOT EXISTS (SELECT 1 FROM public.procedure_decision_evaluations evaluation
    WHERE (evaluation.decision_namespace_id, evaluation.decision_id, evaluation.value_resource_namespace_id, evaluation.value_resource_id, evaluation.value_namespace_id, evaluation.value_id)
        = (flagged.decision_namespace_id, flagged.decision_id, flagged.value_resource_namespace_id, flagged.value_resource_id, flagged.value_namespace_id, flagged.value_id))
UNION
SELECT input.decision_namespace_id, input.decision_id, input.namespace_id, input.id, latest.namespace_id, latest.id, latest.procedure_namespace_id, latest.procedure_id
FROM public.procedure_decision_inputs input
JOIN public.procedure_values read ON (read.procedure_namespace_id, read.procedure_id, read.namespace_id, read.id)
    = (input.value_resource_namespace_id, input.value_resource_id, input.value_namespace_id, input.value_id)
JOIN public.procedure_template_derived_variables derived ON (derived.resource_namespace_id, derived.resource_id, derived.variable_namespace_id, derived.variable_id)
    = (read.procedure_template_namespace_id, read.procedure_template_id, read.variable_namespace_id, read.variable_id)
JOIN public.procedure_values latest ON (latest.procedure_namespace_id, latest.procedure_id, latest.variable_namespace_id, latest.variable_id, latest.iteration)
    = (read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id, read.iteration)
WHERE NOT EXISTS (SELECT 1 FROM public.procedure_values newest
    WHERE (newest.procedure_namespace_id, newest.procedure_id, newest.variable_namespace_id, newest.variable_id, newest.iteration)
        = (latest.procedure_namespace_id, latest.procedure_id, latest.variable_namespace_id, latest.variable_id, latest.iteration) AND newest.version > latest.version)
  AND public.readable_derived_pass(read.procedure_namespace_id, read.procedure_id, read.variable_namespace_id, read.variable_id, read.iteration) IS DISTINCT FROM read.iteration;
COMMENT ON VIEW procedure_decision_flags IS 'Each decision whose rule read a value replaced since or empty since, or found none where one was written since, with the current value no evaluation answered yet.';
REVOKE ALL ON procedure_decision_frames, procedure_decision_rules, procedure_decision_flags FROM PUBLIC;
GRANT SELECT ON procedure_decision_frames, procedure_decision_rules, procedure_decision_flags TO aps_writer;
GRANT SELECT ON procedure_decision_inputs TO aps_writer;

-- Rejects a decision without the proposal its rule could give, or without a reason where the rule could give none.
CREATE FUNCTION require_decision_basis(checked_namespace_id UUID, checked_id UUID) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    decision public.procedure_decisions;
BEGIN
    SELECT * INTO decision FROM public.procedure_decisions root WHERE (root.namespace_id, root.id) = (checked_namespace_id, checked_id);
    IF EXISTS (
        SELECT 1 FROM public.procedure_decision_rules ruled WHERE (ruled.namespace_id, ruled.id) = (decision.namespace_id, decision.id)
    ) THEN
        IF NOT EXISTS (
            SELECT 1 FROM public.procedure_decision_rules ruled
            JOIN public.procedure_template_rule_reads reading ON (reading.procedure_template_namespace_id, reading.procedure_template_id, reading.rule_namespace_id, reading.rule_id)
                = (decision.parent_template_namespace_id, decision.parent_template_id, ruled.rule_namespace_id, ruled.rule_id)
            JOIN public.procedure_template_variables variable ON (variable.procedure_template_namespace_id, variable.procedure_template_id, variable.name, variable.organization_namespace_id, variable.organization_id)
                = (reading.procedure_template_namespace_id, reading.procedure_template_id, reading.name, reading.organization_namespace_id, reading.organization_id)
            WHERE (ruled.namespace_id, ruled.id) = (decision.namespace_id, decision.id) AND NOT EXISTS (
                SELECT 1 FROM public.procedure_decision_frames held
                WHERE (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id) = (decision.namespace_id, decision.id, variable.namespace_id, variable.id))
        ) THEN
            RAISE EXCEPTION 'Decision requires its proposal' USING ERRCODE = 'check_violation';
        END IF;
        IF decision.override_reason IS NULL THEN
            RAISE EXCEPTION 'Decision override requires a reason' USING ERRCODE = 'check_violation';
        END IF;
    END IF;
END;
$$;
ALTER FUNCTION require_decision_basis(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_decision_basis(UUID, UUID) FROM PUBLIC;

-- Checks what a rule read and lacked against the frame of its decision.
CREATE FUNCTION guard_decision_input() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM public.procedure_decision_frames held
        WHERE (held.namespace_id, held.id, held.variable_namespace_id, held.variable_id)
            = (NEW.decision_namespace_id, NEW.decision_id, NEW.unwritten_variable_namespace_id, NEW.unwritten_variable_id)) THEN
        RAISE EXCEPTION 'Unwritten read names a written variable' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_decision_input() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_decision_input() FROM PUBLIC;
-- Rejects an unwritten read of a variable the frame holds for the sample.
CREATE TRIGGER procedure_decision_inputs_guard BEFORE INSERT ON procedure_decision_inputs
    FOR EACH ROW WHEN (NEW.unwritten_variable_id IS NOT NULL) EXECUTE FUNCTION guard_decision_input();

-- Refuses a loop, skip or failure decision that the situation of its sample does not allow. Called before the row is stored, so that it does not count itself.
CREATE FUNCTION require_sample_decidable(decision public.procedure_decisions) RETURNS VOID LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp SET jit = off SET plan_cache_mode = force_generic_plan AS $$
DECLARE
    situation TEXT;
    current_pass BIGINT;
    taking_run RECORD;
BEGIN
    SELECT state.situation_id, state.iteration + (CASE WHEN state.situation_id = 'S4' AND decision.decision_kind_id <> 'loop' THEN 1 ELSE 0 END)::BIGINT INTO situation, current_pass
    FROM public.sample_step_states state
    WHERE (state.parent_procedure_namespace_id, state.parent_procedure_id, state.step_namespace_id, state.step_id, state.asset_namespace_id, state.asset_id)
        = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id);
    IF situation = 'S7' THEN
        RAISE EXCEPTION 'Sample skipped at this step' USING ERRCODE = 'check_violation';
    ELSIF situation = 'S8' THEN
        RAISE EXCEPTION 'Sample failed at this step' USING ERRCODE = 'check_violation';
    ELSIF EXISTS (
        SELECT 1 FROM public.procedure_decisions earlier
        WHERE (earlier.parent_procedure_namespace_id, earlier.parent_procedure_id, earlier.step_namespace_id, earlier.step_id, earlier.for_each_asset_namespace_id, earlier.for_each_asset_id,
                earlier.iteration, earlier.decision_kind_id, earlier.attempt)
            = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id,
                decision.iteration, decision.decision_kind_id, decision.attempt)
    ) THEN
        -- The unique key refuses the row.
        RETURN;
    ELSIF decision.decision_kind_id = 'loop' THEN
        IF situation IN ('S2', 'S6') AND current_pass = decision.iteration THEN
            SELECT run.id, run.status_id INTO taking_run FROM public.procedures run
            WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id)
                    = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id)
              AND run.started_at IS NOT NULL
              AND ((run.for_each_asset_namespace_id, run.for_each_asset_id, run.iteration) = (decision.for_each_asset_namespace_id, decision.for_each_asset_id, decision.iteration)
                OR EXISTS (
                    SELECT 1 FROM public.procedure_load_samples held
                    WHERE (held.load_resource_namespace_id, held.load_resource_id, held.asset_namespace_id, held.asset_id, held.iteration)
                        = (run.namespace_id, run.id, decision.for_each_asset_namespace_id, decision.for_each_asset_id, decision.iteration)))
            ORDER BY run.status_id = 'in_progress' DESC, run.started_at DESC, run.id LIMIT 1;
            RAISE EXCEPTION 'procedure % is %, and only a completed run decides its samples', taking_run.id, taking_run.status_id USING ERRCODE = 'check_violation';
        ELSIF situation <> 'S3' OR current_pass <> decision.iteration THEN
            RAISE EXCEPTION 'Sample awaits no decision at this step' USING ERRCODE = 'check_violation';
        END IF;
    ELSIF situation = 'S5' THEN
        RAISE EXCEPTION 'Sample is closed at this step' USING ERRCODE = 'check_violation';
    ELSIF decision.decision_kind_id = 'skip' AND (situation NOT IN ('S1', 'S4', 'S6') OR current_pass <> decision.iteration) THEN
        RAISE EXCEPTION 'Sample is not ready at this step' USING ERRCODE = 'check_violation';
    ELSIF decision.decision_kind_id = 'failure' AND (situation = 'S0' OR current_pass <> decision.iteration) THEN
        RAISE EXCEPTION 'Sample has not reached this step' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION require_sample_decidable(public.procedure_decisions) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_sample_decidable(public.procedure_decisions) FROM PUBLIC;

-- Checks the sample of a decision, and the iteration and decider of a flow-slot one.
CREATE FUNCTION guard_procedure_decision() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    deciding_step public.procedure_template_steps;
BEGIN
    SELECT * INTO deciding_step FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (NEW.parent_template_namespace_id, NEW.parent_template_id) AND (step.namespace_id, step.id) = (NEW.step_namespace_id, NEW.step_id);
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    IF deciding_step.flow_slot_id IS NULL THEN
        IF (deciding_step.for_each_variable_id IS NOT NULL OR NEW.for_each_asset_id IS NOT NULL) AND NOT EXISTS (
            SELECT 1 FROM public.sample_step_batches sample
            WHERE (sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id, sample.asset_namespace_id, sample.asset_id)
                = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id, NEW.for_each_asset_namespace_id, NEW.for_each_asset_id)
        ) THEN
            RAISE EXCEPTION 'Decision element is outside its frame' USING ERRCODE = 'check_violation';
        END IF;
        IF NEW.for_each_asset_id IS NOT NULL AND (NEW.decision_kind_id = 'failure' OR (NEW.decision_kind_id IN ('loop', 'skip') AND NEW.attempt = 1)) THEN
            PERFORM public.require_sample_decidable(NEW);
        END IF;
        RETURN NEW;
    END IF;
    IF NEW.iteration < 1 OR (NEW.decision_kind_id IN ('branch', 'loop') AND NEW.attempt <> 1) THEN
        RAISE EXCEPTION 'decision % has an invalid iteration or attempt', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    IF (NEW.decided_by_id IS NULL) = (NEW.decided_by_installation_id IS NULL) THEN
        RAISE EXCEPTION 'decision % needs one decider', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.for_each_value_id IS NOT NULL OR NOT EXISTS (
        SELECT 1 FROM public.step_flow_samples(NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.parent_template_namespace_id, NEW.parent_template_id, NEW.step_namespace_id, NEW.step_id) sample
        WHERE (sample.asset_namespace_id, sample.asset_id) = (NEW.for_each_asset_namespace_id, NEW.for_each_asset_id)
    ) THEN
        RAISE EXCEPTION 'decision % does not name an asset of its flow slot', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_decision() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_decision() FROM PUBLIC;
-- Rejects a decision on a sample outside its batch.
CREATE TRIGGER procedure_decisions_guard BEFORE INSERT ON procedure_decisions
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_decision();

-- Rejects a failure decision whose attempt follows none. It runs as the writer, who reads the decisions of the run, so a device checks it too.
CREATE FUNCTION guard_failure_attempt() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM public.procedure_decisions earlier
        WHERE (earlier.parent_procedure_namespace_id, earlier.parent_procedure_id, earlier.step_namespace_id, earlier.step_id, earlier.for_each_asset_namespace_id, earlier.for_each_asset_id,
                earlier.iteration, earlier.decision_kind_id, earlier.attempt)
            = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id, NEW.step_namespace_id, NEW.step_id, NEW.for_each_asset_namespace_id, NEW.for_each_asset_id,
                NEW.iteration, NEW.decision_kind_id, NEW.attempt - 1)
    ) THEN
        RAISE EXCEPTION 'Failure attempt follows no previous attempt' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a later attempt at a failure that skips one.
CREATE TRIGGER procedure_decisions_later_attempt BEFORE INSERT ON procedure_decisions
    FOR EACH ROW WHEN (NEW.decision_kind_id = 'failure' AND NEW.attempt > 1) EXECUTE FUNCTION guard_failure_attempt();

-- Checks that no open run of the step still holds a failed sample. It runs at the end of the transaction, which may complete the run.
CREATE FUNCTION check_failed_sample_released() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp SET plan_cache_mode = force_generic_plan AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        JOIN public.sample_step_progress sample
            ON (sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id, sample.asset_namespace_id, sample.asset_id)
                = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
        WHERE (decision.namespace_id, decision.id) = (NEW.namespace_id, NEW.id) AND sample.attempt % 4 = 3
    ) THEN
        RAISE EXCEPTION 'Sample is in an open run of this step, so it fails when the run completes' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_failed_sample_released() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_failed_sample_released() FROM PUBLIC;
-- Rejects failing a sample that an open run of the step holds.
CREATE CONSTRAINT TRIGGER procedure_failure_decisions_released AFTER INSERT ON procedure_failure_decisions
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.failed) EXECUTE FUNCTION check_failed_sample_released();

-- Rejects an outcome under a parent that is not in progress, for a binding
-- that does not flow through the step, `again` or `done` on a step that
-- does not repeat, and a decision by a run that did not take the binding at
-- that iteration or did not complete. An asset fails outside a run only at
-- its current iteration of a step it reached, where no run holds it.
CREATE FUNCTION guard_procedure_loop_decision() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    decision RECORD;
    parent_status TEXT;
    deciding_step public.procedure_template_steps;
    deciding_run public.procedures;
    current_iteration BIGINT;
BEGIN
    SELECT step.* INTO deciding_step FROM public.procedure_decisions root
    JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (root.parent_template_namespace_id, root.parent_template_id) AND (step.namespace_id, step.id) = (root.step_namespace_id, root.step_id)
    WHERE (root.namespace_id, root.id) = (NEW.namespace_id, NEW.id);
    IF deciding_step.flow_slot_id IS NULL THEN
        IF NEW.proposed_outcome_id IS NULL THEN
            PERFORM public.require_decision_basis(NEW.namespace_id, NEW.id);
        END IF;
        RETURN NEW;
    END IF;
    SELECT root.*, NEW.outcome_id, NEW.proposed_outcome_id, NEW.note,
        flowing.namespace_id AS flowing_binding_namespace_id, flowing.id AS flowing_binding_id,
        taken.namespace_id AS run_namespace_id, taken.id AS run_id
    INTO decision
    FROM public.procedure_decisions root
    LEFT JOIN LATERAL public.step_flow_samples(root.parent_procedure_namespace_id, root.parent_procedure_id, root.parent_template_namespace_id, root.parent_template_id, root.step_namespace_id, root.step_id) flowing
      ON (flowing.asset_namespace_id, flowing.asset_id) = (root.for_each_asset_namespace_id, root.for_each_asset_id)
    LEFT JOIN LATERAL (
        SELECT run.namespace_id, run.id
        FROM public.procedures run
        JOIN LATERAL public.run_flow_samples(run.namespace_id, run.id) child ON TRUE
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, child.iteration)
            = (root.parent_procedure_namespace_id, root.parent_procedure_id, root.step_namespace_id, root.step_id, root.iteration)
          AND (child.namespace_id, child.id) = (flowing.namespace_id, flowing.id)
          AND (NEW.outcome_id <> 'failed' OR run.status_id = 'completed')
        ORDER BY (run.status_id = 'completed') DESC, run.started_at DESC, run.namespace_id, run.id LIMIT 1
    ) taken ON TRUE
    WHERE (root.namespace_id, root.id) = (NEW.namespace_id, NEW.id);
    IF decision.outcome_id = 'failed' AND (decision.note IS NULL OR (decision.note !~ '[^[:space:]]')) THEN
        RAISE EXCEPTION 'a failed outcome needs a note' USING ERRCODE = 'check_violation';
    END IF;
    IF decision.proposed_outcome_id IS NOT NULL AND decision.proposed_outcome_id <> decision.outcome_id
        AND (decision.override_reason IS NULL OR (decision.override_reason !~ '[^[:space:]]')) THEN
        RAISE EXCEPTION 'overriding an outcome needs a reason' USING ERRCODE = 'check_violation';
    END IF;
    PERFORM public.lock_procedure(decision.organization_namespace_id, decision.organization_id, decision.parent_procedure_namespace_id, decision.parent_procedure_id);
    SELECT parent.status_id INTO parent_status FROM public.procedures parent
    WHERE (parent.namespace_id, parent.id, parent.organization_namespace_id, parent.organization_id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.organization_namespace_id, decision.organization_id);
    IF parent_status IS DISTINCT FROM 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so the outcomes of its assets cannot change', decision.parent_procedure_id, parent_status
            USING ERRCODE = 'check_violation';
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.step_flow_samples(decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id) flowing
        WHERE (flowing.namespace_id, flowing.id) = (decision.flowing_binding_namespace_id, decision.flowing_binding_id)
    ) THEN
        RAISE EXCEPTION 'binding % does not flow through step %', decision.flowing_binding_id, decision.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF decision.outcome_id <> 'failed' AND NOT deciding_step.repeated THEN
        RAISE EXCEPTION 'step % is not repeated, so it decides no asset again or done', decision.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF decision.outcome_id <> 'failed' AND decision.run_id IS NULL THEN
        RAISE EXCEPTION 'binding % has no completed run at iteration % of step %', decision.flowing_binding_id, decision.iteration, decision.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF decision.run_id IS NOT NULL THEN
        SELECT * INTO deciding_run FROM public.procedures run WHERE (run.namespace_id, run.id, run.organization_namespace_id, run.organization_id) = (decision.run_namespace_id, decision.run_id, decision.organization_namespace_id, decision.organization_id);
        IF (deciding_run.step_namespace_id, deciding_run.step_id) IS DISTINCT FROM (decision.step_namespace_id, decision.step_id)
            OR NOT EXISTS (
                SELECT 1 FROM public.run_flow_samples(decision.run_namespace_id, decision.run_id) child
                WHERE child.iteration = decision.iteration
                  AND (child.namespace_id, child.id) = (decision.flowing_binding_namespace_id, decision.flowing_binding_id)
            ) THEN
            RAISE EXCEPTION 'procedure % does not take binding % at iteration % of step %', decision.run_id, decision.flowing_binding_id, decision.iteration, decision.step_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF deciding_run.status_id <> 'completed' THEN
            RAISE EXCEPTION 'procedure % is %, and only a completed run decides its assets', decision.run_id, deciding_run.status_id
                USING ERRCODE = 'check_violation';
        END IF;
        IF decision.proposed_outcome_id IS NOT NULL AND decision.proposed_outcome_id <> decision.outcome_id
            AND NOT deciding_step.decision_overridable AND deciding_run.performed_by_installation_id IS NOT NULL THEN
            RAISE EXCEPTION 'procedure % decides binding % otherwise than its step''s expression proposes, which the step does not allow', decision.run_id, decision.flowing_binding_id
                USING ERRCODE = 'check_violation';
        END IF;
        RETURN NEW;
    END IF;
    IF public.binding_failed_through(decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id,
        decision.flowing_binding_namespace_id, decision.flowing_binding_id) THEN
        RAISE EXCEPTION 'binding % failed and leaves the flow of procedure %', decision.flowing_binding_id, decision.parent_procedure_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF public.binding_closed_at(decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id,
        decision.flowing_binding_namespace_id, decision.flowing_binding_id) THEN
        RAISE EXCEPTION 'binding % is closed at step %, so it cannot fail there', decision.flowing_binding_id, decision.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedures run
        JOIN LATERAL public.run_flow_samples(run.namespace_id, run.id) child ON TRUE
        WHERE (run.parent_procedure_namespace_id, run.parent_procedure_id, run.organization_namespace_id, run.organization_id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.organization_namespace_id, decision.organization_id)
          AND (run.step_namespace_id, run.step_id) = (decision.step_namespace_id, decision.step_id) AND run.status_id IN ('planned', 'in_progress')
          AND (child.namespace_id, child.id) = (decision.flowing_binding_namespace_id, decision.flowing_binding_id)
    ) THEN
        RAISE EXCEPTION 'binding % is in an open run of step %, so it fails when the run completes', decision.flowing_binding_id, decision.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    SELECT 1 + coalesce(max(outcome.iteration), 0) INTO current_iteration FROM public.procedure_decisions outcome
    JOIN public.procedure_loop_decisions loop_decision USING (namespace_id, id)
    WHERE (outcome.parent_procedure_namespace_id, outcome.parent_procedure_id, outcome.organization_namespace_id, outcome.organization_id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.organization_namespace_id, decision.organization_id)
      AND (outcome.step_namespace_id, outcome.step_id) = (decision.step_namespace_id, decision.step_id)
      AND (outcome.for_each_asset_namespace_id, outcome.for_each_asset_id) = (decision.for_each_asset_namespace_id, decision.for_each_asset_id)
      AND loop_decision.outcome_id = 'again';
    IF public.flow_refusal(decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id,
        decision.flowing_binding_namespace_id, decision.flowing_binding_id, current_iteration, FALSE) IS NOT NULL THEN
        RAISE EXCEPTION 'binding % has not reached step %, so it cannot fail there', decision.flowing_binding_id, decision.step_id
            USING ERRCODE = 'check_violation';
    END IF;
    IF decision.iteration <> current_iteration THEN
        RAISE EXCEPTION 'binding % is at iteration % of step %, not %', decision.flowing_binding_id, current_iteration, decision.step_id, decision.iteration
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_loop_decision() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_loop_decision() FROM PUBLIC;
-- Rejects an outcome its parent, step, binding or deciding run does not allow.
CREATE TRIGGER procedure_loop_decisions_guard BEFORE INSERT ON procedure_loop_decisions
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_loop_decision();

-- Checks the deviations of the run an outcome decides.
CREATE FUNCTION check_loop_decision_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    taken_run_namespace_id UUID;
    taken_run_id UUID;
BEGIN
    FOR taken_run_namespace_id, taken_run_id IN
        SELECT run.namespace_id, run.id
        FROM public.procedure_decisions decision
        JOIN public.procedure_template_steps step ON (step.parent_template_namespace_id, step.parent_template_id) = (decision.parent_template_namespace_id, decision.parent_template_id) AND (step.namespace_id, step.id) = (decision.step_namespace_id, decision.step_id) AND step.flow_slot_id IS NOT NULL
        JOIN public.procedures run
          ON (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, run.iteration)
           = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.iteration)
        WHERE (decision.namespace_id, decision.id) = (NEW.namespace_id, NEW.id) AND run.status_id = 'completed'
          AND EXISTS (
              SELECT 1 FROM public.step_flow_samples(decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id) binding
              WHERE (binding.namespace_id, binding.id, decision.for_each_asset_namespace_id, decision.for_each_asset_id, decision.iteration)
                  IN (SELECT * FROM public.run_flow_samples(run.namespace_id, run.id)))
    LOOP
        PERFORM public.require_deviations_noted(taken_run_namespace_id, taken_run_id);
    END LOOP;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_loop_decision_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_loop_decision_deviations() FROM PUBLIC;
-- Rejects a loop decision whose completed run leaves deviations unexplained.
CREATE CONSTRAINT TRIGGER procedure_loop_decisions_deviations AFTER INSERT ON procedure_loop_decisions
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_loop_decision_deviations();

-- Checks the parent, alternatives and override of a flow-slot branch decision.
CREATE FUNCTION guard_procedure_branch_decision() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    decision public.procedure_decisions;
    choosing_step public.procedure_template_steps;
    parent_status TEXT;
BEGIN
    SELECT * INTO decision FROM public.procedure_decisions root WHERE (root.namespace_id, root.id) = (NEW.namespace_id, NEW.id);
    SELECT * INTO choosing_step FROM public.procedure_template_steps step WHERE (step.parent_template_namespace_id, step.parent_template_id) = (decision.parent_template_namespace_id, decision.parent_template_id) AND (step.namespace_id, step.id) = (decision.step_namespace_id, decision.step_id);
    IF choosing_step.flow_slot_id IS NULL THEN
        IF NEW.proposed_template_id IS NULL THEN
            PERFORM public.require_decision_basis(NEW.namespace_id, NEW.id);
        END IF;
        RETURN NEW;
    END IF;
    PERFORM public.lock_procedure(decision.organization_namespace_id, decision.organization_id, decision.parent_procedure_namespace_id, decision.parent_procedure_id);
    SELECT parent.status_id INTO parent_status FROM public.procedures parent
    WHERE (parent.namespace_id, parent.id) = (decision.parent_procedure_namespace_id, decision.parent_procedure_id);
    IF parent_status IS DISTINCT FROM 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so the choices of its steps cannot change', decision.parent_procedure_id, parent_status USING ERRCODE = 'check_violation';
    END IF;
    IF (SELECT count(*) FROM public.procedure_template_step_alternatives alternative
        WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (decision.parent_template_namespace_id, decision.parent_template_id) AND (alternative.step_namespace_id, alternative.step_id) = (decision.step_namespace_id, decision.step_id)) < 2 THEN
        RAISE EXCEPTION 'step % has a single alternative, so its runs choose none', decision.step_id USING ERRCODE = 'check_violation';
    END IF;
    IF (NEW.proposed_template_namespace_id, NEW.proposed_template_id) <> (NEW.chosen_template_namespace_id, NEW.chosen_template_id) THEN
        IF decision.override_reason IS NULL OR (decision.override_reason !~ '[^[:space:]]') THEN
            RAISE EXCEPTION 'taking another alternative needs a reason' USING ERRCODE = 'check_violation';
        END IF;
        IF NOT choosing_step.decision_overridable AND decision.decided_by_installation_id IS NOT NULL THEN
            RAISE EXCEPTION 'step % does not allow an installation to override its proposed alternative', decision.step_id USING ERRCODE = 'check_violation';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_procedure_branch_decision() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_procedure_branch_decision() FROM PUBLIC;
-- Rejects a branch decision its parent, step or proposed alternative does not allow.
CREATE TRIGGER procedure_branch_decisions_guard BEFORE INSERT ON procedure_branch_decisions
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_branch_decision();

-- Rejects an override without its reason, and one the automatic step does not allow. It runs as the writer, who reads the decision and its step, so a device checks it too.
CREATE FUNCTION guard_decision_override() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    restricted_id UUID;
BEGIN
    SELECT decision.parent_procedure_id INTO restricted_id FROM public.procedure_decisions decision
        WHERE (decision.namespace_id, decision.id) = (NEW.namespace_id, NEW.id) AND decision.decided_by_installation_id IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM public.procedure_template_steps step
            WHERE (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
                = (decision.parent_template_namespace_id, decision.parent_template_id, decision.step_namespace_id, decision.step_id) AND step.decision_overridable);
    IF restricted_id IS NOT NULL THEN
        RAISE EXCEPTION 'procedure % decides otherwise than the rule of its step proposes, which the step does not allow', restricted_id USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        WHERE (decision.namespace_id, decision.id) = (NEW.namespace_id, NEW.id) AND decision.override_reason IS NULL
    ) THEN
        RAISE EXCEPTION 'Decision override requires a reason' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a branch that departs from its proposal without a reason or against its step.
CREATE TRIGGER procedure_branch_decisions_override BEFORE INSERT ON procedure_branch_decisions
    FOR EACH ROW WHEN ((NEW.proposed_template_namespace_id, NEW.proposed_template_id) <> (NEW.chosen_template_namespace_id, NEW.chosen_template_id)) EXECUTE FUNCTION guard_decision_override();
-- Rejects a loop outcome that departs from its proposal without a reason or against its step.
CREATE TRIGGER procedure_loop_decisions_override BEFORE INSERT ON procedure_loop_decisions
    FOR EACH ROW WHEN (NEW.proposed_outcome_id <> NEW.outcome_id) EXECUTE FUNCTION guard_decision_override();
-- Rejects a failure outcome that departs from its proposal without a reason or against its step.
CREATE TRIGGER procedure_failure_decisions_override BEFORE INSERT ON procedure_failure_decisions
    FOR EACH ROW WHEN (NEW.proposed_failed <> NEW.failed) EXECUTE FUNCTION guard_decision_override();

-- Refuses a stop recorded further past the clock of the server than the tolerance.
CREATE FUNCTION guard_stop_clock() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.clock_tolerances bound WHERE NEW.stopped_at <= now() + make_interval(secs => bound.tolerance)) THEN
        RAISE EXCEPTION 'Instant exceeds clock tolerance' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_stop_clock() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_stop_clock() FROM PUBLIC;
-- Rejects a stop past the tolerance of the server.
CREATE TRIGGER procedure_step_stops_clock BEFORE INSERT ON procedure_step_stops
    FOR EACH ROW EXECUTE FUNCTION guard_stop_clock();

-- Rejects a stop of a step that takes no samples. It runs as the writer, who reads the step, so a device checks it too.
CREATE FUNCTION guard_stop_step() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            = (NEW.parent_template_namespace_id, NEW.parent_template_id, NEW.step_namespace_id, NEW.step_id) AND step.for_each_variable_id IS NULL
    ) THEN
        RAISE EXCEPTION 'Step does not iterate a collection' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a stop of a step that takes no samples.
CREATE TRIGGER procedure_step_stops_step BEFORE INSERT ON procedure_step_stops
    FOR EACH ROW EXECUTE FUNCTION guard_stop_step();

-- Rejects a stop under a parent run that is not in progress. It runs as the writer, who reads the parent, so a device checks it too.
CREATE FUNCTION guard_stop_parent() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT parent.status_id INTO parent_status FROM public.procedures parent WHERE (parent.namespace_id, parent.id) = (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    IF parent_status <> 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so its steps cannot stop', NEW.parent_procedure_id, parent_status USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a stop under a closed or planned parent.
CREATE TRIGGER procedure_step_stops_parent BEFORE INSERT ON procedure_step_stops
    FOR EACH ROW EXECUTE FUNCTION guard_stop_parent();
-- Rejects a sample added to a stop once its parent closed. It fires after the guard below, which locks the parent.
CREATE TRIGGER procedure_step_stop_samples_parent BEFORE INSERT ON procedure_step_stop_samples
    FOR EACH ROW EXECUTE FUNCTION guard_stop_parent();

-- Checks that a stopped sample is ready at the step at its pass.
CREATE FUNCTION guard_stop_sample() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp SET jit = off SET plan_cache_mode = force_generic_plan AS $$
DECLARE
    situation TEXT;
    next_pass BIGINT;
BEGIN
    PERFORM public.lock_procedure(NEW.organization_namespace_id, NEW.organization_id, NEW.parent_procedure_namespace_id, NEW.parent_procedure_id);
    SELECT state.situation_id, state.iteration + (CASE state.situation_id WHEN 'S4' THEN 1 ELSE 0 END)::BIGINT INTO situation, next_pass
    FROM public.procedure_step_stops stop
    JOIN public.sample_step_states state ON (state.parent_procedure_namespace_id, state.parent_procedure_id, state.step_namespace_id, state.step_id)
        = (stop.parent_procedure_namespace_id, stop.parent_procedure_id, stop.step_namespace_id, stop.step_id)
    WHERE (stop.namespace_id, stop.id) = (NEW.stop_namespace_id, NEW.stop_id) AND (state.asset_namespace_id, state.asset_id) = (NEW.asset_namespace_id, NEW.asset_id);
    IF situation = 'S2' THEN
        RAISE EXCEPTION 'Sample is already in a run of this step' USING ERRCODE = 'check_violation';
    ELSIF situation IS NULL OR situation NOT IN ('S1', 'S4', 'S6') OR next_pass <> NEW.iteration THEN
        RAISE EXCEPTION 'Sample is not ready at this step' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_stop_sample() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_stop_sample() FROM PUBLIC;
-- Rejects a stop of a sample that is not ready at the step.
CREATE TRIGGER procedure_step_stop_samples_guard BEFORE INSERT ON procedure_step_stop_samples
    FOR EACH ROW EXECUTE FUNCTION guard_stop_sample();

-- Checks that the failure step has not closed for the sample a reversal returns.
CREATE FUNCTION guard_stop_reversal() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    stopped public.procedure_step_stop_samples;
BEGIN
    SELECT * INTO stopped FROM public.procedure_step_stop_samples sample WHERE (sample.namespace_id, sample.id) = (NEW.stop_sample_namespace_id, NEW.stop_sample_id);
    PERFORM public.lock_procedure(stopped.organization_namespace_id, stopped.organization_id, stopped.parent_procedure_namespace_id, stopped.parent_procedure_id);
    IF EXISTS (
        SELECT 1 FROM public.procedure_step_stops stop
        JOIN public.procedure_template_failure_steps answer ON (answer.parent_template_namespace_id, answer.parent_template_id, answer.step_namespace_id, answer.step_id)
            = (stop.parent_template_namespace_id, stop.parent_template_id, stop.step_namespace_id, stop.step_id)
        JOIN public.sample_step_outcomes taken ON (taken.parent_procedure_namespace_id, taken.parent_procedure_id, taken.step_namespace_id, taken.step_id)
            = (stop.parent_procedure_namespace_id, stop.parent_procedure_id, answer.failure_step_namespace_id, answer.failure_step_id)
        WHERE (stop.namespace_id, stop.id) = (stopped.stop_namespace_id, stopped.stop_id)
          AND (taken.asset_namespace_id, taken.asset_id) = (stopped.asset_namespace_id, stopped.asset_id) AND taken.closed
    ) THEN
        RAISE EXCEPTION 'Failure step closed for this sample' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_stop_reversal() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_stop_reversal() FROM PUBLIC;
-- Rejects the reversal of an end once the failure step closed for its sample.
CREATE TRIGGER procedure_stop_reversals_guard BEFORE INSERT ON procedure_stop_reversals
    FOR EACH ROW EXECUTE FUNCTION guard_stop_reversal();

-- Rejects a reversal under a parent run that is not in progress. It runs as the writer, who reads the parent, so a device checks it too.
CREATE FUNCTION guard_reversal_parent() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_id UUID;
    parent_status TEXT;
BEGIN
    SELECT parent.id, parent.status_id INTO parent_id, parent_status
    FROM public.procedure_step_stop_samples stopped
    JOIN public.procedures parent ON (parent.namespace_id, parent.id) = (stopped.parent_procedure_namespace_id, stopped.parent_procedure_id)
    WHERE (stopped.namespace_id, stopped.id) = (NEW.stop_sample_namespace_id, NEW.stop_sample_id);
    IF parent_status <> 'in_progress' THEN
        RAISE EXCEPTION 'procedure % is %, so its stops cannot change', parent_id, parent_status USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a reversal once its parent closed. It fires after the guard above, which locks the parent.
CREATE TRIGGER procedure_stop_reversals_parent BEFORE INSERT ON procedure_stop_reversals
    FOR EACH ROW EXECUTE FUNCTION guard_reversal_parent();

-- Rejects a skipped run on a step that takes samples. It runs as the writer, who reads the step, so a device checks it too.
CREATE FUNCTION refuse_skipped_sample_run() RETURNS TRIGGER LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_template_steps step
        WHERE (step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id)
            = (NEW.parent_template_namespace_id, NEW.parent_template_id, NEW.step_namespace_id, NEW.step_id) AND step.for_each_variable_id IS NOT NULL
    ) THEN
        RAISE EXCEPTION 'procedure % is skipped on a step that takes samples, where a skip decision takes its place', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
-- Rejects a skipped run on a step that takes samples. It names the columns of `procedures_performer`, since pg2sqlite writes both as one trigger.
CREATE TRIGGER procedures_no_skipped_sample BEFORE INSERT OR UPDATE OF performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, status_id ON procedures
    FOR EACH ROW WHEN (NEW.status_id = 'skipped' AND NEW.step_id IS NOT NULL) EXECUTE FUNCTION refuse_skipped_sample_run();

-- Rejects a skip without a note, unless the step is optional and never took the sample.
CREATE FUNCTION guard_skip_note() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_decisions decision
        JOIN public.sample_step_progress sample ON (sample.parent_procedure_namespace_id, sample.parent_procedure_id, sample.step_namespace_id, sample.step_id, sample.asset_namespace_id, sample.asset_id)
            = (decision.parent_procedure_namespace_id, decision.parent_procedure_id, decision.step_namespace_id, decision.step_id, decision.for_each_asset_namespace_id, decision.for_each_asset_id)
        WHERE (decision.namespace_id, decision.id) = (NEW.namespace_id, NEW.id) AND NOT (sample.optional AND sample.attempt = 0)
    ) THEN
        RAISE EXCEPTION 'Skip requires a note' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_skip_note() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_skip_note() FROM PUBLIC;
-- Rejects a skip that owes a note.
CREATE TRIGGER procedure_skip_decisions_note BEFORE INSERT ON procedure_skip_decisions
    FOR EACH ROW WHEN (NEW.note IS NULL) EXECUTE FUNCTION guard_skip_note();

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
              WHERE (step.parent_template_namespace_id, step.parent_template_id) = (run.parent_template_namespace_id, run.parent_template_id) AND (step.namespace_id, step.id) = (run.step_namespace_id, run.step_id)
                AND (step.flow_slot_namespace_id, step.flow_slot_id) = (flowing.slot_namespace_id, flowing.slot_id)
          )
          AND (SELECT count(*) FROM public.procedure_template_step_alternatives alternative
              WHERE (alternative.parent_template_namespace_id, alternative.parent_template_id) = (run.parent_template_namespace_id, run.parent_template_id) AND (alternative.step_namespace_id, alternative.step_id) = (run.step_namespace_id, run.step_id)) > 1
          AND NOT EXISTS (
              SELECT 1 FROM public.procedure_decisions choice
              JOIN public.procedure_branch_decisions branch USING (namespace_id, id)
              WHERE (choice.parent_procedure_namespace_id, choice.parent_procedure_id, choice.step_namespace_id, choice.step_id, choice.iteration)
                  = (run.parent_procedure_namespace_id, run.parent_procedure_id, run.step_namespace_id, run.step_id, run.iteration)
                AND (choice.for_each_asset_namespace_id, choice.for_each_asset_id) = (flowing.asset_namespace_id, flowing.asset_id)
                AND (branch.chosen_template_namespace_id, branch.chosen_template_id) = (run.procedure_template_namespace_id, run.procedure_template_id)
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

GRANT SELECT, INSERT ON procedure_decisions TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_decisions FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_decisions_select ON procedure_decisions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_decisions_insert ON procedure_decisions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND (for_each_value_id IS NULL OR (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id,
            for_each_value_asset_namespace_id, for_each_value_asset_id, organization_namespace_id, organization_id)
            IN (SELECT element.collection_namespace_id, element.collection_id, element.collection_resource_namespace_id, element.collection_resource_id,
                element.asset_namespace_id, element.asset_id, element.organization_namespace_id, element.organization_id
                FROM public.asset_collection_elements element))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id)
            IN (SELECT step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id FROM public.procedure_template_steps step)
        AND (for_each_asset_id IS NULL OR (for_each_asset_namespace_id, for_each_asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset)));
CREATE POLICY procedure_decisions_user_decider_insert ON procedure_decisions AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (decided_by_id = (SELECT authz.user_id())
        AND decided_by_installation_namespace_id IS NULL
        AND decided_by_id IN (SELECT decider.id FROM public.users decider));
CREATE POLICY procedure_decisions_installation_decider_insert ON procedure_decisions AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (decided_by_id IS NULL
        AND decided_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND decided_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, decided_by_installation_namespace_id, decided_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_decisions_archived_insert ON procedure_decisions AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK ((parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_decisions_blocked ON procedure_decisions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_loop_decisions TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_loop_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_loop_decisions FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_loop_decisions_select ON procedure_loop_decisions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_loop_decisions_insert ON procedure_loop_decisions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_loop_decisions_blocked ON procedure_loop_decisions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_branch_decisions TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_branch_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_branch_decisions FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_branch_decisions_select ON procedure_branch_decisions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_branch_decisions_insert ON procedure_branch_decisions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_branch_decisions_alternatives_insert ON procedure_branch_decisions AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK ((step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id)
        IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative)
        AND (proposed_template_id IS NULL OR (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, proposed_template_namespace_id, proposed_template_id)
            IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id FROM public.procedure_template_step_alternatives alternative)));
CREATE POLICY procedure_branch_decisions_blocked ON procedure_branch_decisions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (status_id, planned_for, started_at, ended_at, performed_by_id, performed_by_installation_namespace_id, performed_by_installation_id, note)
    ON procedures TO authenticated, bot_installation, delegated;
ALTER TABLE procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY procedures_select ON procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (namespace_id, id) IN (SELECT * FROM public.readable_runs()))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY procedures_insert ON procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND (for_each_value_id IS NULL OR (for_each_value_namespace_id, for_each_value_id, for_each_value_owner_namespace_id, for_each_value_owner_id,
            for_each_asset_namespace_id, for_each_asset_id, organization_namespace_id, organization_id)
            IN (SELECT element.collection_namespace_id, element.collection_id, element.collection_resource_namespace_id, element.collection_resource_id,
                element.asset_namespace_id, element.asset_id, element.organization_namespace_id, element.organization_id
                FROM public.asset_collection_elements element))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (parent_procedure_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
        AND (parent_template_id IS NULL OR ((parent_template_namespace_id, parent_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
            AND (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id)
            IN (SELECT step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id FROM public.procedure_template_steps step)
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
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_assets_insert ON procedure_assets FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (asset_id IS NULL OR ((asset_organization_namespace_id, asset_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id)
            IN (SELECT slot.procedure_template_namespace_id, slot.procedure_template_id, slot.namespace_id, slot.id FROM public.procedure_template_slots slot)
        AND (parent_template_id IS NULL OR ((parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates())
            AND (parent_template_namespace_id, parent_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)))
        AND (parent_procedure_id IS NULL OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))));
CREATE POLICY procedure_assets_update ON procedure_assets FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id)
            IN (SELECT slot.procedure_template_namespace_id, slot.procedure_template_id, slot.namespace_id, slot.id FROM public.procedure_template_slots slot)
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

GRANT SELECT, INSERT (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id, procedure_template_namespace_id, procedure_template_id, value_kind_id, organization_namespace_id, organization_id, number_value, text_value, boolean_value, deviation_reason, archived), UPDATE (number_value, text_value, boolean_value, deviation_reason), DELETE ON procedure_parameter_values TO authenticated, bot_installation, delegated;
ALTER TABLE procedure_parameter_values ENABLE ROW LEVEL SECURITY;
ALTER TABLE procedure_parameter_values FORCE ROW LEVEL SECURITY;
CREATE POLICY procedure_parameter_values_select ON procedure_parameter_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_parameter_values_insert ON procedure_parameter_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (procedure_template_namespace_id, procedure_template_id, parameter_namespace_id, parameter_id)
            IN (SELECT parameter.procedure_template_namespace_id, parameter.procedure_template_id, parameter.namespace_id, parameter.id FROM public.procedure_template_parameters parameter));
CREATE POLICY procedure_parameter_values_update ON procedure_parameter_values FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_template_namespace_id, procedure_template_id) IN (SELECT template.namespace_id, template.id FROM public.procedure_templates template)
        AND (procedure_template_namespace_id, procedure_template_id, parameter_namespace_id, parameter_id)
            IN (SELECT parameter.procedure_template_namespace_id, parameter.procedure_template_id, parameter.namespace_id, parameter.id FROM public.procedure_template_parameters parameter))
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
-- caller reads that bind them, slots of templates the caller reads, and the
-- values and variables of those procedures and templates, through rows outside
-- the organizations blocking the caller and within the caller's read scope.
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
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
          OR (binding.procedure_namespace_id, binding.procedure_id) IN (SELECT * FROM public.readable_runs()))
      AND NOT ((binding.organization_namespace_id, binding.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb))
    UNION
    SELECT slot.asset_model_namespace_id, slot.asset_model_id FROM public.procedure_template_slots slot
    WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id) IN (SELECT * FROM public.readable_templates())
      AND NOT ((slot.organization_namespace_id, slot.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    UNION
    SELECT declaration.asset_model_namespace_id, declaration.asset_model_id FROM public.value_declarations declaration
    WHERE declaration.asset_model_id IS NOT NULL AND declaration.table_name_id = 'procedure_template_variables'::public.table_kind
      AND (declaration.owner_namespace_id, declaration.owner_id) IN (SELECT * FROM public.readable_templates())
      AND NOT ((declaration.organization_namespace_id, declaration.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    UNION
    SELECT held.bound_asset_model_namespace_id, held.bound_asset_model_id FROM public.values held
    WHERE held.bound_asset_model_id IS NOT NULL
      AND (((held.organization_namespace_id, held.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
              OR (held.resource_namespace_id, held.resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
              OR (held.resource_namespace_id, held.resource_id) IN (SELECT * FROM public.readable_runs()))
          OR (held.resource_namespace_id, held.resource_id) IN (SELECT * FROM public.readable_templates()))
      AND NOT ((held.organization_namespace_id, held.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb))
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

-- Lists the declarations of the templates and models the caller reads, outside
-- the organizations blocking the caller and within the caller's read scope.
CREATE FUNCTION readable_declarations() RETURNS TABLE (owner_namespace_id UUID, owner_id UUID, namespace_id UUID, id UUID)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration
    WHERE ((declaration.table_name_id = 'procedure_template_variables'::public.table_kind
            AND (declaration.owner_namespace_id, declaration.owner_id) IN (SELECT * FROM public.readable_templates()))
        OR (declaration.table_name_id = 'model_property_declarations'::public.table_kind
            AND (declaration.owner_namespace_id, declaration.owner_id) IN (SELECT * FROM public.readable_models())))
      AND NOT ((declaration.organization_namespace_id, declaration.organization_id) IN (SELECT * FROM authz.blocking_organizations()))
      AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
$$;
ALTER FUNCTION readable_declarations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION readable_declarations() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION readable_declarations() TO authenticated, bot_installation, delegated;

GRANT SELECT, INSERT, DELETE ON value_declarations TO authenticated, bot_installation, delegated;
GRANT SELECT, INSERT, UPDATE (choice, position, is_default) ON declaration_choices TO authenticated, bot_installation, delegated;
GRANT SELECT, INSERT, UPDATE (name, description, applies_to_assets) ON model_property_declarations
    TO authenticated, bot_installation, delegated;
GRANT SELECT, INSERT, UPDATE (name, description, direction_id, fillable_after_close, previous_of_variable_namespace_id, previous_of_variable_id)
    ON procedure_template_variables TO authenticated, bot_installation, delegated;
GRANT SELECT ON catalog_function_parameters TO authenticated, bot_installation, delegated;

CREATE POLICY value_declarations_select ON value_declarations FOR SELECT TO authenticated, bot_installation, delegated
    USING (table_name_id = 'catalog_function_parameters'::public.table_kind
        OR ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (owner_namespace_id, owner_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (owner_namespace_id, owner_id, namespace_id, id) IN (SELECT * FROM public.readable_declarations()));
CREATE POLICY value_declarations_insert ON value_declarations FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (owner_namespace_id, owner_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (asset_model_id IS NULL OR ((asset_model_organization_namespace_id, asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
        AND (placed_into_declaration_id IS NULL
            OR (owner_namespace_id, owner_id, placed_into_declaration_namespace_id, placed_into_declaration_id) IN (SELECT * FROM public.readable_declarations()))
        AND (retrieved_from_declaration_id IS NULL
            OR (owner_namespace_id, owner_id, retrieved_from_declaration_namespace_id, retrieved_from_declaration_id) IN (SELECT * FROM public.readable_declarations()))
        AND (owner_namespace_id, owner_id) IN (SELECT owner.namespace_id, owner.id FROM public.resources owner));
CREATE POLICY value_declarations_delete ON value_declarations FOR DELETE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (owner_namespace_id, owner_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)));
CREATE POLICY value_declarations_archived_insert ON value_declarations AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT asset_model_archived);
CREATE POLICY value_declarations_archived_delete ON value_declarations AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY value_declarations_blocked ON value_declarations AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (organization_id IS NULL OR NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE POLICY procedure_template_origin_requirements_insert ON procedure_template_origin_requirements FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (required_template_namespace_id, required_template_id) IN (SELECT * FROM public.readable_templates())
        AND (required_template_namespace_id, required_template_id, required_variable_namespace_id, required_variable_id)
            IN (SELECT * FROM public.readable_declarations())
        AND (hidden_variable_id IS NULL
            OR (required_template_namespace_id, required_template_id, hidden_variable_namespace_id, hidden_variable_id)
                IN (SELECT * FROM public.readable_declarations())));
CREATE POLICY procedure_template_origin_condition_arguments_insert ON procedure_template_origin_condition_arguments FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (origin_variable_id IS NULL
            OR (required_template_namespace_id, required_template_id, origin_variable_namespace_id, origin_variable_id)
                IN (SELECT * FROM public.readable_declarations())));

CREATE POLICY procedure_template_property_variables_insert ON procedure_template_property_variables FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (resource_namespace_id, resource_id, organization_namespace_id, organization_id)
            IN (SELECT template.namespace_id, template.id, template.organization_namespace_id, template.organization_id FROM public.procedure_templates template)
        AND (property_model_namespace_id, property_model_id, property_namespace_id, property_id)
            IN (SELECT property.model_namespace_id, property.model_id, property.namespace_id, property.id FROM public.model_property_declarations property)
        AND (property_model_namespace_id, property_model_id, property_namespace_id, property_id) IN (SELECT * FROM public.readable_declarations()));

CREATE POLICY procedure_template_variables_select ON procedure_template_variables FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY model_property_declarations_select ON model_property_declarations FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (model_namespace_id, model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (model_namespace_id, model_id) IN (SELECT * FROM public.readable_models()));
CREATE POLICY declaration_choices_select ON declaration_choices FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_templates())
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_models()));
CREATE POLICY catalog_function_parameters_select ON catalog_function_parameters FOR SELECT TO authenticated, bot_installation, delegated
    USING (true);

CREATE POLICY procedure_template_variables_insert ON procedure_template_variables FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_variables_update ON procedure_template_variables FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_variables_archived_insert ON procedure_template_variables AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_variables_archived_update ON procedure_template_variables AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY procedure_template_variables_blocked ON procedure_template_variables AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE POLICY model_property_declarations_insert ON model_property_declarations FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (model_namespace_id, model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY model_property_declarations_update ON model_property_declarations FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (model_namespace_id, model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (model_namespace_id, model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY model_property_declarations_archived_insert ON model_property_declarations AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY model_property_declarations_archived_update ON model_property_declarations AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY model_property_declarations_blocked ON model_property_declarations AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE POLICY declaration_choices_insert ON declaration_choices FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY declaration_choices_update ON declaration_choices FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY declaration_choices_archived_insert ON declaration_choices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY declaration_choices_archived_update ON declaration_choices AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY declaration_choices_blocked ON declaration_choices AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- The values a template or a model owns, which a writer of the owner writes and its readers read.
-- Deleting one takes its owner row along, so no client deletes the owner row alone.
GRANT SELECT, INSERT, DELETE ON public.values TO authenticated, bot_installation, delegated;
CREATE POLICY values_select ON public.values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
            OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_runs()))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_templates())
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_models())
        OR (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id) IN (
            SELECT bound.source_procedure_namespace_id, bound.source_procedure_id, bound.source_variable_namespace_id, bound.source_variable_id FROM public.procedure_bound_values bound));
CREATE POLICY values_insert ON public.values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (resource_namespace_id, resource_id) IN (SELECT owner.namespace_id, owner.id FROM public.resources owner)
        AND (declaration_owner_namespace_id, declaration_owner_id, declaration_namespace_id, declaration_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration)
        AND (bound_asset_model_id IS NULL
            OR (bound_asset_model_namespace_id, bound_asset_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model))
        AND (bound_asset_id IS NULL OR (bound_asset_namespace_id, bound_asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset)));
-- An asset named by a run is one the caller writes, while a template names any asset its author reads.
CREATE POLICY values_run_asset_insert ON public.values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (table_name_id <> 'procedure_values' OR bound_asset_id IS NULL
        OR (bound_asset_namespace_id, bound_asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset
            WHERE (asset.organization_namespace_id, asset.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
                OR (asset.namespace_id, asset.id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY values_delete ON public.values FOR DELETE TO authenticated, bot_installation, delegated
    USING (table_name_id NOT IN ('procedure_values', 'asset_property_values')
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY values_archived_insert ON public.values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY values_archived_delete ON public.values AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY values_blocked ON public.values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_values TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_values_select ON procedure_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs()))
        OR (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id) IN (
            SELECT bound.source_procedure_namespace_id, bound.source_procedure_id, bound.source_variable_namespace_id, bound.source_variable_id FROM public.procedure_bound_values bound));
CREATE POLICY procedure_values_insert ON procedure_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_namespace_id, procedure_id) IN (SELECT run.namespace_id, run.id FROM public.procedures run)
        AND (procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration));
CREATE POLICY procedure_values_user_recorder_insert ON procedure_values AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (recorded_by_id = (SELECT authz.user_id())
        AND recorded_by_id IN (SELECT recorder.id FROM public.users recorder));
CREATE POLICY procedure_values_installation_recorder_insert ON procedure_values AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (recorded_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND recorded_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, recorded_by_installation_namespace_id, recorded_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_values_archived_insert ON procedure_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_values_blocked ON procedure_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT UPDATE (bound_asset_namespace_id, bound_asset_id) ON public.values TO authenticated, bot_installation, delegated;
CREATE POLICY values_update ON public.values FOR UPDATE TO authenticated, bot_installation, delegated
    USING (table_name_id = 'procedure_values' AND NOT archived
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (table_name_id = 'procedure_values' AND NOT archived
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (bound_asset_id IS NULL OR (bound_asset_namespace_id, bound_asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset)));
CREATE POLICY values_run_asset_update ON public.values AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (TRUE)
    WITH CHECK (bound_asset_id IS NULL
        OR (bound_asset_namespace_id, bound_asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset
            WHERE (asset.organization_namespace_id, asset.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
                OR (asset.namespace_id, asset.id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));

GRANT SELECT, INSERT ON asset_collection_elements TO authenticated, bot_installation, delegated;
CREATE POLICY asset_collection_elements_select ON asset_collection_elements FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
            OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM public.readable_runs()))
        OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM public.readable_templates())
        OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM public.readable_models()));
CREATE POLICY asset_collection_elements_insert ON asset_collection_elements FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (collection_resource_namespace_id, collection_resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (collection_resource_namespace_id, collection_resource_id) IN (SELECT run.namespace_id, run.id FROM public.resources run)
        AND (collection_resource_namespace_id, collection_resource_id, collection_namespace_id, collection_id) IN (SELECT owner.resource_namespace_id, owner.resource_id, owner.namespace_id, owner.id FROM public.values owner WHERE NOT owner.archived)
        AND (asset_namespace_id, asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset));
CREATE POLICY asset_collection_elements_run_asset_insert ON asset_collection_elements AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK ((collection_resource_namespace_id, collection_resource_id, collection_namespace_id, collection_id)
            IN (SELECT owner.resource_namespace_id, owner.resource_id, owner.namespace_id, owner.id FROM public.values owner WHERE owner.table_name_id <> 'procedure_values')
        OR (asset_namespace_id, asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset
            WHERE (asset.organization_namespace_id, asset.organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
                OR (asset.namespace_id, asset.id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY asset_collection_elements_blocked ON asset_collection_elements AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON asset_value_inheritances TO authenticated, bot_installation, delegated;
CREATE POLICY asset_value_inheritances_select ON asset_value_inheritances FOR SELECT TO authenticated, bot_installation, delegated
    USING ((resource_namespace_id, resource_id, value_namespace_id, value_id) IN (SELECT owner.resource_namespace_id, owner.resource_id, owner.namespace_id, owner.id FROM public.values owner));
CREATE POLICY asset_value_inheritances_insert ON asset_value_inheritances FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (resource_namespace_id, resource_id) IN (SELECT run.namespace_id, run.id FROM public.resources run)
        AND (resource_namespace_id, resource_id, value_namespace_id, value_id) IN (SELECT owner.resource_namespace_id, owner.resource_id, owner.namespace_id, owner.id FROM public.values owner WHERE NOT owner.archived)
        AND (parent_resource_namespace_id, parent_resource_id, parent_value_namespace_id, parent_value_id)
            IN (SELECT held.resource_namespace_id, held.resource_id, held.namespace_id, held.id FROM public.values held));
CREATE POLICY asset_value_inheritances_blocked ON asset_value_inheritances AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_load_samples TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_load_samples_select ON procedure_load_samples FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (load_resource_namespace_id, load_resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (load_resource_namespace_id, load_resource_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_load_samples_insert ON procedure_load_samples FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (load_resource_namespace_id, load_resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (batch_resource_namespace_id, batch_resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (load_resource_namespace_id, load_resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (load_resource_namespace_id, load_resource_id) IN (SELECT run.namespace_id, run.id FROM public.resources run)
        AND (load_resource_namespace_id, load_resource_id, load_namespace_id, load_id) IN (SELECT owner.resource_namespace_id, owner.resource_id, owner.namespace_id, owner.id FROM public.values owner WHERE NOT owner.archived)
        AND (batch_resource_namespace_id, batch_resource_id, batch_namespace_id, batch_id)
            IN (SELECT held.resource_namespace_id, held.resource_id, held.namespace_id, held.id FROM public.values held)
        AND (asset_namespace_id, asset_id) IN (SELECT asset.namespace_id, asset.id FROM public.assets asset));
CREATE POLICY procedure_load_samples_blocked ON procedure_load_samples AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
-- The views of a batch read these tables, and each step granting a write on one brings its insert policy.
GRANT SELECT, INSERT ON procedure_failure_decisions TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_failure_decisions_select ON procedure_failure_decisions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_failure_decisions_insert ON procedure_failure_decisions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_failure_decisions_blocked ON procedure_failure_decisions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT, INSERT ON procedure_skip_decisions TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_skip_decisions_select ON procedure_skip_decisions FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_skip_decisions_insert ON procedure_skip_decisions FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_skip_decisions_blocked ON procedure_skip_decisions AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT, INSERT ON procedure_decision_inputs TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_decision_inputs_select ON procedure_decision_inputs FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_decision_inputs_insert ON procedure_decision_inputs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived)
        AND (value_id IS NULL OR (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id)
            IN (SELECT held.resource_namespace_id, held.resource_id, held.namespace_id, held.id FROM public.values held))
        AND (unwritten_variable_id IS NULL OR (unwritten_variable_template_namespace_id, unwritten_variable_template_id, unwritten_variable_namespace_id, unwritten_variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration)));
CREATE POLICY procedure_decision_inputs_blocked ON procedure_decision_inputs AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT, INSERT ON procedure_step_stops TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_step_stops_select ON procedure_step_stops FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_step_stops_insert ON procedure_step_stops FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived)
        AND (parent_template_namespace_id, parent_template_id, step_namespace_id, step_id)
            IN (SELECT step.parent_template_namespace_id, step.parent_template_id, step.namespace_id, step.id FROM public.procedure_template_steps step));
CREATE POLICY procedure_step_stops_user_insert ON procedure_step_stops AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (stopped_by_id = (SELECT authz.user_id())
        AND stopped_by_installation_namespace_id IS NULL
        AND stopped_by_id IN (SELECT stopper.id FROM public.users stopper));
CREATE POLICY procedure_step_stops_installation_insert ON procedure_step_stops AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (stopped_by_id IS NULL
        AND stopped_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND stopped_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, stopped_by_installation_namespace_id, stopped_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_step_stops_blocked ON procedure_step_stops AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT, INSERT ON procedure_step_stop_samples TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_step_stop_samples_select ON procedure_step_stop_samples FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_step_stop_samples_insert ON procedure_step_stop_samples FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived)
        AND (for_each_value_namespace_id, for_each_value_id, parent_procedure_namespace_id, parent_procedure_id, asset_namespace_id, asset_id, organization_namespace_id, organization_id)
            IN (SELECT element.collection_namespace_id, element.collection_id, element.collection_resource_namespace_id, element.collection_resource_id,
                element.asset_namespace_id, element.asset_id, element.organization_namespace_id, element.organization_id
                FROM public.asset_collection_elements element));
CREATE POLICY procedure_step_stop_samples_blocked ON procedure_step_stop_samples AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT, INSERT ON procedure_stop_reversals TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_stop_reversals_select ON procedure_stop_reversals FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_stop_reversals_insert ON procedure_stop_reversals FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived));
CREATE POLICY procedure_stop_reversals_user_insert ON procedure_stop_reversals AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (reversed_by_id = (SELECT authz.user_id())
        AND reversed_by_installation_namespace_id IS NULL
        AND reversed_by_id IN (SELECT reverser.id FROM public.users reverser));
CREATE POLICY procedure_stop_reversals_installation_insert ON procedure_stop_reversals AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (reversed_by_id IS NULL
        AND reversed_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND reversed_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, reversed_by_installation_namespace_id, reversed_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_stop_reversals_blocked ON procedure_stop_reversals AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
-- A binding belongs to the run that reads through it, and its writer reads the value it takes.
GRANT SELECT, INSERT ON procedure_bound_values TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_bound_values_select ON procedure_bound_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_bound_values_insert ON procedure_bound_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_namespace_id, procedure_id) IN (SELECT run.namespace_id, run.id FROM public.procedures run WHERE NOT run.archived)
        AND (source_procedure_namespace_id, source_procedure_id) IN (SELECT source.namespace_id, source.id FROM public.procedures source)
        AND (procedure_template_namespace_id, procedure_template_id, variable_namespace_id, variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration)
        AND (source_procedure_template_namespace_id, source_procedure_template_id, source_variable_namespace_id, source_variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration));
CREATE POLICY procedure_bound_values_user_insert ON procedure_bound_values AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (bound_by_id = (SELECT authz.user_id())
        AND bound_by_installation_namespace_id IS NULL
        AND bound_by_id IN (SELECT binder.id FROM public.users binder));
CREATE POLICY procedure_bound_values_installation_insert ON procedure_bound_values AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (bound_by_id IS NULL
        AND bound_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND bound_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, bound_by_installation_namespace_id, bound_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));
CREATE POLICY procedure_bound_values_blocked ON procedure_bound_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
-- A reason for a missed origin belongs to the run, open or completed, and a flag is the server's.
GRANT SELECT, INSERT ON procedure_origin_deviations TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_origin_deviations_select ON procedure_origin_deviations FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_origin_deviations_insert ON procedure_origin_deviations FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_namespace_id, procedure_id) IN (SELECT run.namespace_id, run.id FROM public.resources run)
        AND (person_id IS NULL OR (person_id = (SELECT authz.user_id())
            AND person_id IN (SELECT recorder.id FROM public.users recorder)))
        AND (person_id IS NOT NULL OR reason IS NOT NULL)
        AND (procedure_namespace_id, procedure_id, requirement_template_namespace_id, requirement_template_id)
            IN (SELECT run.namespace_id, run.id, run.procedure_template_namespace_id, run.procedure_template_id FROM public.procedures run WHERE NOT run.archived)
        AND (requirement_template_namespace_id, requirement_template_id, requirement_namespace_id, requirement_id, person_id IS NOT NULL)
            IN (SELECT requirement.procedure_template_namespace_id, requirement.procedure_template_id, requirement.namespace_id, requirement.id, requirement.presence_id = 'hidden'
                FROM public.procedure_template_origin_requirements requirement));
GRANT UPDATE (reason) ON procedure_origin_deviations TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_origin_deviations_update ON procedure_origin_deviations FOR UPDATE TO authenticated, bot_installation, delegated
    USING (person_id = (SELECT authz.user_id()) AND reason IS NULL)
    WITH CHECK (person_id = (SELECT authz.user_id()) AND reason IS NOT NULL);
CREATE POLICY procedure_origin_deviations_blocked ON procedure_origin_deviations AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
GRANT SELECT ON procedure_origin_flags TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_origin_flags_select ON procedure_origin_flags FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_origin_flags_blocked_select ON procedure_origin_flags AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
-- A correction and a deviation belong to the run of their value, and an evaluation to the run of its decision.
GRANT SELECT, INSERT ON procedure_value_corrections TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_value_corrections_select ON procedure_value_corrections FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_value_corrections_insert ON procedure_value_corrections FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_namespace_id, procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (procedure_namespace_id, procedure_id) IN (SELECT run.namespace_id, run.id FROM public.resources run)
        AND (procedure_namespace_id, procedure_id, variable_namespace_id, variable_id, iteration, version)
            IN (SELECT corrected.procedure_namespace_id, corrected.procedure_id, corrected.variable_namespace_id, corrected.variable_id, corrected.iteration, corrected.version FROM public.procedure_values corrected
                WHERE NOT corrected.archived));
CREATE POLICY procedure_value_corrections_blocked ON procedure_value_corrections AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON value_deviations TO authenticated, bot_installation, delegated;
CREATE POLICY value_deviations_select ON value_deviations FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY value_deviations_insert ON value_deviations FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (resource_namespace_id, resource_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (resource_namespace_id, resource_id) IN (SELECT owner.namespace_id, owner.id FROM public.resources owner)
        AND (resource_namespace_id, resource_id, value_namespace_id, value_id)
            IN (SELECT kept.resource_namespace_id, kept.resource_id, kept.namespace_id, kept.id FROM public.values kept
                WHERE kept.table_name_id = 'procedure_values' AND NOT kept.archived));
CREATE POLICY value_deviations_blocked ON value_deviations AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_decision_evaluations TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_decision_evaluations_select ON procedure_decision_evaluations FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_decision_evaluations_insert ON procedure_decision_evaluations FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived)
        AND (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id)
            IN (SELECT held.resource_namespace_id, held.resource_id, held.namespace_id, held.id FROM public.values held)
        AND (chosen_template_id IS NULL OR (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, chosen_template_namespace_id, chosen_template_id)
            IN (SELECT alternative.step_namespace_id, alternative.step_id, alternative.parent_template_namespace_id, alternative.parent_template_id, alternative.child_template_namespace_id, alternative.child_template_id
                FROM public.procedure_template_step_alternatives alternative)));
CREATE POLICY procedure_decision_evaluations_blocked ON procedure_decision_evaluations AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE POLICY procedure_decision_evaluations_user_insert ON procedure_decision_evaluations AS RESTRICTIVE FOR INSERT TO authenticated, delegated
    WITH CHECK (confirmed_by_id = (SELECT authz.user_id())
        AND confirmed_by_id IN (SELECT confirmer.id FROM public.users confirmer));
CREATE POLICY procedure_decision_evaluations_installation_insert ON procedure_decision_evaluations AS RESTRICTIVE FOR INSERT TO bot_installation
    WITH CHECK (confirmed_by_installation_namespace_id = (SELECT authz.acting_installation_namespace_id())
        AND confirmed_by_installation_id = (SELECT authz.acting_installation_id())
        AND (organization_namespace_id, organization_id, confirmed_by_installation_namespace_id, confirmed_by_installation_id)
            IN (SELECT installation.organization_namespace_id, installation.organization_id, installation.namespace_id, installation.id FROM public.app_installations installation));

GRANT SELECT, INSERT ON procedure_decision_evaluation_inputs TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_decision_evaluation_inputs_select ON procedure_decision_evaluation_inputs FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))
        OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM public.readable_runs())));
CREATE POLICY procedure_decision_evaluation_inputs_insert ON procedure_decision_evaluation_inputs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_procedure_namespace_id, parent_procedure_id) IN (SELECT parent.namespace_id, parent.id FROM public.procedures parent WHERE NOT parent.archived)
        AND (value_id IS NULL OR (value_resource_namespace_id, value_resource_id, value_namespace_id, value_id)
            IN (SELECT held.resource_namespace_id, held.resource_id, held.namespace_id, held.id FROM public.values held))
        AND (unwritten_variable_id IS NULL OR (unwritten_variable_template_namespace_id, unwritten_variable_template_id, unwritten_variable_namespace_id, unwritten_variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration)));
CREATE POLICY procedure_decision_evaluation_inputs_blocked ON procedure_decision_evaluation_inputs AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT ON instructed_values, procedure_decision_flips, procedure_decision_frames, procedure_decision_rules, procedure_decision_flags TO authenticated, bot_installation, delegated;
GRANT SELECT ON frame_values_depth_0, frame_values_depth_1, frame_values_depth_2, frame_values_depth_3, frame_values_depth_4, frame_values_recorded, frame_values_read, frame_values,
    sample_step_batch_values, sample_step_batches, sample_step_progress, sample_step_outcomes, sample_step_states, sample_time_limits, procedure_template_failure_steps TO authenticated, bot_installation, delegated;

GRANT SELECT, INSERT ON model_property_values TO authenticated, bot_installation, delegated;
CREATE POLICY model_property_values_select ON model_property_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM public.readable_models()));
CREATE POLICY model_property_values_insert ON model_property_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
            IN (SELECT property.model_namespace_id, property.model_id, property.namespace_id, property.id FROM public.model_property_declarations property)
        AND (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration));
CREATE POLICY model_property_values_archived_insert ON model_property_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY model_property_values_blocked ON model_property_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON asset_property_values TO authenticated, bot_installation, delegated;
CREATE POLICY asset_property_values_select ON asset_property_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY asset_property_values_insert ON asset_property_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_namespace_id, asset_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
            IN (SELECT property.model_namespace_id, property.model_id, property.namespace_id, property.id FROM public.model_property_declarations property)
        AND (declaration_model_namespace_id, declaration_model_id, declaration_namespace_id, declaration_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration)
        AND (writing_procedure_id IS NULL
            OR ((writing_procedure_namespace_id, writing_procedure_id) IN (SELECT run.namespace_id, run.id FROM public.procedures run)
                AND (writing_procedure_template_namespace_id, writing_procedure_template_id, writing_variable_namespace_id, writing_variable_id)
                    IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration))));
CREATE POLICY asset_property_values_archived_insert ON asset_property_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY asset_property_values_blocked ON asset_property_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_template_argument_values TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_argument_values_select ON procedure_template_argument_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_argument_values_insert ON procedure_template_argument_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (parent_template_namespace_id, parent_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (child_template_namespace_id, child_template_id, child_variable_namespace_id, child_variable_id)
            IN (SELECT declaration.owner_namespace_id, declaration.owner_id, declaration.namespace_id, declaration.id FROM public.value_declarations declaration));
CREATE POLICY procedure_template_argument_values_archived_insert ON procedure_template_argument_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_argument_values_blocked ON procedure_template_argument_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_template_origin_condition_values TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_origin_condition_values_select ON procedure_template_origin_condition_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_origin_condition_values_insert ON procedure_template_origin_condition_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_origin_condition_values_archived_insert ON procedure_template_origin_condition_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_origin_condition_values_blocked ON procedure_template_origin_condition_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON procedure_template_constraint_argument_values TO authenticated, bot_installation, delegated;
CREATE POLICY procedure_template_constraint_argument_values_select ON procedure_template_constraint_argument_values FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM public.readable_templates()));
CREATE POLICY procedure_template_constraint_argument_values_insert ON procedure_template_constraint_argument_values FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (procedure_template_namespace_id, procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY procedure_template_constraint_argument_values_archived_insert ON procedure_template_constraint_argument_values AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY procedure_template_constraint_argument_values_blocked ON procedure_template_constraint_argument_values AS RESTRICTIVE FOR ALL TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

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
-- Records each inserted or deleted `procedure_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_decisions_audit AFTER INSERT OR DELETE ON procedure_decisions
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_decisions_update_audit AFTER UPDATE ON procedure_decisions
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_step_stops` row in connetto's `audit_events`.
CREATE TRIGGER procedure_step_stops_audit AFTER INSERT OR DELETE ON procedure_step_stops
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_step_stops` row in connetto's `audit_events`.
CREATE TRIGGER procedure_step_stops_update_audit AFTER UPDATE ON procedure_step_stops
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_stop_reversals` row in connetto's `audit_events`.
CREATE TRIGGER procedure_stop_reversals_audit AFTER INSERT OR DELETE ON procedure_stop_reversals
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_stop_reversals` row in connetto's `audit_events`.
CREATE TRIGGER procedure_stop_reversals_update_audit AFTER UPDATE ON procedure_stop_reversals
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_bound_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_bound_values_audit AFTER INSERT OR DELETE ON procedure_bound_values
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_bound_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_bound_values_update_audit AFTER UPDATE ON procedure_bound_values
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_origin_deviations` row in connetto's `audit_events`.
CREATE TRIGGER procedure_origin_deviations_audit AFTER INSERT OR DELETE ON procedure_origin_deviations
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_origin_deviations` row in connetto's `audit_events`.
CREATE TRIGGER procedure_origin_deviations_update_audit AFTER UPDATE ON procedure_origin_deviations
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_loop_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_loop_decisions_audit AFTER INSERT OR DELETE ON procedure_loop_decisions
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_loop_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_loop_decisions_update_audit AFTER UPDATE ON procedure_loop_decisions
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_branch_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_branch_decisions_audit AFTER INSERT OR DELETE ON procedure_branch_decisions
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_branch_decisions` row in connetto's `audit_events`.
CREATE TRIGGER procedure_branch_decisions_update_audit AFTER UPDATE ON procedure_branch_decisions
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_values_audit AFTER INSERT OR DELETE ON procedure_values
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_values` row in connetto's `audit_events`.
CREATE TRIGGER procedure_values_update_audit AFTER UPDATE ON procedure_values
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each inserted or deleted `procedure_decision_evaluations` row in connetto's `audit_events`.
CREATE TRIGGER procedure_decision_evaluations_audit AFTER INSERT OR DELETE ON procedure_decision_evaluations
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records each changed `procedure_decision_evaluations` row in connetto's `audit_events`.
CREATE TRIGGER procedure_decision_evaluations_update_audit AFTER UPDATE ON procedure_decision_evaluations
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
