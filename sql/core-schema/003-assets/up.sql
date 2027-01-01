CREATE TABLE drawings (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id) CHECK (table_name_id = 'drawings'::public.table_kind),
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    svg TEXT NOT NULL CHECK (svg <> '' AND octet_length(svg) <= 1048576),
    UNIQUE (project_namespace_id, project_id, name, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE drawings IS 'Drawings showing asset models in procedure animations, each one `svgoat` asset whose `part-NAME` groups models may show alone. A drawing is a connetto `resource` of kind `''ownable''` living in one project, whose name is unique within that project.';
COMMENT ON COLUMN drawings.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN drawings.id IS 'Resource identity.';
COMMENT ON COLUMN drawings.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN drawings.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN drawings.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN drawings.project_id IS 'Project containing this ownable.';
COMMENT ON COLUMN drawings.table_name_id IS 'Concrete APS table holding this row.';
COMMENT ON COLUMN drawings.name IS 'Name, unique within the project.';
COMMENT ON COLUMN drawings.description IS 'Free-text description.';
COMMENT ON COLUMN drawings.svg IS 'SVG text of the `svgoat` asset, at most 1 MiB.';
COMMENT ON COLUMN drawings.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN drawings.kind IS 'Resource kind fixed to `''ownable''`.';
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON drawings (table_name_id);
INSERT INTO table_names (id) VALUES ('drawings');

CREATE TABLE asset_models (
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
    drawing_part TEXT CHECK ((drawing_part ~ '^[^[:space:]]+$') AND length(drawing_part) <= 255),
    parent_model_namespace_id UUID,
    parent_model_id UUID,
    parent_model_organization_namespace_id UUID,
    parent_model_organization_id UUID,
    CHECK ((parent_model_organization_namespace_id IS NULL) = (parent_model_id IS NULL)),
    CHECK ((parent_model_organization_id IS NULL) = (parent_model_id IS NULL)),
    FOREIGN KEY (parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id),
    CHECK ((parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)),
    CHECK ((parent_model_namespace_id, parent_model_id) <> (namespace_id, id)),
    UNIQUE (project_namespace_id, project_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id),
    UNIQUE (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, parent_model_namespace_id, parent_model_id),
    UNIQUE (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id),
    UNIQUE (namespace_id, id, parent_model_namespace_id, parent_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    parent_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    properties_frozen BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (parent_model_namespace_id, parent_model_id, parent_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE asset_models IS 'Asset models describe kinds of things (a tube model, a balance model, a plant species), assets are the tracked things themselves. Both are connetto `resources` of kind `''ownable''` living in one project, whose name is unique within that project.';
COMMENT ON COLUMN asset_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN asset_models.id IS 'Identifier of the connetto `resource` of kind `''ownable''` this model extends.';
COMMENT ON COLUMN asset_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_models.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN asset_models.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN asset_models.project_id IS 'connetto project holding the model.';
COMMENT ON COLUMN asset_models.table_name_id IS 'Most concrete APS table holding this model.';
COMMENT ON COLUMN asset_models.name IS 'Name, unique within the project.';
COMMENT ON COLUMN asset_models.description IS 'Free-text description.';
COMMENT ON COLUMN asset_models.drawing_part IS '`part-NAME` group showing the model alone in every view of it, absent when the nearest ancestor setting one names it or the whole drawings show the model.';
COMMENT ON COLUMN asset_models.parent_model_namespace_id IS 'Namespace of `parent_model_id`.';
COMMENT ON COLUMN asset_models.parent_model_id IS 'More general model this one specialises. Immutable, so the rows of `asset_model_ancestors` never go stale.';
COMMENT ON COLUMN asset_models.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN asset_models.parent_model_organization_id IS 'connetto organization owning the row named by `parent_model_id`.';
COMMENT ON COLUMN asset_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN asset_models.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN asset_models.parent_model_archived IS 'Archive state of the row named by `parent_model_id`.';
COMMENT ON COLUMN asset_models.properties_frozen IS 'Whether a published template named or a run bound the model or one below it, which freezes its property values.';
-- Supports lookups by `parent_model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON asset_models (parent_model_namespace_id, parent_model_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON asset_models (table_name_id);
INSERT INTO table_names (id) VALUES ('asset_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('asset_models', 'asset_models');

CREATE TABLE asset_model_drawings (
    asset_model_namespace_id UUID NOT NULL,
    asset_model_id UUID NOT NULL,
    view_id TEXT NOT NULL REFERENCES drawing_views (id),
    PRIMARY KEY (asset_model_namespace_id, asset_model_id, view_id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    front_view_id TEXT NOT NULL GENERATED ALWAYS AS ('front') STORED,
    CONSTRAINT asset_model_drawings_front_fkey FOREIGN KEY (asset_model_namespace_id, asset_model_id, front_view_id) REFERENCES asset_model_drawings (asset_model_namespace_id, asset_model_id, view_id) DEFERRABLE INITIALLY DEFERRED,
    drawing_namespace_id UUID NOT NULL,
    drawing_id UUID NOT NULL,
    FOREIGN KEY (drawing_namespace_id, drawing_id) REFERENCES drawings (namespace_id, id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    drawing_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, archived, organization_namespace_id, organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (drawing_namespace_id, drawing_id, drawing_archived) REFERENCES drawings (namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE asset_model_drawings IS 'The drawing showing an asset model in one view. A model with any drawing has one in the view `front`, and a model with none takes every view of its nearest ancestor that has drawings.';
COMMENT ON COLUMN asset_model_drawings.asset_model_namespace_id IS 'Namespace of `asset_model_id`.';
COMMENT ON COLUMN asset_model_drawings.asset_model_id IS 'Model the drawing shows.';
COMMENT ON COLUMN asset_model_drawings.view_id IS 'View the drawing shows the model in.';
COMMENT ON COLUMN asset_model_drawings.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_model_drawings.organization_id IS 'connetto organization owning the model.';
COMMENT ON COLUMN asset_model_drawings.front_view_id IS 'Constant `front`, the view a model with any drawing has.';
COMMENT ON COLUMN asset_model_drawings.drawing_namespace_id IS 'Namespace of `drawing_id`.';
COMMENT ON COLUMN asset_model_drawings.drawing_id IS 'Drawing showing the model.';
COMMENT ON COLUMN asset_model_drawings.archived IS 'Archive state inherited from the model.';
COMMENT ON COLUMN asset_model_drawings.drawing_archived IS 'Archive state of the row named by `drawing_id`.';
-- Supports lookups by `view_id` and the foreign key check from `drawing_views`.
CREATE INDEX ON asset_model_drawings (view_id);
-- Supports lookups by `drawing_id` and the foreign key check from `drawings`.
CREATE INDEX ON asset_model_drawings (drawing_namespace_id, drawing_id);
INSERT INTO table_names (id) VALUES ('asset_model_drawings');

CREATE TABLE drawing_poses (
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    inputs_digest BYTEA NOT NULL CONSTRAINT drawing_poses_inputs_digest_length CHECK (octet_length(inputs_digest) = 32),
    PRIMARY KEY (organization_namespace_id, organization_id, inputs_digest),
    FOREIGN KEY (organization_namespace_id, organization_id) REFERENCES organizations (namespace_id, id) ON DELETE CASCADE,
    record TEXT NOT NULL CONSTRAINT drawing_poses_record_length CHECK (octet_length(record) <= 65536) CONSTRAINT drawing_poses_record_json CHECK (record IS JSON)
);
COMMENT ON TABLE drawing_poses IS 'Where the balls, the powder and the pellet lie at the end of each lab scene, computed once per organization for everything the scenes read. A row never changes, and a deleted one can be computed again.';
COMMENT ON COLUMN drawing_poses.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN drawing_poses.organization_id IS 'connetto organization whose members read the poses.';
COMMENT ON COLUMN drawing_poses.inputs_digest IS 'SHA-256 of everything the poses depend on, as `aps-animations` computes it.';
COMMENT ON COLUMN drawing_poses.record IS 'The `Poses` of `aps-animations` as JSON, at most 64 KiB.';

CREATE TABLE drawing_pose_requests (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (organization_namespace_id, organization_id) REFERENCES organizations (namespace_id, id) ON DELETE CASCADE,
    ball_model_namespace_id UUID NOT NULL,
    ball_model_id UUID NOT NULL,
    FOREIGN KEY (ball_model_namespace_id, ball_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    centrifuge_model_namespace_id UUID NOT NULL,
    centrifuge_model_id UUID NOT NULL,
    FOREIGN KEY (centrifuge_model_namespace_id, centrifuge_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    dispenser_model_namespace_id UUID NOT NULL,
    dispenser_model_id UUID NOT NULL,
    FOREIGN KEY (dispenser_model_namespace_id, dispenser_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    mill_model_namespace_id UUID NOT NULL,
    mill_model_id UUID NOT NULL,
    FOREIGN KEY (mill_model_namespace_id, mill_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    rack_model_namespace_id UUID NOT NULL,
    rack_model_id UUID NOT NULL,
    FOREIGN KEY (rack_model_namespace_id, rack_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    sample_model_namespace_id UUID NOT NULL,
    sample_model_id UUID NOT NULL,
    FOREIGN KEY (sample_model_namespace_id, sample_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    solvent_model_namespace_id UUID NOT NULL,
    solvent_model_id UUID NOT NULL,
    FOREIGN KEY (solvent_model_namespace_id, solvent_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    vial_model_namespace_id UUID NOT NULL,
    vial_model_id UUID NOT NULL,
    FOREIGN KEY (vial_model_namespace_id, vial_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE
);
COMMENT ON TABLE drawing_pose_requests IS 'Requests of devices for poses `drawing_poses` lacks, each naming the models the lab scenes show. The service deletes a request once its poses are stored.';
COMMENT ON COLUMN drawing_pose_requests.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN drawing_pose_requests.id IS 'Identifier of the request.';
COMMENT ON COLUMN drawing_pose_requests.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN drawing_pose_requests.organization_id IS 'connetto organization the poses are stored for.';
COMMENT ON COLUMN drawing_pose_requests.ball_model_namespace_id IS 'Namespace of `ball_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.ball_model_id IS 'Model of the milling balls.';
COMMENT ON COLUMN drawing_pose_requests.centrifuge_model_namespace_id IS 'Namespace of `centrifuge_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.centrifuge_model_id IS 'Model of the centrifuge.';
COMMENT ON COLUMN drawing_pose_requests.dispenser_model_namespace_id IS 'Namespace of `dispenser_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.dispenser_model_id IS 'Model of the solvent dispenser.';
COMMENT ON COLUMN drawing_pose_requests.mill_model_namespace_id IS 'Namespace of `mill_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.mill_model_id IS 'Model of the ball mill.';
COMMENT ON COLUMN drawing_pose_requests.rack_model_namespace_id IS 'Namespace of `rack_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.rack_model_id IS 'Model of the vial rack.';
COMMENT ON COLUMN drawing_pose_requests.sample_model_namespace_id IS 'Namespace of `sample_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.sample_model_id IS 'Model of the milled sample.';
COMMENT ON COLUMN drawing_pose_requests.solvent_model_namespace_id IS 'Namespace of `solvent_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.solvent_model_id IS 'Model of the solvent.';
COMMENT ON COLUMN drawing_pose_requests.vial_model_namespace_id IS 'Namespace of `vial_model_id`.';
COMMENT ON COLUMN drawing_pose_requests.vial_model_id IS 'Model of the vial.';
-- Supports the foreign key check from `organizations`.
CREATE INDEX ON drawing_pose_requests (organization_namespace_id, organization_id);
-- The indexes below support the foreign key checks from `asset_models`.
CREATE INDEX ON drawing_pose_requests (ball_model_namespace_id, ball_model_id);
CREATE INDEX ON drawing_pose_requests (centrifuge_model_namespace_id, centrifuge_model_id);
CREATE INDEX ON drawing_pose_requests (dispenser_model_namespace_id, dispenser_model_id);
CREATE INDEX ON drawing_pose_requests (mill_model_namespace_id, mill_model_id);
CREATE INDEX ON drawing_pose_requests (rack_model_namespace_id, rack_model_id);
CREATE INDEX ON drawing_pose_requests (sample_model_namespace_id, sample_model_id);
CREATE INDEX ON drawing_pose_requests (solvent_model_namespace_id, solvent_model_id);
CREATE INDEX ON drawing_pose_requests (vial_model_namespace_id, vial_model_id);

CREATE TABLE asset_model_ancestors (
    descendant_model_namespace_id UUID NOT NULL,
    descendant_model_id UUID NOT NULL,
    FOREIGN KEY (descendant_model_namespace_id, descendant_model_id, organization_namespace_id, organization_id)
        REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    ancestor_model_namespace_id UUID NOT NULL,
    ancestor_model_id UUID NOT NULL,
    FOREIGN KEY (ancestor_model_namespace_id, ancestor_model_id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    parent_model_namespace_id UUID,
    parent_model_id UUID,
    CHECK ((parent_model_namespace_id IS NULL) = (parent_model_id IS NULL)),
    PRIMARY KEY (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id),
    UNIQUE (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    CHECK ((parent_model_id IS NULL) = ((descendant_model_namespace_id, descendant_model_id) = (ancestor_model_namespace_id, ancestor_model_id))),
    FOREIGN KEY (descendant_model_namespace_id, descendant_model_id, parent_model_namespace_id, parent_model_id, organization_namespace_id, organization_id)
        REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    FOREIGN KEY (parent_model_namespace_id, parent_model_id, ancestor_model_namespace_id, ancestor_model_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id) ON DELETE CASCADE
);
COMMENT ON TABLE asset_model_ancestors IS 'Reflexive transitive closure maintained when an asset model is inserted.';
COMMENT ON COLUMN asset_model_ancestors.descendant_model_namespace_id IS 'Namespace of `descendant_model_id`.';
COMMENT ON COLUMN asset_model_ancestors.descendant_model_id IS 'Model whose ancestors the row lists.';
COMMENT ON COLUMN asset_model_ancestors.ancestor_model_namespace_id IS 'Namespace of `ancestor_model_id`.';
COMMENT ON COLUMN asset_model_ancestors.ancestor_model_id IS 'Ancestor of the descendant, or the descendant itself.';
COMMENT ON COLUMN asset_model_ancestors.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN asset_model_ancestors.organization_id IS 'connetto organization owning the descendant.';
COMMENT ON COLUMN asset_model_ancestors.parent_model_namespace_id IS 'Namespace of `parent_model_id`.';
COMMENT ON COLUMN asset_model_ancestors.parent_model_id IS 'Parent of the descendant, through which the ancestor is reached. Null on the reflexive row.';
-- Supports lookups by `ancestor_model_id` and the cascade from `asset_models`.
CREATE INDEX ON asset_model_ancestors (ancestor_model_namespace_id, ancestor_model_id);
-- Supports lookups by `parent_model_id` and `ancestor_model_id`, and the cascade from `asset_model_ancestors`.
CREATE INDEX ON asset_model_ancestors (parent_model_namespace_id, parent_model_id, ancestor_model_namespace_id, ancestor_model_id);
INSERT INTO table_names (id) VALUES ('asset_model_ancestors');

-- Writes the `asset_model_ancestors` rows of a new model, itself and every ancestor of its parent.
CREATE FUNCTION record_asset_model_ancestors() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    INSERT INTO public.asset_model_ancestors
        (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id,
         organization_namespace_id, organization_id)
    VALUES (NEW.namespace_id, NEW.id, NEW.namespace_id, NEW.id,
        NEW.organization_namespace_id, NEW.organization_id);
    INSERT INTO public.asset_model_ancestors
        (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id,
         organization_namespace_id, organization_id, parent_model_namespace_id, parent_model_id)
    SELECT NEW.namespace_id, NEW.id, ancestor.ancestor_model_namespace_id, ancestor.ancestor_model_id,
        NEW.organization_namespace_id, NEW.organization_id, NEW.parent_model_namespace_id, NEW.parent_model_id
    FROM public.asset_model_ancestors ancestor
    WHERE (ancestor.descendant_model_namespace_id, ancestor.descendant_model_id) = (NEW.parent_model_namespace_id, NEW.parent_model_id);
    RETURN NULL;
END;
$$;
ALTER FUNCTION record_asset_model_ancestors() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION record_asset_model_ancestors() FROM PUBLIC;
-- Records the ancestors of a new model.
CREATE TRIGGER asset_models_ancestors AFTER INSERT ON asset_models
    FOR EACH ROW EXECUTE FUNCTION record_asset_model_ancestors();

-- Rejects a model whose ancestor rows are incomplete at commit, or whose
-- parent descends from it, which two models naming each other as parent in
-- one transaction would otherwise pass.
CREATE FUNCTION check_asset_model_ancestors() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM public.asset_models model WHERE (model.namespace_id, model.id) = (NEW.namespace_id, NEW.id)) THEN
        RETURN NULL;
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM public.asset_model_ancestors own_row
        WHERE (own_row.descendant_model_namespace_id, own_row.descendant_model_id) = (NEW.namespace_id, NEW.id) AND (own_row.ancestor_model_namespace_id, own_row.ancestor_model_id) = (NEW.namespace_id, NEW.id)
    ) OR EXISTS (
        SELECT 1 FROM public.asset_model_ancestors parent_row
        WHERE (parent_row.descendant_model_namespace_id, parent_row.descendant_model_id) = (NEW.parent_model_namespace_id, NEW.parent_model_id)
          AND NOT EXISTS (
              SELECT 1 FROM public.asset_model_ancestors own_row
              WHERE (own_row.descendant_model_namespace_id, own_row.descendant_model_id) = (NEW.namespace_id, NEW.id)
                AND (own_row.ancestor_model_namespace_id, own_row.ancestor_model_id) = (parent_row.ancestor_model_namespace_id, parent_row.ancestor_model_id)
          )
    ) THEN
        RAISE EXCEPTION 'asset model % lacks rows in asset_model_ancestors', NEW.id
            USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.asset_model_ancestors parent_row
        WHERE (parent_row.descendant_model_namespace_id, parent_row.descendant_model_id) = (NEW.parent_model_namespace_id, NEW.parent_model_id) AND (parent_row.ancestor_model_namespace_id, parent_row.ancestor_model_id) = (NEW.namespace_id, NEW.id)
    ) THEN
        RAISE EXCEPTION 'asset model % descends from its own parent %', NEW.id, NEW.parent_model_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_asset_model_ancestors() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_asset_model_ancestors() FROM PUBLIC;
-- Rejects at commit a new model with incomplete ancestor rows or a parent that descends from it.
CREATE CONSTRAINT TRIGGER asset_models_ancestors_complete AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_asset_model_ancestors();

-- Rejects a model whose table is not an asset model table, or whose parent
-- sits on a table that is neither the model's, one the model's extends, nor
-- an admitted parent table of those or a table extending it.
CREATE FUNCTION guard_asset_model() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    model_parent_table_name_id public.table_kind;
BEGIN
    PERFORM public.require_table_path(NEW.table_name_id, NEW.id, TG_TABLE_NAME::public.table_kind);
    SELECT parent.table_name_id INTO model_parent_table_name_id FROM public.asset_models parent WHERE (parent.namespace_id, parent.id) = (NEW.parent_model_namespace_id, NEW.parent_model_id);
    IF model_parent_table_name_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM public.table_name_ancestors path
        WHERE path.descendant_table_name_id = NEW.table_name_id AND path.ancestor_table_name_id = model_parent_table_name_id
    ) AND NOT EXISTS (
        SELECT 1 FROM public.table_name_ancestors path
        JOIN public.table_name_admitted_parents admitted ON admitted.table_name_id = path.ancestor_table_name_id
        JOIN public.table_name_ancestors parent_path ON parent_path.ancestor_table_name_id = admitted.parent_table_name_id
        WHERE path.descendant_table_name_id = NEW.table_name_id AND parent_path.descendant_table_name_id = model_parent_table_name_id
    ) THEN
        RAISE EXCEPTION 'asset model % of table % cannot have parent % of table %',
            NEW.id, NEW.table_name_id, NEW.parent_model_id, model_parent_table_name_id
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_asset_model() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_asset_model() FROM PUBLIC;
-- Rejects a new model on a table that is not an asset model table or under a parent on a table it does not admit.
CREATE TRIGGER asset_models_guard AFTER INSERT ON asset_models
    FOR EACH ROW EXECUTE FUNCTION guard_asset_model();

-- Rejects a row of an asset model subtype table that is not on the path of
-- its model's `table_name_id`.
CREATE FUNCTION check_asset_model_subtype() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_table_path(
        (SELECT model.table_name_id FROM public.asset_models model WHERE (model.namespace_id, model.id) = (NEW.namespace_id, NEW.id)), NEW.id, TG_TABLE_NAME::public.table_kind);
    RETURN NEW;
END;
$$;
ALTER FUNCTION check_asset_model_subtype() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_asset_model_subtype() FROM PUBLIC;


CREATE TABLE physical_asset_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE physical_asset_models IS 'Asset models of physical things, which physical assets instantiate.';
COMMENT ON COLUMN physical_asset_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN physical_asset_models.id IS 'Identifier of the asset model this row specialises.';
COMMENT ON COLUMN physical_asset_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN physical_asset_models.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN physical_asset_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('physical_asset_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'physical_asset_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'asset_models'
    UNION SELECT 'physical_asset_models', 'physical_asset_models';
-- Rejects a `physical_asset_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER physical_asset_models_path AFTER INSERT ON physical_asset_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `physical_asset_models` row its table requires.
CREATE FUNCTION require_physical_asset_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'physical_asset_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.physical_asset_models row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'physical_asset_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_physical_asset_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_physical_asset_models_row() FROM PUBLIC;
REVOKE ALL ON physical_asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON physical_asset_models TO aps_writer;
-- Requires the `physical_asset_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER physical_asset_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'physical_asset_models')
    EXECUTE FUNCTION require_physical_asset_models_row();
-- Keeps a model from losing its `physical_asset_models` row.
CREATE CONSTRAINT TRIGGER physical_asset_models_kept AFTER DELETE ON physical_asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_physical_asset_models_row();

CREATE TABLE digital_asset_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    mime_type TEXT NOT NULL CHECK (mime_type <> '' AND length(mime_type) <= 255),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, mime_type, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE digital_asset_models IS 'Asset models of digital files, each with the media type of its files.';
COMMENT ON COLUMN digital_asset_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN digital_asset_models.id IS 'Identifier of the asset model this row specialises.';
COMMENT ON COLUMN digital_asset_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN digital_asset_models.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN digital_asset_models.mime_type IS 'Media type of the files this model describes.';
COMMENT ON COLUMN digital_asset_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('digital_asset_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'digital_asset_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'asset_models'
    UNION SELECT 'digital_asset_models', 'digital_asset_models';
-- Rejects a `digital_asset_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER digital_asset_models_path AFTER INSERT ON digital_asset_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `digital_asset_models` row its table requires.
CREATE FUNCTION require_digital_asset_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'digital_asset_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.digital_asset_models row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'digital_asset_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_digital_asset_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_digital_asset_models_row() FROM PUBLIC;
REVOKE ALL ON digital_asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON digital_asset_models TO aps_writer;
-- Requires the `digital_asset_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER digital_asset_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'digital_asset_models')
    EXECUTE FUNCTION require_digital_asset_models_row();
-- Keeps a model from losing its `digital_asset_models` row.
CREATE CONSTRAINT TRIGGER digital_asset_models_kept AFTER DELETE ON digital_asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_digital_asset_models_row();

CREATE TABLE assets (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    model_namespace_id UUID NOT NULL,
    model_id UUID NOT NULL,
    model_organization_namespace_id UUID NOT NULL,
    model_organization_id UUID NOT NULL,
    FOREIGN KEY (model_namespace_id, model_id, model_organization_namespace_id, model_organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id),
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (project_namespace_id, project_id, name, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, model_namespace_id, model_id),
    UNIQUE (namespace_id, id, model_namespace_id, model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (model_namespace_id, model_id, model_archived, model_organization_namespace_id, model_organization_id) REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE assets IS 'Tracked things, each a connetto `resource` of kind `''ownable''` in one project that instantiates one asset model.';
COMMENT ON COLUMN assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN assets.id IS 'Identifier of the connetto `resource` of kind `''ownable''` this asset extends.';
COMMENT ON COLUMN assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN assets.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN assets.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN assets.project_id IS 'connetto project holding the asset.';
COMMENT ON COLUMN assets.table_name_id IS 'Most concrete APS table holding this asset.';
COMMENT ON COLUMN assets.model_namespace_id IS 'Namespace of `model_id`.';
COMMENT ON COLUMN assets.model_id IS 'Model the asset instantiates. Immutable. Deleting a model is refused while assets of it exist.';
COMMENT ON COLUMN assets.model_organization_namespace_id IS 'Namespace of `model_organization_id`.';
COMMENT ON COLUMN assets.model_organization_id IS 'connetto organization owning the row named by `model_id`.';
COMMENT ON COLUMN assets.name IS 'Name, unique within the project.';
COMMENT ON COLUMN assets.description IS 'Free-text description.';
COMMENT ON COLUMN assets.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN assets.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN assets.model_archived IS 'Archive state of the row named by `model_id`.';
-- Supports lookups by `model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON assets (model_namespace_id, model_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON assets (table_name_id);
INSERT INTO table_names (id) VALUES ('assets');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('assets', 'assets');
UPDATE table_names SET instance_table_name_id = 'assets' WHERE id = 'asset_models';

-- Rejects an asset whose table is not an asset table, or not the instance
-- table of its model's table.
CREATE FUNCTION guard_asset() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    model_table public.table_kind;
    instance_table public.table_kind;
BEGIN
    PERFORM public.require_table_path(NEW.table_name_id, NEW.id, TG_TABLE_NAME::public.table_kind);
    SELECT model.table_name_id INTO model_table FROM public.asset_models model WHERE (model.namespace_id, model.id) = (NEW.model_namespace_id, NEW.model_id);
    instance_table := public.instance_table_name(model_table);
    IF instance_table IS DISTINCT FROM NEW.table_name_id THEN
        RAISE EXCEPTION 'asset % does not name its model instance table', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION guard_asset() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION guard_asset() FROM PUBLIC;
-- Rejects a new asset whose table is not the instance table of its model's table.
CREATE TRIGGER assets_guard AFTER INSERT ON assets
    FOR EACH ROW EXECUTE FUNCTION guard_asset();

-- Rejects a row of an asset subtype table that is not on the path of its
-- asset's `table_name_id`.
CREATE FUNCTION check_asset_subtype() RETURNS TRIGGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.require_table_path(
        (SELECT asset.table_name_id FROM public.assets asset WHERE (asset.namespace_id, asset.id) = (NEW.namespace_id, NEW.id)), NEW.id, TG_TABLE_NAME::public.table_kind);
    RETURN NEW;
END;
$$;
ALTER FUNCTION check_asset_subtype() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_asset_subtype() FROM PUBLIC;


-- Locks an asset row, so the lifetime checks of one asset run one after the
-- other.
CREATE FUNCTION lock_asset(locked_asset_namespace_id UUID, locked_asset_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    PERFORM asset.id FROM public.assets asset WHERE (asset.namespace_id, asset.id) = (locked_asset_namespace_id, locked_asset_id) FOR NO KEY UPDATE;
END;
$$;
GRANT USAGE ON SCHEMA authz TO aps_writer;
GRANT EXECUTE ON FUNCTION authz.organization_kinds_with(authz.role), authz.residual_read_resources(authz.role, BOOLEAN), authz.caller_id(), authz.blocking_organizations(), authz.scope_allows(TEXT, authz.list_verb) TO aps_writer;
REVOKE ALL ON asset_model_ancestors FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
REVOKE ALL ON asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, UPDATE (properties_frozen) ON asset_models TO aps_writer;
GRANT SELECT ON asset_model_ancestors TO aps_writer;
GRANT INSERT ON asset_model_ancestors TO aps_writer;
REVOKE ALL ON assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, UPDATE (id) ON assets TO aps_writer;
ALTER FUNCTION lock_asset(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION lock_asset(UUID, UUID) FROM PUBLIC;

CREATE TABLE physical_assets (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    physical_asset_model_namespace_id UUID NOT NULL,
    physical_asset_model_id UUID NOT NULL,
    physical_asset_model_organization_namespace_id UUID NOT NULL,
    physical_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, physical_asset_model_namespace_id, physical_asset_model_id, organization_namespace_id, organization_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE physical_assets IS 'Assets that are physical things, each instantiating a physical asset model.';
COMMENT ON COLUMN physical_assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN physical_assets.id IS 'Identifier of the asset this row specialises.';
COMMENT ON COLUMN physical_assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN physical_assets.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN physical_assets.physical_asset_model_namespace_id IS 'Namespace of `physical_asset_model_id`.';
COMMENT ON COLUMN physical_assets.physical_asset_model_id IS 'Model of the asset, which must be a physical asset model.';
COMMENT ON COLUMN physical_assets.physical_asset_model_organization_namespace_id IS 'Namespace of `physical_asset_model_organization_id`.';
COMMENT ON COLUMN physical_assets.physical_asset_model_organization_id IS 'connetto organization owning the row named by `physical_asset_model_id`.';
COMMENT ON COLUMN physical_assets.archived IS 'Archive state inherited from this resource.';
-- Supports lookups by `physical_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON physical_assets (physical_asset_model_namespace_id, physical_asset_model_id);
INSERT INTO table_names (id) VALUES ('physical_assets');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'physical_assets'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'assets'
    UNION SELECT 'physical_assets', 'physical_assets';
UPDATE table_names SET instance_table_name_id = 'physical_assets' WHERE id = 'physical_asset_models';
-- Rejects a `physical_assets` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER physical_assets_path AFTER INSERT ON physical_assets
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `physical_assets` row its table requires.
CREATE FUNCTION require_physical_assets_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'physical_assets'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.physical_assets row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'physical_assets'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_physical_assets_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_physical_assets_row() FROM PUBLIC;
REVOKE ALL ON physical_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON physical_assets TO aps_writer;
-- Requires the `physical_assets` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER physical_assets_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'physical_assets')
    EXECUTE FUNCTION require_physical_assets_row();
-- Keeps a asset from losing its `physical_assets` row.
CREATE CONSTRAINT TRIGGER physical_assets_kept AFTER DELETE ON physical_assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_physical_assets_row();

CREATE TABLE digital_assets (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    digital_asset_model_namespace_id UUID NOT NULL,
    digital_asset_model_id UUID NOT NULL,
    digital_asset_model_organization_namespace_id UUID NOT NULL,
    digital_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (digital_asset_model_namespace_id, digital_asset_model_id, digital_asset_model_organization_namespace_id, digital_asset_model_organization_id) REFERENCES digital_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, digital_asset_model_namespace_id, digital_asset_model_id, organization_namespace_id, organization_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    file_id BYTEA NOT NULL CONSTRAINT digital_assets_file_id_length CHECK (octet_length(file_id) = 32),
    CONSTRAINT digital_assets_file_id_fkey FOREIGN KEY (namespace_id, id, file_id) REFERENCES connetto_file_attachments (resource_namespace_id, resource_id, file_id) ON DELETE RESTRICT
);
COMMENT ON TABLE digital_assets IS 'Assets that are digital files, each instantiating a digital asset model.';
COMMENT ON COLUMN digital_assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN digital_assets.id IS 'Identifier of the asset this row specialises.';
COMMENT ON COLUMN digital_assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN digital_assets.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN digital_assets.digital_asset_model_namespace_id IS 'Namespace of `digital_asset_model_id`.';
COMMENT ON COLUMN digital_assets.digital_asset_model_id IS 'Model of the asset, which must be a digital asset model.';
COMMENT ON COLUMN digital_assets.digital_asset_model_organization_namespace_id IS 'Namespace of `digital_asset_model_organization_id`.';
COMMENT ON COLUMN digital_assets.digital_asset_model_organization_id IS 'connetto organization owning the row named by `digital_asset_model_id`.';
COMMENT ON COLUMN digital_assets.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN digital_assets.file_id IS 'Content identity of the file the asset is, attached to the asset before the asset names it.';
-- Supports lookups by `digital_asset_model_id` and the foreign key check from `digital_asset_models`.
CREATE INDEX ON digital_assets (digital_asset_model_namespace_id, digital_asset_model_id);
INSERT INTO table_names (id) VALUES ('digital_assets');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'digital_assets'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'assets'
    UNION SELECT 'digital_assets', 'digital_assets';
UPDATE table_names SET instance_table_name_id = 'digital_assets' WHERE id = 'digital_asset_models';
-- Rejects a `digital_assets` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER digital_assets_path AFTER INSERT ON digital_assets
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `digital_assets` row its table requires.
CREATE FUNCTION require_digital_assets_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'digital_assets'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.digital_assets row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'digital_assets'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_digital_assets_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_digital_assets_row() FROM PUBLIC;
REVOKE ALL ON digital_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON digital_assets TO aps_writer;
-- Requires the `digital_assets` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER digital_assets_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'digital_assets')
    EXECUTE FUNCTION require_digital_assets_row();
-- Keeps a asset from losing its `digital_assets` row.
CREATE CONSTRAINT TRIGGER digital_assets_kept AFTER DELETE ON digital_assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_digital_assets_row();

CREATE TABLE value_declarations (
    owner_namespace_id UUID NOT NULL,
    owner_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (owner_namespace_id, owner_id, namespace_id, id),
    owner_kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (owner_kind = 'ownable'::authz.resource_kind),
    organization_namespace_id UUID,
    organization_id UUID,
    CHECK ((organization_namespace_id IS NULL) = (organization_id IS NULL)),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, archived),
    FOREIGN KEY (organization_namespace_id, organization_id, owner_namespace_id, owner_id, owner_kind, archived)
        REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived)
        ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    catalog_function_owner_namespace_id UUID GENERATED ALWAYS AS (CASE WHEN organization_id IS NULL THEN owner_namespace_id END) STORED,
    catalog_function_owner_id UUID GENERATED ALWAYS AS (CASE WHEN organization_id IS NULL THEN owner_id END) STORED,
    CONSTRAINT value_declarations_catalog_function_fkey FOREIGN KEY (catalog_function_owner_namespace_id, catalog_function_owner_id)
        REFERENCES catalog_functions (owner_namespace_id, owner_id) ON DELETE CASCADE,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id),
    value_kind_id TEXT NOT NULL,
    storage_id public.value_storage NOT NULL,
    CONSTRAINT value_declarations_kind_storage_fkey FOREIGN KEY (value_kind_id, storage_id) REFERENCES value_kinds (id, storage_id),
    CHECK (organization_id IS NOT NULL OR NOT archived),
    asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_archived, asset_model_organization_namespace_id, asset_model_organization_id)
        REFERENCES asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    nullable BOOLEAN NOT NULL DEFAULT FALSE,
    quantity_kind_id TEXT,
    ucum_code TEXT,
    CHECK ((quantity_kind_id IS NULL) = (ucum_code IS NULL)),
    FOREIGN KEY (quantity_kind_id, ucum_code) REFERENCES quantity_kinds (id, ucum_code),
    unit TEXT CHECK (unit <> '' AND length(unit) <= 63),
    unit_text TEXT NOT NULL GENERATED ALWAYS AS (coalesce(unit, '')) STORED,
    minimum_float DOUBLE PRECISION CHECK (minimum_float < 'Infinity'::DOUBLE PRECISION),
    maximum_float DOUBLE PRECISION CHECK (maximum_float > '-Infinity'::DOUBLE PRECISION AND maximum_float <= 'Infinity'::DOUBLE PRECISION),
    tolerance_percentage DOUBLE PRECISION CONSTRAINT value_declarations_tolerance_positive CHECK (tolerance_percentage > 0.0 AND tolerance_percentage <= 100.0),
    range_enforcement_id TEXT REFERENCES range_enforcements (id),
    default_float DOUBLE PRECISION,
    minimum_integer BIGINT,
    maximum_integer BIGINT,
    default_integer BIGINT,
    default_boolean BOOLEAN,
    maximum_length INTEGER,
    default_text TEXT CHECK (default_text <> '' AND length(default_text) <= 65536),
    clock_checked BOOLEAN,
    asset_model_namespace_id UUID,
    asset_model_id UUID,
    asset_model_organization_namespace_id UUID,
    asset_model_organization_id UUID,
    CHECK ((asset_model_namespace_id IS NULL) = (asset_model_id IS NULL)),
    CHECK ((asset_model_organization_namespace_id IS NULL) = (asset_model_id IS NULL)),
    CHECK ((asset_model_organization_id IS NULL) = (asset_model_id IS NULL)),
    FOREIGN KEY (asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id)
        REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    typing_declaration_namespace_id UUID,
    typing_declaration_id UUID,
    CHECK ((typing_declaration_namespace_id IS NULL) = (typing_declaration_id IS NULL)),
    typing_declaration_value_kind_id TEXT GENERATED ALWAYS AS (CASE WHEN typing_declaration_id IS NOT NULL THEN 'asset_model' END) STORED,
    typing_declaration_storage_id public.value_storage GENERATED ALWAYS AS (CASE WHEN typing_declaration_id IS NOT NULL THEN 'asset_model'::public.value_storage END) STORED,
    CONSTRAINT value_declarations_typing_declaration_fkey
        FOREIGN KEY (owner_namespace_id, owner_id, typing_declaration_namespace_id, typing_declaration_id, typing_declaration_value_kind_id,
            typing_declaration_storage_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    role_id TEXT REFERENCES slot_roles (id),
    has_asset_model BOOLEAN NOT NULL GENERATED ALWAYS AS (asset_model_id IS NOT NULL) STORED,
    has_role BOOLEAN NOT NULL GENERATED ALWAYS AS (role_id IS NOT NULL) STORED,
    requires_asset BOOLEAN,
    placed_into_declaration_namespace_id UUID,
    placed_into_declaration_id UUID,
    CHECK ((placed_into_declaration_namespace_id IS NULL) = (placed_into_declaration_id IS NULL)),
    placed_into_declaration_value_kind_id TEXT GENERATED ALWAYS AS (CASE WHEN placed_into_declaration_id IS NOT NULL THEN 'asset' END) STORED,
    placed_into_declaration_storage_id public.value_storage GENERATED ALWAYS AS (CASE WHEN placed_into_declaration_id IS NOT NULL THEN 'asset'::public.value_storage END) STORED,
    CONSTRAINT value_declarations_placed_into_owner CHECK (placed_into_declaration_id IS NULL OR organization_id IS NOT NULL),
    CONSTRAINT value_declarations_placed_into_declaration_fkey
        FOREIGN KEY (owner_namespace_id, owner_id, placed_into_declaration_namespace_id, placed_into_declaration_id, placed_into_declaration_value_kind_id,
            placed_into_declaration_storage_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    retrieved_from_declaration_namespace_id UUID,
    retrieved_from_declaration_id UUID,
    CHECK ((retrieved_from_declaration_namespace_id IS NULL) = (retrieved_from_declaration_id IS NULL)),
    retrieved_from_declaration_value_kind_id TEXT GENERATED ALWAYS AS (CASE WHEN retrieved_from_declaration_id IS NOT NULL THEN 'asset' END) STORED,
    retrieved_from_declaration_storage_id public.value_storage GENERATED ALWAYS AS (CASE WHEN retrieved_from_declaration_id IS NOT NULL THEN 'asset'::public.value_storage END) STORED,
    CONSTRAINT value_declarations_retrieved_from_owner CHECK (retrieved_from_declaration_id IS NULL OR organization_id IS NOT NULL),
    CONSTRAINT value_declarations_retrieved_from_declaration_fkey
        FOREIGN KEY (owner_namespace_id, owner_id, retrieved_from_declaration_namespace_id, retrieved_from_declaration_id, retrieved_from_declaration_value_kind_id,
            retrieved_from_declaration_storage_id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id, organization_namespace_id, organization_id)
        DEFERRABLE INITIALLY DEFERRED,
    minimum_count INTEGER,
    maximum_count INTEGER,
    shortfall_fails BOOLEAN,
    CONSTRAINT value_declarations_number_columns CHECK (
        (value_kind_id = 'number' AND minimum_float IS NOT NULL AND maximum_float IS NOT NULL)
        OR (value_kind_id <> 'number' AND minimum_float IS NULL AND maximum_float IS NULL
            AND quantity_kind_id IS NULL AND unit IS NULL AND tolerance_percentage IS NULL AND default_float IS NULL)),
    CONSTRAINT value_declarations_float_bounds CHECK (minimum_float <= maximum_float),
    CONSTRAINT value_declarations_float_default CHECK (
        default_float > '-Infinity'::DOUBLE PRECISION AND default_float < 'Infinity'::DOUBLE PRECISION
        AND default_float >= minimum_float AND default_float <= maximum_float),
    CONSTRAINT value_declarations_integer_columns CHECK (
        (value_kind_id = 'integer' AND minimum_integer IS NOT NULL AND maximum_integer IS NOT NULL)
        OR (value_kind_id <> 'integer' AND minimum_integer IS NULL AND maximum_integer IS NULL AND default_integer IS NULL)),
    CONSTRAINT value_declarations_integer_bounds CHECK (minimum_integer <= maximum_integer),
    CONSTRAINT value_declarations_integer_default CHECK (default_integer >= minimum_integer AND default_integer <= maximum_integer),
    CONSTRAINT value_declarations_boolean_columns CHECK (value_kind_id = 'boolean' OR default_boolean IS NULL),
    CONSTRAINT value_declarations_maximum_length CHECK (maximum_length BETWEEN 1 AND 65536),
    CONSTRAINT value_declarations_text_columns CHECK (
        (storage_id = 'text' AND value_kind_id NOT IN ('choice', 'molecular_formula') AND maximum_length IS NOT NULL
            AND (value_kind_id <> 'json' OR default_text IS NULL))
        OR ((storage_id <> 'text' OR value_kind_id IN ('choice', 'molecular_formula')) AND maximum_length IS NULL AND default_text IS NULL)),
    CONSTRAINT value_declarations_text_default CHECK (length(default_text) <= maximum_length),
    CONSTRAINT value_declarations_instant_columns CHECK ((value_kind_id = 'instant') = (clock_checked IS NOT NULL)),
    CONSTRAINT value_declarations_model_columns CHECK (
        (table_name_id = 'catalog_function_parameters' AND asset_model_id IS NULL AND typing_declaration_id IS NULL)
        OR (table_name_id <> 'catalog_function_parameters' AND (
            (value_kind_id = 'asset' AND (asset_model_id IS NULL) <> (typing_declaration_id IS NULL))
            OR (value_kind_id IN ('asset_model', 'asset_collection') AND asset_model_id IS NOT NULL AND typing_declaration_id IS NULL)
            OR (value_kind_id NOT IN ('asset', 'asset_model', 'asset_collection') AND asset_model_id IS NULL AND typing_declaration_id IS NULL)))),
    CONSTRAINT value_declarations_role_columns CHECK (
        ((value_kind_id IN ('asset', 'asset_collection') AND table_name_id <> 'catalog_function_parameters') = (role_id IS NOT NULL))
        AND ((value_kind_id = 'asset' AND table_name_id <> 'catalog_function_parameters') = (requires_asset IS NOT NULL))),
    CONSTRAINT value_declarations_counts CHECK (
        (value_kind_id = 'asset_collection' AND minimum_count IS NOT NULL AND maximum_count IS NOT NULL
            AND shortfall_fails IS NOT NULL AND minimum_count >= 0 AND minimum_count <= maximum_count)
        OR (value_kind_id <> 'asset_collection' AND minimum_count IS NULL AND maximum_count IS NULL AND shortfall_fails IS NULL)),
    CONSTRAINT value_declarations_strict_bound CHECK (
        range_enforcement_id <> 'strict'
        OR minimum_float > '-Infinity'::DOUBLE PRECISION OR maximum_float < 'Infinity'::DOUBLE PRECISION),
    CONSTRAINT value_declarations_owner_presence CHECK (
        (table_name_id = 'catalog_function_parameters') = (organization_id IS NULL)),
    CONSTRAINT value_declarations_unit_ucum CHECK (ucum_is_strict(unit)),
    CONSTRAINT value_declarations_unit_kind CHECK (
        CASE WHEN ucum_is_strict(unit) THEN ucum_is_commensurable(unit, ucum_code) ELSE TRUE END),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, table_name_id),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, archived),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id, organization_namespace_id, organization_id),
    CONSTRAINT value_declarations_presence_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id,
        has_asset_model, has_role),
    CONSTRAINT value_declarations_model_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id,
        asset_model_namespace_id, asset_model_id),
    CONSTRAINT value_declarations_kind_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id),
    CONSTRAINT value_declarations_model_owner_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id,
        asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id),
    CONSTRAINT value_declarations_role_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, role_id),
    CONSTRAINT value_declarations_unit_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, unit_text),
    CONSTRAINT value_declarations_owned_unit_key UNIQUE (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, value_kind_id, unit_text),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, role_id),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, maximum_length),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, clock_checked)
);
COMMENT ON TABLE value_declarations IS 'What a value holds and the limits it keeps, declared by a model property, a template variable or a catalog function parameter.';
COMMENT ON COLUMN value_declarations.owner_namespace_id IS 'Namespace of `owner_id`.';
COMMENT ON COLUMN value_declarations.owner_id IS 'Resource or catalog function owning the declaration, the template of a template variable, the model of a model property and the function of a catalog function parameter.';
COMMENT ON COLUMN value_declarations.owner_kind IS 'Resource kind of the owner, fixed to `''ownable''` even for a catalog function parameter, whose owner is a catalog function.';
COMMENT ON COLUMN value_declarations.catalog_function_owner_namespace_id IS 'Namespace of `catalog_function_owner_id`.';
COMMENT ON COLUMN value_declarations.catalog_function_owner_id IS 'Owner of a catalog function parameter, `NULL` for a resource owner.';
COMMENT ON COLUMN value_declarations.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN value_declarations.id IS 'Identifier of the declaration, shared by its copies under each copy of its owner.';
COMMENT ON COLUMN value_declarations.has_asset_model IS 'Whether this declaration names an asset model.';
COMMENT ON COLUMN value_declarations.has_role IS 'Whether this declaration names a role.';
COMMENT ON COLUMN value_declarations.organization_namespace_id IS 'Namespace of `organization_id`, `NULL` exactly where the declaration has no owner.';
COMMENT ON COLUMN value_declarations.organization_id IS 'connetto organization owning the declaration, `NULL` for a catalog function parameter.';
COMMENT ON COLUMN value_declarations.archived IS 'Archive state copied from the owning resource, always false for a catalog function parameter.';
COMMENT ON COLUMN value_declarations.table_name_id IS 'Table holding the row that declares this value.';
COMMENT ON COLUMN value_declarations.value_kind_id IS 'Kind of the value.';
COMMENT ON COLUMN value_declarations.storage_id IS 'Storage of `value_kind_id`.';
COMMENT ON COLUMN value_declarations.nullable IS 'Whether the value may be absent.';
COMMENT ON COLUMN value_declarations.quantity_kind_id IS 'Kind of quantity a number measures.';
COMMENT ON COLUMN value_declarations.ucum_code IS 'UCUM code copied from the named quantity kind.';
COMMENT ON COLUMN value_declarations.unit IS 'UCUM code of the unit a number is entered and shown in. The number is stored in the coherent SI unit of this one.';
COMMENT ON COLUMN value_declarations.minimum_float IS 'Least number admitted, `-Infinity` without a lower bound.';
COMMENT ON COLUMN value_declarations.maximum_float IS 'Greatest number admitted, `Infinity` without an upper bound.';
COMMENT ON COLUMN value_declarations.tolerance_percentage IS 'Tolerance of a number, as a percentage of the value.';
COMMENT ON COLUMN value_declarations.range_enforcement_id IS 'Whether a number or an integer outside its bounds is refused or flagged.';
COMMENT ON COLUMN value_declarations.default_float IS 'Number proposed when none is given.';
COMMENT ON COLUMN value_declarations.minimum_integer IS 'Least integer admitted.';
COMMENT ON COLUMN value_declarations.maximum_integer IS 'Greatest integer admitted.';
COMMENT ON COLUMN value_declarations.default_integer IS 'Integer proposed when none is given.';
COMMENT ON COLUMN value_declarations.default_boolean IS 'Boolean proposed when none is given.';
COMMENT ON COLUMN value_declarations.maximum_length IS 'Greatest number of characters of a text.';
COMMENT ON COLUMN value_declarations.default_text IS 'Text proposed when none is given.';
COMMENT ON COLUMN value_declarations.clock_checked IS 'Whether an instant is compared with the clock of the server.';
COMMENT ON COLUMN value_declarations.asset_model_namespace_id IS 'Namespace of `asset_model_id`.';
COMMENT ON COLUMN value_declarations.asset_model_id IS 'Model an asset, a model or a collection of assets belongs to.';
COMMENT ON COLUMN value_declarations.asset_model_organization_namespace_id IS 'Namespace of `asset_model_organization_id`.';
COMMENT ON COLUMN value_declarations.asset_model_organization_id IS 'connetto organization owning the row named by `asset_model_id`.';
COMMENT ON COLUMN value_declarations.asset_model_archived IS 'Archive state of the row named by `asset_model_id`.';
COMMENT ON COLUMN value_declarations.typing_declaration_namespace_id IS 'Namespace of `typing_declaration_id`.';
COMMENT ON COLUMN value_declarations.typing_declaration_id IS 'Declaration of a model whose value is the model of this asset.';
COMMENT ON COLUMN value_declarations.typing_declaration_value_kind_id IS 'Kind of `typing_declaration_id`, `asset_model` where it is named.';
COMMENT ON COLUMN value_declarations.typing_declaration_storage_id IS 'Storage of `typing_declaration_id`, `asset_model` where it is named.';
COMMENT ON COLUMN value_declarations.role_id IS 'Role an asset or a collection of assets plays in its step.';
COMMENT ON COLUMN value_declarations.requires_asset IS 'Whether an asset must be named.';
COMMENT ON COLUMN value_declarations.placed_into_declaration_namespace_id IS 'Namespace of `placed_into_declaration_id`.';
COMMENT ON COLUMN value_declarations.placed_into_declaration_id IS 'Declaration of the asset this asset is placed into.';
COMMENT ON COLUMN value_declarations.placed_into_declaration_value_kind_id IS 'Kind of `placed_into_declaration_id`, `asset` where it is named.';
COMMENT ON COLUMN value_declarations.placed_into_declaration_storage_id IS 'Storage of `placed_into_declaration_id`, `asset` where it is named.';
COMMENT ON COLUMN value_declarations.retrieved_from_declaration_namespace_id IS 'Namespace of `retrieved_from_declaration_id`.';
COMMENT ON COLUMN value_declarations.retrieved_from_declaration_id IS 'Declaration of the asset this asset is retrieved from.';
COMMENT ON COLUMN value_declarations.retrieved_from_declaration_value_kind_id IS 'Kind of `retrieved_from_declaration_id`, `asset` where it is named.';
COMMENT ON COLUMN value_declarations.retrieved_from_declaration_storage_id IS 'Storage of `retrieved_from_declaration_id`, `asset` where it is named.';
COMMENT ON COLUMN value_declarations.minimum_count IS 'Fewest assets a collection holds.';
COMMENT ON COLUMN value_declarations.maximum_count IS 'Most assets a collection holds.';
COMMENT ON COLUMN value_declarations.shortfall_fails IS 'Whether a collection with fewer assets than `minimum_count` fails its step.';
-- Supports the foreign key check from `catalog_functions`.
CREATE INDEX ON value_declarations (catalog_function_owner_namespace_id, catalog_function_owner_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON value_declarations (table_name_id);
-- Supports the foreign key check from `value_kinds`.
CREATE INDEX ON value_declarations (value_kind_id, storage_id);
-- Supports the foreign key check from `quantity_kinds`.
CREATE INDEX ON value_declarations (quantity_kind_id);
-- Supports the foreign key check from `range_enforcements`.
CREATE INDEX ON value_declarations (range_enforcement_id);
-- Supports lookups by `asset_model_id` and the foreign key check from `asset_models`.
CREATE INDEX ON value_declarations (asset_model_namespace_id, asset_model_id);
-- Supports lookups by `typing_declaration_id` and its foreign key check.
CREATE INDEX ON value_declarations (owner_namespace_id, owner_id, typing_declaration_namespace_id, typing_declaration_id);
-- Supports the foreign key check from `slot_roles`.
CREATE INDEX ON value_declarations (role_id);
-- Supports lookups by `placed_into_declaration_id` and its foreign key check.
CREATE INDEX ON value_declarations (owner_namespace_id, owner_id, placed_into_declaration_namespace_id, placed_into_declaration_id);
-- Supports lookups by `retrieved_from_declaration_id` and its foreign key check.
CREATE INDEX ON value_declarations (owner_namespace_id, owner_id, retrieved_from_declaration_namespace_id, retrieved_from_declaration_id);
INSERT INTO table_names (id) VALUES ('value_declarations'), ('model_property_declarations'), ('catalog_function_parameters');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES
    ('value_declarations', 'value_declarations'),
    ('model_property_declarations', 'value_declarations'), ('model_property_declarations', 'model_property_declarations'),
    ('catalog_function_parameters', 'value_declarations'), ('catalog_function_parameters', 'catalog_function_parameters');

CREATE TABLE declaration_choices (
    resource_namespace_id UUID NOT NULL,
    resource_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (resource_namespace_id, resource_id, namespace_id, id),
    declaration_namespace_id UUID NOT NULL,
    declaration_id UUID NOT NULL,
    declaration_value_kind_id TEXT NOT NULL GENERATED ALWAYS AS ('choice') STORED,
    declaration_storage_id public.value_storage NOT NULL GENERATED ALWAYS AS ('text'::public.value_storage) STORED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT declaration_choices_declaration_fkey
        FOREIGN KEY (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id, declaration_value_kind_id, declaration_storage_id,
            organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, storage_id, organization_namespace_id, organization_id)
        ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT declaration_choices_declaration_owner_fkey
        FOREIGN KEY (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id, organization_namespace_id, organization_id, archived)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id, archived)
        ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    choice TEXT NOT NULL CHECK (choice <> '' AND length(choice) <= 255),
    position INTEGER NOT NULL,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT declaration_choices_declaration_choice_key
        UNIQUE (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id, choice, organization_namespace_id, organization_id),
    CONSTRAINT declaration_choices_declaration_position_key
        UNIQUE (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id, position, organization_namespace_id, organization_id)
);
COMMENT ON TABLE declaration_choices IS 'One choice a declaration of kind `choice` offers.';
COMMENT ON COLUMN declaration_choices.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN declaration_choices.id IS 'Identifier of the choice.';
COMMENT ON COLUMN declaration_choices.declaration_namespace_id IS 'Namespace of `declaration_id`.';
COMMENT ON COLUMN declaration_choices.declaration_id IS 'Declaration offering the choice.';
COMMENT ON COLUMN declaration_choices.declaration_value_kind_id IS 'Constant `choice`, the kind of `declaration_id`.';
COMMENT ON COLUMN declaration_choices.declaration_storage_id IS 'Constant `text`, the storage of `declaration_id`.';
COMMENT ON COLUMN declaration_choices.resource_namespace_id IS 'Namespace of `resource_id`.';
COMMENT ON COLUMN declaration_choices.resource_id IS 'Resource owning the declaration.';
COMMENT ON COLUMN declaration_choices.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN declaration_choices.organization_id IS 'connetto organization owning the declaration.';
COMMENT ON COLUMN declaration_choices.archived IS 'Archive state copied from `declaration_id`.';
COMMENT ON COLUMN declaration_choices.choice IS 'Text of the choice.';
COMMENT ON COLUMN declaration_choices.position IS 'Place of the choice among the choices of its declaration.';
COMMENT ON COLUMN declaration_choices.is_default IS 'Whether the choice is proposed when none is given.';
-- Holds at most one default choice per declaration.
CREATE UNIQUE INDEX declaration_choices_one_default
    ON declaration_choices (resource_namespace_id, resource_id, declaration_namespace_id, declaration_id, organization_namespace_id, organization_id) WHERE is_default;

