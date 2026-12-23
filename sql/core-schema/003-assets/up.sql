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
COMMENT ON COLUMN asset_models.parent_model_namespace_id IS 'Namespace of `parent_model_id`.';
COMMENT ON COLUMN asset_models.parent_model_id IS 'More general model this one specialises. Immutable, so the rows of `asset_model_ancestors` never go stale.';
COMMENT ON COLUMN asset_models.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN asset_models.parent_model_organization_id IS 'connetto organization owning the row named by `parent_model_id`.';
COMMENT ON COLUMN asset_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN asset_models.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN asset_models.parent_model_archived IS 'Archive state of the row named by `parent_model_id`.';
CREATE INDEX ON asset_models (parent_model_namespace_id, parent_model_id);
CREATE INDEX ON asset_models (table_name_id);
INSERT INTO table_names (id) VALUES ('asset_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id) VALUES ('asset_models', 'asset_models');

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
CREATE INDEX ON asset_model_ancestors (ancestor_model_namespace_id, ancestor_model_id);
CREATE INDEX ON asset_model_ancestors (parent_model_namespace_id, parent_model_id, ancestor_model_namespace_id, ancestor_model_id);
INSERT INTO table_names (id) VALUES ('asset_model_ancestors');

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
COMMENT ON COLUMN physical_asset_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN physical_asset_models.id IS 'Identifier of the asset model this row specialises.';
COMMENT ON COLUMN physical_asset_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN physical_asset_models.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN physical_asset_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('physical_asset_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'physical_asset_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'asset_models'
    UNION SELECT 'physical_asset_models', 'physical_asset_models';
CREATE TRIGGER physical_asset_models_path AFTER INSERT ON physical_asset_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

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
REVOKE ALL ON physical_asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON physical_asset_models TO aps_writer;
CREATE CONSTRAINT TRIGGER physical_asset_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'physical_asset_models')
    EXECUTE FUNCTION require_physical_asset_models_row();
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
CREATE TRIGGER digital_asset_models_path AFTER INSERT ON digital_asset_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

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
REVOKE ALL ON digital_asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON digital_asset_models TO aps_writer;
CREATE CONSTRAINT TRIGGER digital_asset_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'digital_asset_models')
    EXECUTE FUNCTION require_digital_asset_models_row();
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
CREATE INDEX ON assets (model_namespace_id, model_id);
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
REVOKE ALL ON asset_model_ancestors FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
REVOKE ALL ON asset_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service;
GRANT SELECT ON asset_models, asset_model_ancestors TO aps_writer;
GRANT INSERT ON asset_model_ancestors TO aps_writer;
REVOKE ALL ON assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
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
COMMENT ON COLUMN physical_assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN physical_assets.id IS 'Identifier of the asset this row specialises.';
COMMENT ON COLUMN physical_assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN physical_assets.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN physical_assets.physical_asset_model_namespace_id IS 'Namespace of `physical_asset_model_id`.';
COMMENT ON COLUMN physical_assets.physical_asset_model_id IS 'Model of the asset, which must be a physical asset model.';
COMMENT ON COLUMN physical_assets.physical_asset_model_organization_namespace_id IS 'Namespace of `physical_asset_model_organization_id`.';
COMMENT ON COLUMN physical_assets.physical_asset_model_organization_id IS 'connetto organization owning the row named by `physical_asset_model_id`.';
COMMENT ON COLUMN physical_assets.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON physical_assets (physical_asset_model_namespace_id, physical_asset_model_id);
INSERT INTO table_names (id) VALUES ('physical_assets');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'physical_assets'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'assets'
    UNION SELECT 'physical_assets', 'physical_assets';
UPDATE table_names SET instance_table_name_id = 'physical_assets' WHERE id = 'physical_asset_models';
CREATE TRIGGER physical_assets_path AFTER INSERT ON physical_assets
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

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
REVOKE ALL ON physical_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON physical_assets TO aps_writer;
CREATE CONSTRAINT TRIGGER physical_assets_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'physical_assets')
    EXECUTE FUNCTION require_physical_assets_row();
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
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON COLUMN digital_assets.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN digital_assets.id IS 'Identifier of the asset this row specialises.';
COMMENT ON COLUMN digital_assets.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN digital_assets.organization_id IS 'connetto organization owning the row.';
COMMENT ON COLUMN digital_assets.digital_asset_model_namespace_id IS 'Namespace of `digital_asset_model_id`.';
COMMENT ON COLUMN digital_assets.digital_asset_model_id IS 'Model of the asset, which must be a digital asset model.';
COMMENT ON COLUMN digital_assets.digital_asset_model_organization_namespace_id IS 'Namespace of `digital_asset_model_organization_id`.';
COMMENT ON COLUMN digital_assets.digital_asset_model_organization_id IS 'connetto organization owning the row named by `digital_asset_model_id`.';
COMMENT ON COLUMN digital_assets.archived IS 'Archive state inherited from this resource.';
CREATE INDEX ON digital_assets (digital_asset_model_namespace_id, digital_asset_model_id);
INSERT INTO table_names (id) VALUES ('digital_assets');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'digital_assets'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'assets'
    UNION SELECT 'digital_assets', 'digital_assets';
UPDATE table_names SET instance_table_name_id = 'digital_assets' WHERE id = 'digital_asset_models';
CREATE TRIGGER digital_assets_path AFTER INSERT ON digital_assets
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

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
REVOKE ALL ON digital_assets FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer;
GRANT SELECT ON digital_assets TO aps_writer;
CREATE CONSTRAINT TRIGGER digital_assets_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'digital_assets')
    EXECUTE FUNCTION require_digital_assets_row();
CREATE CONSTRAINT TRIGGER digital_assets_kept AFTER DELETE ON digital_assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_digital_assets_row();

GRANT SELECT, INSERT, UPDATE (name, description) ON asset_models TO authenticated, bot_installation, delegated;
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
            OR (digital_asset_model_namespace_id, digital_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY digital_assets_archived_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY digital_assets_blocked_select ON digital_assets AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY digital_assets_blocked_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER asset_models_audit AFTER INSERT OR DELETE ON asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER asset_models_update_audit AFTER UPDATE ON asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER asset_model_ancestors_audit AFTER INSERT OR DELETE ON asset_model_ancestors
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER asset_model_ancestors_update_audit AFTER UPDATE ON asset_model_ancestors
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER physical_asset_models_audit AFTER INSERT OR DELETE ON physical_asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER physical_asset_models_update_audit AFTER UPDATE ON physical_asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER digital_asset_models_audit AFTER INSERT OR DELETE ON digital_asset_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER digital_asset_models_update_audit AFTER UPDATE ON digital_asset_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER assets_audit AFTER INSERT OR DELETE ON assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER assets_update_audit AFTER UPDATE ON assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER physical_assets_audit AFTER INSERT OR DELETE ON physical_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER physical_assets_update_audit AFTER UPDATE ON physical_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER digital_assets_audit AFTER INSERT OR DELETE ON digital_assets
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
CREATE TRIGGER digital_assets_update_audit AFTER UPDATE ON digital_assets
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