CREATE TABLE model_property_declarations (
    model_namespace_id UUID NOT NULL,
    model_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (model_namespace_id, model_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('model_property_declarations'::public.table_kind) STORED,
    CONSTRAINT model_property_declarations_declaration_table_fkey FOREIGN KEY (model_namespace_id, model_id, namespace_id, id, table_name_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT model_property_declarations_declaration_archived_fkey FOREIGN KEY (model_namespace_id, model_id, namespace_id, id, archived)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (model_namespace_id, model_id, organization_namespace_id, organization_id)
        REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE CASCADE,
    CONSTRAINT model_property_declarations_declaration_owner_fkey
        FOREIGN KEY (model_namespace_id, model_id, namespace_id, id, organization_namespace_id, organization_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, organization_namespace_id, organization_id)
        ON UPDATE CASCADE ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    description TEXT CHECK (description <> '' AND length(description) <= 8192),
    applies_to_assets BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT model_property_declarations_model_name_key UNIQUE (model_namespace_id, model_id, name, organization_namespace_id, organization_id)
);
COMMENT ON TABLE model_property_declarations IS 'A property a model declares for itself or for its assets.';
COMMENT ON COLUMN model_property_declarations.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN model_property_declarations.id IS 'Identifier of the declaration this row specialises.';
COMMENT ON COLUMN model_property_declarations.table_name_id IS 'Constant `model_property_declarations`, the table of this row.';
COMMENT ON COLUMN model_property_declarations.model_namespace_id IS 'Namespace of `model_id`.';
COMMENT ON COLUMN model_property_declarations.model_id IS 'Model declaring the property, which owns the declaration.';
COMMENT ON COLUMN model_property_declarations.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN model_property_declarations.organization_id IS 'connetto organization owning the model.';
COMMENT ON COLUMN model_property_declarations.archived IS 'Archive state copied from the declaration this row specialises.';
COMMENT ON COLUMN model_property_declarations.name IS 'Name of the property.';
COMMENT ON COLUMN model_property_declarations.description IS 'What the property describes.';
COMMENT ON COLUMN model_property_declarations.applies_to_assets IS 'Whether each asset of the model holds its own value.';

-- Rejects a property whose name an ancestor of its model already declares.
CREATE FUNCTION require_uninherited_property_name() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_model_ancestors ancestor
        JOIN public.model_property_declarations property
          ON (property.model_namespace_id, property.model_id) =
             (ancestor.ancestor_model_namespace_id, ancestor.ancestor_model_id)
        WHERE (ancestor.descendant_model_namespace_id, ancestor.descendant_model_id) =
              (NEW.model_namespace_id, NEW.model_id)
          AND (ancestor.ancestor_model_namespace_id, ancestor.ancestor_model_id) <>
              (NEW.model_namespace_id, NEW.model_id)
          AND property.name = NEW.name
    ) THEN
        RAISE EXCEPTION 'property name is already inherited' USING ERRCODE = '23514';
    END IF;
    IF EXISTS (
        SELECT 1 FROM public.asset_model_ancestors descendant
        JOIN public.model_property_declarations property
          ON (property.model_namespace_id, property.model_id) =
             (descendant.descendant_model_namespace_id, descendant.descendant_model_id)
        WHERE (descendant.ancestor_model_namespace_id, descendant.ancestor_model_id) =
              (NEW.model_namespace_id, NEW.model_id)
          AND (descendant.descendant_model_namespace_id, descendant.descendant_model_id) <>
              (NEW.model_namespace_id, NEW.model_id)
          AND property.name = NEW.name
    ) THEN
        RAISE EXCEPTION 'property name is already declared below' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;
REVOKE EXECUTE ON FUNCTION require_uninherited_property_name() FROM PUBLIC;
-- Rejects a property that redeclares an inherited name.
CREATE TRIGGER model_property_declarations_inherited_name
    BEFORE INSERT OR UPDATE OF model_namespace_id, model_id, name ON model_property_declarations
    FOR EACH ROW EXECUTE FUNCTION require_uninherited_property_name();

CREATE TABLE catalog_function_parameters (
    owner_namespace_id UUID NOT NULL,
    owner_id UUID NOT NULL,
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (owner_namespace_id, owner_id, namespace_id, id),
    table_name_id public.table_kind NOT NULL GENERATED ALWAYS AS ('catalog_function_parameters'::public.table_kind) STORED,
    FOREIGN KEY (owner_namespace_id, owner_id, namespace_id, id, table_name_id)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, table_name_id) ON DELETE CASCADE,
    catalog_function_id TEXT NOT NULL,
    FOREIGN KEY (catalog_function_id, owner_namespace_id, owner_id) REFERENCES catalog_functions (id, owner_namespace_id, owner_id),
    position INTEGER NOT NULL,
    name TEXT NOT NULL CHECK (name <> '' AND length(name) <= 255),
    label TEXT NOT NULL CHECK (label <> '' AND length(label) <= 255),
    description TEXT NOT NULL CHECK (description <> '' AND length(description) <= 4096),
    names_property BOOLEAN NOT NULL DEFAULT FALSE,
    over_for_each BOOLEAN NOT NULL DEFAULT FALSE,
    value_kind_id TEXT NOT NULL,
    unit_text TEXT NOT NULL DEFAULT '',
    CONSTRAINT catalog_function_parameters_declaration_unit_fkey FOREIGN KEY (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, unit_text)
        REFERENCES value_declarations (owner_namespace_id, owner_id, namespace_id, id, value_kind_id, unit_text) ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    unit_rule_id TEXT REFERENCES unit_rules (id),
    CONSTRAINT catalog_function_parameters_unit_rule CHECK (
        (value_kind_id = 'number' AND unit_rule_id IS NOT NULL AND unit_rule_id <> 'product' AND (unit_rule_id = 'unit') = (unit_text <> ''))
        OR (value_kind_id <> 'number' AND unit_rule_id IS NULL)),
    unit_position INTEGER,
    unit_position_value_kind_id TEXT GENERATED ALWAYS AS (CASE WHEN unit_position IS NOT NULL THEN 'number' END) STORED,
    CONSTRAINT catalog_function_parameters_unit_position CHECK (
        (unit_position IS NOT NULL) = (unit_rule_id IS NOT NULL AND unit_rule_id = 'parameter')
        AND (unit_position IS NULL OR unit_position <> position)),
    ratio_scale BOOLEAN,
    CONSTRAINT catalog_function_parameters_ratio_scale CHECK ((value_kind_id = 'number') = (ratio_scale IS NOT NULL)),
    UNIQUE (catalog_function_id, position),
    CONSTRAINT catalog_function_parameters_position_kind_key UNIQUE (catalog_function_id, position, value_kind_id),
    UNIQUE (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position),
    CONSTRAINT catalog_function_parameters_unit_position_fkey FOREIGN KEY (catalog_function_id, unit_position, unit_position_value_kind_id)
        REFERENCES catalog_function_parameters (catalog_function_id, position, value_kind_id)
);
COMMENT ON TABLE catalog_function_parameters IS 'A parameter of a catalog function, keyed in the reserved namespace of catalog parameters.';
COMMENT ON COLUMN catalog_function_parameters.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN catalog_function_parameters.id IS 'Identifier of the declaration this row specialises.';
COMMENT ON COLUMN catalog_function_parameters.owner_namespace_id IS 'Namespace of `owner_id`.';
COMMENT ON COLUMN catalog_function_parameters.owner_id IS 'Identifier of `catalog_function_id` as the owner of its parameter declarations.';
COMMENT ON COLUMN catalog_function_parameters.table_name_id IS 'Constant `catalog_function_parameters`, the table of this row.';
COMMENT ON COLUMN catalog_function_parameters.catalog_function_id IS 'Function taking the parameter.';
COMMENT ON COLUMN catalog_function_parameters.position IS 'Place of the parameter among the parameters of its function.';
COMMENT ON COLUMN catalog_function_parameters.name IS 'Name of the parameter.';
COMMENT ON COLUMN catalog_function_parameters.label IS 'Label shown for the parameter.';
COMMENT ON COLUMN catalog_function_parameters.description IS 'What the parameter receives.';
COMMENT ON COLUMN catalog_function_parameters.names_property IS 'Whether the argument names a property.';
COMMENT ON COLUMN catalog_function_parameters.over_for_each IS 'Whether the function takes every value a `for each` produced.';
COMMENT ON COLUMN catalog_function_parameters.value_kind_id IS 'Kind of the declaration.';
COMMENT ON COLUMN catalog_function_parameters.unit_text IS 'Unit of the declaration, empty where it names none.';
COMMENT ON COLUMN catalog_function_parameters.unit_rule_id IS 'How the unit of a number argument is judged.';
COMMENT ON COLUMN catalog_function_parameters.unit_position IS 'Position of the number parameter whose unit this parameter follows, under the rule `parameter`.';
COMMENT ON COLUMN catalog_function_parameters.unit_position_value_kind_id IS 'Constant `number` where `unit_position` is present.';
COMMENT ON COLUMN catalog_function_parameters.ratio_scale IS 'Whether a number argument must be on a ratio scale.';
-- Supports the foreign key check from `unit_rules`.
CREATE INDEX ON catalog_function_parameters (unit_rule_id);
-- Supports the foreign key check of `unit_position`.
CREATE INDEX ON catalog_function_parameters (catalog_function_id, unit_position);

ALTER TABLE value_declarations ENABLE ROW LEVEL SECURITY;
ALTER TABLE value_declarations FORCE ROW LEVEL SECURITY;
ALTER TABLE declaration_choices ENABLE ROW LEVEL SECURITY;
ALTER TABLE declaration_choices FORCE ROW LEVEL SECURITY;
ALTER TABLE model_property_declarations ENABLE ROW LEVEL SECURITY;
ALTER TABLE model_property_declarations FORCE ROW LEVEL SECURITY;
ALTER TABLE catalog_function_parameters ENABLE ROW LEVEL SECURITY;
ALTER TABLE catalog_function_parameters FORCE ROW LEVEL SECURITY;
REVOKE ALL ON value_declarations, declaration_choices, model_property_declarations, catalog_function_parameters FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
-- The rows come after the last change to their tables, which PostgreSQL refuses while a check of a row waits for commit.
INSERT INTO value_declarations (owner_namespace_id, owner_id, namespace_id, id, table_name_id, value_kind_id, storage_id, unit, minimum_float, maximum_float) VALUES
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000001', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000002', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000021', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002101', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000021', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002102', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000022', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002201', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000022', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002202', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000023', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002301', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000023', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002302', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000024', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002401', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000024', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002402', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000025', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002501', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000025', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002502', 'catalog_function_parameters', 'asset_model', 'asset_model', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000026', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002601', 'catalog_function_parameters', 'number', 'float', 'm3', 0, 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000026', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002602', 'catalog_function_parameters', 'asset', 'asset', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000027', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002701', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000028', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002801', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000028', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002802', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000029', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002901', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity'),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000029', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002902', 'catalog_function_parameters', 'number', 'float', NULL, '-Infinity', 'Infinity');
INSERT INTO catalog_function_parameters (owner_namespace_id, owner_id, namespace_id, id, catalog_function_id, position, name, label, description, over_for_each, value_kind_id, unit_text, unit_rule_id, unit_position, ratio_scale) VALUES
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000001', 'at_least', 1, 'value', 'Value', 'The value compared with the bound.', FALSE, 'number', '', 'any', NULL, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000005', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000000002', 'at_least', 2, 'bound', 'Bound', 'The least admissible value.', FALSE, 'number', '', 'parameter', 1, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000021', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002101', 'at_most', 1, 'value', 'Value', 'The value compared with the bound.', FALSE, 'number', '', 'any', NULL, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000021', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002102', 'at_most', 2, 'bound', 'Bound', 'The greatest admissible value.', FALSE, 'number', '', 'parameter', 1, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000022', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002201', 'equals', 1, 'value', 'Value', 'The value compared with the bound.', FALSE, 'number', '', 'any', NULL, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000022', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002202', 'equals', 2, 'bound', 'Bound', 'The one admissible value.', FALSE, 'number', '', 'parameter', 1, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000023', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002301', 'same_asset', 1, 'asset', 'Asset', 'The asset compared.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000023', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002302', 'same_asset', 2, 'other', 'Other asset', 'The asset it must be.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000024', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002401', 'is_asset', 1, 'asset', 'Asset', 'The asset compared.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000024', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002402', 'is_asset', 2, 'given', 'Given asset', 'The asset it must be.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000025', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002501', 'descends_from', 1, 'asset', 'Asset', 'The asset whose model is judged.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000025', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002502', 'descends_from', 2, 'model', 'Model', 'The model it must descend from.', FALSE, 'asset_model', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000026', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002601', 'within_capacity', 1, 'volume', 'Volume', 'The volume placed.', FALSE, 'number', 'm3', 'unit', NULL, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000026', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002602', 'within_capacity', 2, 'destination', 'Destination', 'The asset that receives the volume.', FALSE, 'asset', '', NULL, NULL, NULL),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000027', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002701', 'mean_of', 1, 'number', 'Number', 'The number each run of the `for each` records.', TRUE, 'number', '', 'any', NULL, FALSE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000028', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002801', 'sum', 1, 'first', 'First number', 'The number the other is added to.', FALSE, 'number', '', 'any', NULL, TRUE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000028', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002802', 'sum', 2, 'second', 'Second number', 'The number added.', FALSE, 'number', '', 'parameter', 1, TRUE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000029', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002901', 'product', 1, 'first', 'First number', 'The number multiplied.', FALSE, 'number', '', 'any', NULL, TRUE),
    ('bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4f00000-0000-7000-8000-000000000029', 'bc3cf2e2-768c-4af9-bf86-65f23378a212', 'a4000000-0000-7000-8000-000000002902', 'product', 2, 'second', 'Second number', 'The number it is multiplied by.', FALSE, 'number', '', 'any', NULL, TRUE);

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, description, drawing_part, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id, archived, kind, parent_model_archived), UPDATE (name, description, drawing_part) ON asset_models TO authenticated, bot_installation, delegated;
ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_models FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_models_insert ON asset_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (parent_model_id IS NULL OR ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (parent_model_namespace_id, parent_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))));
CREATE POLICY asset_models_update ON asset_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY asset_models_archived_insert ON asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT parent_model_archived);
CREATE POLICY asset_models_archived_update ON asset_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY asset_models_blocked_select ON asset_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY asset_models_blocked_insert ON asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY asset_models_blocked_update ON asset_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

REVOKE ALL ON asset_model_drawings FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (drawing_namespace_id, drawing_id), DELETE ON asset_model_drawings TO authenticated, bot_installation, delegated;
ALTER TABLE asset_model_drawings ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_model_drawings FORCE ROW LEVEL SECURITY;
-- Whoever reads a model reads which drawings show it.
CREATE POLICY asset_model_drawings_select ON asset_model_drawings FOR SELECT TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model));
-- A writer names only a drawing it reads, which holds for a drawing the
-- model already names since readers of a model read its drawings.
CREATE POLICY asset_model_drawings_insert ON asset_model_drawings FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (asset_model_namespace_id, asset_model_id, organization_namespace_id, organization_id)
            IN (SELECT model.namespace_id, model.id, model.organization_namespace_id, model.organization_id FROM public.asset_models model)
        AND (drawing_namespace_id, drawing_id) IN (SELECT drawing.namespace_id, drawing.id FROM public.drawings drawing));
CREATE POLICY asset_model_drawings_update ON asset_model_drawings FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (drawing_namespace_id, drawing_id) IN (SELECT drawing.namespace_id, drawing.id FROM public.drawings drawing));
CREATE POLICY asset_model_drawings_delete ON asset_model_drawings FOR DELETE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (asset_model_namespace_id, asset_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY asset_model_drawings_archived_insert ON asset_model_drawings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT drawing_archived);
CREATE POLICY asset_model_drawings_archived_update ON asset_model_drawings AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY asset_model_drawings_archived_delete ON asset_model_drawings AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT archived);
CREATE POLICY asset_model_drawings_blocked_select ON asset_model_drawings AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY asset_model_drawings_blocked_insert ON asset_model_drawings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY asset_model_drawings_blocked_update ON asset_model_drawings AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY asset_model_drawings_blocked_delete ON asset_model_drawings AS RESTRICTIVE FOR DELETE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Clears the archive flag a view copied from its previous drawing.
CREATE FUNCTION reset_drawing_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.drawing_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_drawing_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_drawing_archived() FROM PUBLIC;
-- Lets a view that names another drawing start from that drawing's state.
CREATE TRIGGER asset_model_drawings_archive_reset BEFORE UPDATE OF drawing_namespace_id, drawing_id ON asset_model_drawings
    FOR EACH ROW WHEN (OLD.drawing_namespace_id IS DISTINCT FROM NEW.drawing_namespace_id OR OLD.drawing_id IS DISTINCT FROM NEW.drawing_id) EXECUTE FUNCTION reset_drawing_archived();

-- A model is nearer than another when it descends from it, since the ancestors of a model form one line.
CREATE VIEW asset_model_views WITH (security_invoker = true) AS
SELECT line.descendant_model_namespace_id AS asset_model_namespace_id, line.descendant_model_id AS asset_model_id,
    drawn.view_id, drawn.drawing_namespace_id, drawn.drawing_id,
    (SELECT parted.drawing_part
     FROM public.asset_model_ancestors part_line
     JOIN public.asset_models parted ON (parted.namespace_id, parted.id) = (part_line.ancestor_model_namespace_id, part_line.ancestor_model_id)
     WHERE (part_line.descendant_model_namespace_id, part_line.descendant_model_id) = (line.descendant_model_namespace_id, line.descendant_model_id)
       AND parted.drawing_part IS NOT NULL
       AND NOT EXISTS (
           SELECT 1 FROM public.asset_model_ancestors nearer_line
           JOIN public.asset_models nearer ON (nearer.namespace_id, nearer.id) = (nearer_line.ancestor_model_namespace_id, nearer_line.ancestor_model_id)
           JOIN public.asset_model_ancestors below ON (below.descendant_model_namespace_id, below.descendant_model_id) = (nearer.namespace_id, nearer.id)
           WHERE (nearer_line.descendant_model_namespace_id, nearer_line.descendant_model_id) = (line.descendant_model_namespace_id, line.descendant_model_id)
             AND nearer.drawing_part IS NOT NULL
             AND (below.ancestor_model_namespace_id, below.ancestor_model_id) = (parted.namespace_id, parted.id)
             AND (nearer.namespace_id, nearer.id) <> (parted.namespace_id, parted.id))) AS drawing_part
FROM public.asset_model_ancestors line
JOIN public.asset_model_drawings drawn ON (drawn.asset_model_namespace_id, drawn.asset_model_id) = (line.ancestor_model_namespace_id, line.ancestor_model_id)
WHERE NOT EXISTS (
    SELECT 1 FROM public.asset_model_ancestors nearer_line
    JOIN public.asset_model_drawings nearer ON (nearer.asset_model_namespace_id, nearer.asset_model_id) = (nearer_line.ancestor_model_namespace_id, nearer_line.ancestor_model_id)
    JOIN public.asset_model_ancestors below ON (below.descendant_model_namespace_id, below.descendant_model_id) = (nearer.asset_model_namespace_id, nearer.asset_model_id)
    WHERE (nearer_line.descendant_model_namespace_id, nearer_line.descendant_model_id) = (line.descendant_model_namespace_id, line.descendant_model_id)
      AND (below.ancestor_model_namespace_id, below.ancestor_model_id) = (drawn.asset_model_namespace_id, drawn.asset_model_id)
      AND (nearer.asset_model_namespace_id, nearer.asset_model_id) <> (drawn.asset_model_namespace_id, drawn.asset_model_id));
COMMENT ON VIEW asset_model_views IS 'The drawing showing each asset model in each of its views, all taken from the nearest model up the parent chain that has drawings, with the part of them the nearest model setting one names. A model without drawn ancestors has no row.';
REVOKE ALL ON asset_model_views FROM PUBLIC;
GRANT SELECT ON asset_model_views TO authenticated, bot_installation, delegated;

-- Lists the drawings showing the models the caller reads. Its body runs
-- with the caller's rights, and the `SET` clause keeps the planner from
-- inlining it, so the policies of `drawings` reach `asset_model_drawings`
-- without the rewriter expanding the policies of `asset_model_drawings` into
-- the ones of `drawings` that its own `WITH CHECK` reads.
CREATE FUNCTION named_drawings() RETURNS TABLE (namespace_id UUID, id UUID)
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
    SELECT shown.drawing_namespace_id, shown.drawing_id FROM public.asset_model_drawings shown
$$;
ALTER FUNCTION named_drawings() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION named_drawings() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION named_drawings() TO authenticated, bot_installation, delegated;

REVOKE ALL ON drawings FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (name, description, svg) ON drawings TO authenticated, bot_installation, delegated;
ALTER TABLE drawings ENABLE ROW LEVEL SECURITY;
ALTER TABLE drawings FORCE ROW LEVEL SECURITY;
-- Readers of the drawing's project read it, and so do readers of a model
-- naming it, which reach every ancestor of the models they read.
CREATE POLICY drawings_select ON drawings FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (namespace_id, id) IN (SELECT * FROM public.named_drawings()));
CREATE POLICY drawings_insert ON drawings FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY drawings_update ON drawings FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY drawings_archived_insert ON drawings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY drawings_archived_update ON drawings AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY drawings_blocked_select ON drawings AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY drawings_blocked_insert ON drawings AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY drawings_blocked_update ON drawings AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

REVOKE ALL ON drawing_poses FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON drawing_poses TO authenticated, bot_installation, delegated;
-- The service finds the digests it stored without reading the poses.
GRANT SELECT (organization_namespace_id, organization_id, inputs_digest), INSERT ON drawing_poses TO pose_service;
ALTER TABLE drawing_poses ENABLE ROW LEVEL SECURITY;
ALTER TABLE drawing_poses FORCE ROW LEVEL SECURITY;
CREATE POLICY drawing_poses_select ON drawing_poses FOR SELECT TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.member_organizations()));
CREATE POLICY drawing_poses_blocked_select ON drawing_poses AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY drawing_poses_service_select ON drawing_poses FOR SELECT TO pose_service USING (true);
CREATE POLICY drawing_poses_service_insert ON drawing_poses FOR INSERT TO pose_service WITH CHECK (true);

REVOKE ALL ON drawing_pose_requests FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON drawing_pose_requests TO authenticated, bot_installation, delegated;
GRANT SELECT, DELETE ON drawing_pose_requests TO pose_service;
ALTER TABLE drawing_pose_requests ENABLE ROW LEVEL SECURITY;
ALTER TABLE drawing_pose_requests FORCE ROW LEVEL SECURITY;
CREATE POLICY drawing_pose_requests_select ON drawing_pose_requests FOR SELECT TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.member_organizations()));
-- The service reads the drawings of the named models for whoever asks, so a
-- request names only models its writer reads.
CREATE POLICY drawing_pose_requests_insert ON drawing_pose_requests FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND (organization_namespace_id, organization_id) IN (SELECT organization.namespace_id, organization.id FROM public.organizations organization)
        AND (organization_namespace_id, organization_id) IN (SELECT * FROM authz.member_organizations())
        AND (organization_namespace_id, organization_id) IN (SELECT * FROM authz.organizations_reaching('writer'::authz.role))
        AND (ball_model_namespace_id, ball_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (centrifuge_model_namespace_id, centrifuge_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (dispenser_model_namespace_id, dispenser_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (mill_model_namespace_id, mill_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (rack_model_namespace_id, rack_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (sample_model_namespace_id, sample_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (solvent_model_namespace_id, solvent_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model)
        AND (vial_model_namespace_id, vial_model_id) IN (SELECT model.namespace_id, model.id FROM public.asset_models model));
CREATE POLICY drawing_pose_requests_blocked_select ON drawing_pose_requests AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY drawing_pose_requests_blocked_insert ON drawing_pose_requests AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY drawing_pose_requests_service_select ON drawing_pose_requests FOR SELECT TO pose_service USING (true);
CREATE POLICY drawing_pose_requests_service_delete ON drawing_pose_requests FOR DELETE TO pose_service USING (true);

-- Lists every view of the eight models a request names, under the key each
-- model fills in the lab scenes. The service reads drawings through it alone.
CREATE FUNCTION pose_request_drawings(request_namespace_id UUID, request_id UUID)
RETURNS TABLE (cast_key TEXT, view_id TEXT, drawing_part TEXT, drawing_namespace_id UUID, drawing_id UUID, svg TEXT)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    SELECT filled.cast_key, shown.view_id, shown.drawing_part, drawing.namespace_id, drawing.id, drawing.svg
    FROM public.drawing_pose_requests request
    CROSS JOIN LATERAL (VALUES
        ('balls', request.ball_model_namespace_id, request.ball_model_id),
        ('centrifuge', request.centrifuge_model_namespace_id, request.centrifuge_model_id),
        ('dispenser', request.dispenser_model_namespace_id, request.dispenser_model_id),
        ('mill', request.mill_model_namespace_id, request.mill_model_id),
        ('rack', request.rack_model_namespace_id, request.rack_model_id),
        ('sample', request.sample_model_namespace_id, request.sample_model_id),
        ('solvent', request.solvent_model_namespace_id, request.solvent_model_id),
        ('vial', request.vial_model_namespace_id, request.vial_model_id)
    ) AS filled (cast_key, model_namespace_id, model_id)
    JOIN public.asset_model_views shown ON (shown.asset_model_namespace_id, shown.asset_model_id) = (filled.model_namespace_id, filled.model_id)
    JOIN public.drawings drawing ON (drawing.namespace_id, drawing.id) = (shown.drawing_namespace_id, shown.drawing_id)
    WHERE (request.namespace_id, request.id) = (request_namespace_id, request_id)
$$;
GRANT SELECT ON drawing_pose_requests, asset_model_views, asset_model_drawings, drawings TO aps_writer;
ALTER FUNCTION pose_request_drawings(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION pose_request_drawings(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION pose_request_drawings(UUID, UUID) TO pose_service;

GRANT SELECT ON asset_model_ancestors TO authenticated, bot_installation, delegated;
ALTER TABLE asset_model_ancestors ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_model_ancestors FORCE ROW LEVEL SECURITY;
CREATE POLICY asset_model_ancestors_blocked_select ON asset_model_ancestors AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON physical_asset_models TO authenticated, bot_installation, delegated;
ALTER TABLE physical_asset_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE physical_asset_models FORCE ROW LEVEL SECURITY;
CREATE POLICY physical_asset_models_select ON physical_asset_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY physical_asset_models_insert ON physical_asset_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY physical_asset_models_archived_insert ON physical_asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY physical_asset_models_blocked_select ON physical_asset_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY physical_asset_models_blocked_insert ON physical_asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (mime_type) ON digital_asset_models TO authenticated, bot_installation, delegated;
ALTER TABLE digital_asset_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE digital_asset_models FORCE ROW LEVEL SECURITY;
CREATE POLICY digital_asset_models_select ON digital_asset_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY digital_asset_models_insert ON digital_asset_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY digital_asset_models_update ON digital_asset_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY digital_asset_models_archived_insert ON digital_asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY digital_asset_models_archived_update ON digital_asset_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY digital_asset_models_blocked_select ON digital_asset_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY digital_asset_models_blocked_insert ON digital_asset_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY digital_asset_models_blocked_update ON digital_asset_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (name, description) ON assets TO authenticated, bot_installation, delegated;
ALTER TABLE assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE assets FORCE ROW LEVEL SECURITY;
CREATE POLICY assets_select ON assets FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY assets_insert ON assets FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((model_organization_namespace_id, model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (model_namespace_id, model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY assets_update ON assets FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY assets_archived_insert ON assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT model_archived);
CREATE POLICY assets_archived_update ON assets AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY assets_blocked_select ON assets AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY assets_blocked_insert ON assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY assets_blocked_update ON assets AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON physical_assets TO authenticated, bot_installation, delegated;
ALTER TABLE physical_assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE physical_assets FORCE ROW LEVEL SECURITY;
CREATE POLICY physical_assets_select ON physical_assets FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY physical_assets_insert ON physical_assets FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((physical_asset_model_organization_namespace_id, physical_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (physical_asset_model_namespace_id, physical_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY physical_assets_archived_insert ON physical_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY physical_assets_blocked_select ON physical_assets AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY physical_assets_blocked_insert ON physical_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON digital_assets TO authenticated, bot_installation, delegated;
ALTER TABLE digital_assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE digital_assets FORCE ROW LEVEL SECURITY;
CREATE POLICY digital_assets_select ON digital_assets FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY digital_assets_insert ON digital_assets FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (digital_asset_model_namespace_id, digital_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (namespace_id, id, file_id) IN (SELECT attachment.resource_namespace_id, attachment.resource_id, attachment.file_id FROM public.connetto_file_attachments attachment));
CREATE POLICY digital_assets_archived_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY digital_assets_blocked_select ON digital_assets AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY digital_assets_blocked_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER asset_models_audit AFTER INSERT OR DELETE ON asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `asset_models` row in connetto's `audit_events`.
CREATE TRIGGER asset_models_update_audit AFTER UPDATE ON asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `asset_model_drawings` row in connetto's `audit_events`.
CREATE TRIGGER asset_model_drawings_audit AFTER INSERT OR DELETE ON asset_model_drawings
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `asset_model_drawings` row in connetto's `audit_events`.
CREATE TRIGGER asset_model_drawings_update_audit AFTER UPDATE ON asset_model_drawings
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted drawing in connetto's `audit_events`.
CREATE TRIGGER drawings_audit AFTER INSERT OR DELETE ON drawings
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed drawing in connetto's `audit_events`.
CREATE TRIGGER drawings_update_audit AFTER UPDATE ON drawings
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `asset_model_ancestors` row in connetto's `audit_events`.
CREATE TRIGGER asset_model_ancestors_audit AFTER INSERT OR DELETE ON asset_model_ancestors
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `asset_model_ancestors` row in connetto's `audit_events`.
CREATE TRIGGER asset_model_ancestors_update_audit AFTER UPDATE ON asset_model_ancestors
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `physical_asset_models` row in connetto's `audit_events`.
CREATE TRIGGER physical_asset_models_audit AFTER INSERT OR DELETE ON physical_asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `physical_asset_models` row in connetto's `audit_events`.
CREATE TRIGGER physical_asset_models_update_audit AFTER UPDATE ON physical_asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `digital_asset_models` row in connetto's `audit_events`.
CREATE TRIGGER digital_asset_models_audit AFTER INSERT OR DELETE ON digital_asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `digital_asset_models` row in connetto's `audit_events`.
CREATE TRIGGER digital_asset_models_update_audit AFTER UPDATE ON digital_asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `assets` row in connetto's `audit_events`.
CREATE TRIGGER assets_audit AFTER INSERT OR DELETE ON assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `assets` row in connetto's `audit_events`.
CREATE TRIGGER assets_update_audit AFTER UPDATE ON assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `physical_assets` row in connetto's `audit_events`.
CREATE TRIGGER physical_assets_audit AFTER INSERT OR DELETE ON physical_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `physical_assets` row in connetto's `audit_events`.
CREATE TRIGGER physical_assets_update_audit AFTER UPDATE ON physical_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `digital_assets` row in connetto's `audit_events`.
CREATE TRIGGER digital_assets_audit AFTER INSERT OR DELETE ON digital_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `digital_assets` row in connetto's `audit_events`.
CREATE TRIGGER digital_assets_update_audit AFTER UPDATE ON digital_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
