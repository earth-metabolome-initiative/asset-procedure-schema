-- Migration: Shared Assets / Containers
-- Purpose: Containers for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- container_models
--                   +-- weighed_container_models
--                   +-- volumetric_container_models
--               +-- container_sealer_models
--       +-- container_compatibility_rules
--       +-- assets
--           +-- physical_assets
--               +-- containers
--                   +-- volumetric_containers
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE container_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE container_models IS 'Catalog of reusable container models for physical container assets.';
COMMENT ON COLUMN container_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN container_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN container_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN container_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN container_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('container_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'container_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'container_models', 'container_models';
-- Rejects a `container_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER container_models_path AFTER INSERT ON container_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `container_models` row its table requires.
CREATE FUNCTION require_container_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'container_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.container_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'container_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_container_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_container_models_row() FROM PUBLIC;
REVOKE ALL ON container_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON container_models TO aps_writer;
-- Requires the `container_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER container_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'container_models')
    EXECUTE FUNCTION require_container_models_row();
-- Keeps a model from losing its `container_models` row.
CREATE CONSTRAINT TRIGGER container_models_kept AFTER DELETE ON container_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_container_models_row();

CREATE TABLE container_compatibility_rules (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    table_name_id public.table_kind NOT NULL REFERENCES table_names (id) CHECK (table_name_id = 'container_compatibility_rules'::public.table_kind),
    container_model_namespace_id UUID NOT NULL,
    container_model_id UUID NOT NULL,
    FOREIGN KEY (container_model_namespace_id, container_model_id, organization_namespace_id, organization_id) REFERENCES container_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    contained_asset_model_namespace_id UUID NOT NULL,
    contained_asset_model_id UUID NOT NULL,
    contained_asset_model_organization_namespace_id UUID NOT NULL,
    contained_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    quantity SMALLINT NOT NULL DEFAULT 1 CHECK (quantity > 0),
    in_use BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (container_model_namespace_id, container_model_id, project_namespace_id, project_id, contained_asset_model_namespace_id, contained_asset_model_id, organization_namespace_id, organization_id),
    CHECK (
    (container_model_namespace_id, container_model_id) <> (contained_asset_model_namespace_id, contained_asset_model_id)
    ),
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    -- Moving a container model moves its rules in the same transaction.
    FOREIGN KEY (container_model_namespace_id, container_model_id, project_namespace_id, project_id, organization_namespace_id, organization_id) REFERENCES asset_models (namespace_id, id, project_namespace_id, project_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    contained_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (container_model_namespace_id, container_model_id, container_model_archived) REFERENCES container_models (namespace_id, id, archived) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_archived, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE container_compatibility_rules IS 'Rule set that defines which physical asset models can be contained by a specific container model and in what quantity.';
COMMENT ON COLUMN container_compatibility_rules.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN container_compatibility_rules.id IS 'Stable rule identifier inherited from its `resources` row of kind `''ownable''`.';
COMMENT ON COLUMN container_compatibility_rules.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN container_compatibility_rules.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN container_compatibility_rules.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN container_compatibility_rules.project_id IS 'Project containing this ownable, the container model''s project.';
COMMENT ON COLUMN container_compatibility_rules.table_name_id IS 'Concrete APS table holding this row.';
COMMENT ON COLUMN container_compatibility_rules.container_model_namespace_id IS 'Namespace of `container_model_id`.';
COMMENT ON COLUMN container_compatibility_rules.container_model_id IS 'Container model that receives contained assets.';
COMMENT ON COLUMN container_compatibility_rules.contained_asset_model_namespace_id IS 'Namespace of `contained_asset_model_id`.';
COMMENT ON COLUMN container_compatibility_rules.contained_asset_model_id IS 'Physical asset model allowed inside the container model.';
COMMENT ON COLUMN container_compatibility_rules.contained_asset_model_organization_namespace_id IS 'Namespace of `contained_asset_model_organization_id`.';
COMMENT ON COLUMN container_compatibility_rules.contained_asset_model_organization_id IS 'connetto organization owning the row named by `contained_asset_model_id`.';
COMMENT ON COLUMN container_compatibility_rules.quantity IS 'Maximum allowed count of `contained_asset_model_id` in the container.';
COMMENT ON COLUMN container_compatibility_rules.in_use IS 'Whether a template slot or a placement relies on the rule, which then keeps its quantity and stays.';
COMMENT ON COLUMN container_compatibility_rules.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN container_compatibility_rules.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN container_compatibility_rules.container_model_archived IS 'Archive state of the row named by `container_model_id`.';
COMMENT ON COLUMN container_compatibility_rules.contained_asset_model_archived IS 'Archive state of the row named by `contained_asset_model_id`.';
-- Supports lookups by `contained_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON container_compatibility_rules (contained_asset_model_namespace_id, contained_asset_model_id);
-- Supports lookups by `table_name_id` and the foreign key check from `table_names`.
CREATE INDEX ON container_compatibility_rules (table_name_id);
-- Supports lookups by `organization_id` and `container_model_id`, and the foreign key check from `resources`.
CREATE INDEX ON container_compatibility_rules (organization_namespace_id, organization_id, container_model_namespace_id, container_model_id);
INSERT INTO table_names (id) VALUES ('container_compatibility_rules');

-- Refuses changing or deleting a definition something already relies on.
CREATE FUNCTION refuse_frozen_definition() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    RAISE EXCEPTION 'definition % is used, so it is frozen', OLD.id USING ERRCODE = 'check_violation';
END;
$$;
ALTER FUNCTION refuse_frozen_definition() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION refuse_frozen_definition() FROM PUBLIC;
-- Refuses deleting a compatibility rule something relies on.
CREATE TRIGGER container_compatibility_rules_frozen BEFORE DELETE ON container_compatibility_rules
    FOR EACH ROW WHEN (OLD.in_use) EXECUTE FUNCTION refuse_frozen_definition();
-- Refuses changing a compatibility rule something relies on.
CREATE TRIGGER container_compatibility_rules_frozen_update BEFORE UPDATE OF namespace_id, id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, quantity, in_use ON container_compatibility_rules
    FOR EACH ROW WHEN (OLD.in_use AND (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.table_name_id IS DISTINCT FROM NEW.table_name_id
        OR OLD.container_model_namespace_id IS DISTINCT FROM NEW.container_model_namespace_id OR OLD.container_model_id IS DISTINCT FROM NEW.container_model_id
        OR OLD.contained_asset_model_namespace_id IS DISTINCT FROM NEW.contained_asset_model_namespace_id OR OLD.contained_asset_model_id IS DISTINCT FROM NEW.contained_asset_model_id
        OR OLD.quantity IS DISTINCT FROM NEW.quantity
        OR OLD.in_use IS DISTINCT FROM NEW.in_use)) EXECUTE FUNCTION refuse_frozen_definition();

CREATE TABLE weighed_container_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES container_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    mass_kg DOUBLE PRECISION NOT NULL CHECK (mass_kg > 0.0 AND mass_kg < 'Infinity'::double precision),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE weighed_container_models IS 'Specialization of container models with known empty mass.';
COMMENT ON COLUMN weighed_container_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighed_container_models.id IS 'Stable model identifier inherited from `container_models`.';
COMMENT ON COLUMN weighed_container_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighed_container_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN weighed_container_models.mass_kg IS 'Empty container mass.';
COMMENT ON COLUMN weighed_container_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('weighed_container_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighed_container_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('container_models')
    UNION SELECT 'weighed_container_models', 'weighed_container_models';
-- Rejects a `weighed_container_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER weighed_container_models_path AFTER INSERT ON weighed_container_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `weighed_container_models` row its table requires.
CREATE FUNCTION require_weighed_container_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighed_container_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighed_container_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighed_container_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighed_container_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighed_container_models_row() FROM PUBLIC;
REVOKE ALL ON weighed_container_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON weighed_container_models TO aps_writer;
-- Requires the `weighed_container_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER weighed_container_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighed_container_models')
    EXECUTE FUNCTION require_weighed_container_models_row();
-- Keeps a model from losing its `weighed_container_models` row.
CREATE CONSTRAINT TRIGGER weighed_container_models_kept AFTER DELETE ON weighed_container_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighed_container_models_row();

CREATE TABLE volumetric_container_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES container_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    volume_l DOUBLE PRECISION NOT NULL CHECK (volume_l > 0.0 AND volume_l < 'Infinity'::double precision),
    in_use BOOLEAN NOT NULL DEFAULT FALSE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE volumetric_container_models IS 'Specialization of container models with known maximum volume.';
COMMENT ON COLUMN volumetric_container_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN volumetric_container_models.id IS 'Stable model identifier inherited from `container_models`.';
COMMENT ON COLUMN volumetric_container_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN volumetric_container_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN volumetric_container_models.volume_l IS 'Maximum internal volume.';
COMMENT ON COLUMN volumetric_container_models.in_use IS 'Whether a transfer template or a run relies on the volume, which then stays as it is.';
COMMENT ON COLUMN volumetric_container_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('volumetric_container_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'volumetric_container_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('container_models')
    UNION SELECT 'volumetric_container_models', 'volumetric_container_models';
-- Rejects a `volumetric_container_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER volumetric_container_models_path AFTER INSERT ON volumetric_container_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();
-- Refuses deleting a volumetric container model something relies on.
CREATE TRIGGER volumetric_container_models_frozen BEFORE DELETE ON volumetric_container_models
    FOR EACH ROW WHEN (OLD.in_use) EXECUTE FUNCTION refuse_frozen_definition();
-- Refuses changing a volumetric container model something relies on.
CREATE TRIGGER volumetric_container_models_frozen_update BEFORE UPDATE OF namespace_id, id, volume_l, in_use ON volumetric_container_models
    FOR EACH ROW WHEN (OLD.in_use AND (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.volume_l IS DISTINCT FROM NEW.volume_l
        OR OLD.in_use IS DISTINCT FROM NEW.in_use)) EXECUTE FUNCTION refuse_frozen_definition();

-- Rejects at commit a model without the `volumetric_container_models` row its table requires.
CREATE FUNCTION require_volumetric_container_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'volumetric_container_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.volumetric_container_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'volumetric_container_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_volumetric_container_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_volumetric_container_models_row() FROM PUBLIC;
REVOKE ALL ON volumetric_container_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON volumetric_container_models TO aps_writer;
-- Requires the `volumetric_container_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER volumetric_container_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'volumetric_container_models')
    EXECUTE FUNCTION require_volumetric_container_models_row();
-- Keeps a model from losing its `volumetric_container_models` row.
CREATE CONSTRAINT TRIGGER volumetric_container_models_kept AFTER DELETE ON volumetric_container_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_volumetric_container_models_row();

CREATE TABLE weighed_volumetric_container_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES weighed_container_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES volumetric_container_models (namespace_id, id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE weighed_volumetric_container_models IS 'Container models with both empty mass and maximum volume.';
COMMENT ON COLUMN weighed_volumetric_container_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighed_volumetric_container_models.id IS 'Model shared by the weighed and volumetric subtypes.';
COMMENT ON COLUMN weighed_volumetric_container_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighed_volumetric_container_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN weighed_volumetric_container_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('weighed_volumetric_container_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighed_volumetric_container_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('weighed_container_models', 'volumetric_container_models')
    UNION SELECT 'weighed_volumetric_container_models', 'weighed_volumetric_container_models';
-- Rejects a `weighed_volumetric_container_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER weighed_volumetric_container_models_path AFTER INSERT ON weighed_volumetric_container_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `weighed_volumetric_container_models` row its table requires.
CREATE FUNCTION require_weighed_volumetric_container_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighed_volumetric_container_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighed_volumetric_container_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighed_volumetric_container_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighed_volumetric_container_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighed_volumetric_container_models_row() FROM PUBLIC;
REVOKE ALL ON weighed_volumetric_container_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON weighed_volumetric_container_models TO aps_writer;
-- Requires the `weighed_volumetric_container_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER weighed_volumetric_container_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighed_volumetric_container_models')
    EXECUTE FUNCTION require_weighed_volumetric_container_models_row();
-- Keeps a model from losing its `weighed_volumetric_container_models` row.
CREATE CONSTRAINT TRIGGER weighed_volumetric_container_models_kept AFTER DELETE ON weighed_volumetric_container_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighed_volumetric_container_models_row();

CREATE TABLE containers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    container_model_namespace_id UUID NOT NULL,
    container_model_id UUID NOT NULL,
    container_model_organization_namespace_id UUID NOT NULL,
    container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id) REFERENCES container_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, container_model_namespace_id, container_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (container_model_namespace_id, container_model_id, container_model_archived, container_model_organization_namespace_id, container_model_organization_id) REFERENCES container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE containers IS 'Physical containers tracked in inventory and execution contexts.';
COMMENT ON COLUMN containers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN containers.id IS 'Stable asset identifier inherited from `physical_assets`.';
COMMENT ON COLUMN containers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN containers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN containers.container_model_namespace_id IS 'Namespace of `container_model_id`.';
COMMENT ON COLUMN containers.container_model_id IS 'Container model instantiated by this physical container.';
COMMENT ON COLUMN containers.container_model_organization_namespace_id IS 'Namespace of `container_model_organization_id`.';
COMMENT ON COLUMN containers.container_model_organization_id IS 'connetto organization owning the row named by `container_model_id`.';
COMMENT ON COLUMN containers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN containers.container_model_archived IS 'Archive state of the row named by `container_model_id`.';
-- Supports lookups by `container_model_id` and the foreign key check from `container_models`.
CREATE INDEX ON containers (container_model_namespace_id, container_model_id);
INSERT INTO table_names (id) VALUES ('containers');
UPDATE table_names SET instance_table_name_id = 'containers'
    WHERE id = 'container_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'containers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'containers', 'containers';
-- Rejects a `containers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER containers_path AFTER INSERT ON containers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `containers` row its table requires.
CREATE FUNCTION require_containers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'containers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.containers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'containers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_containers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_containers_row() FROM PUBLIC;
REVOKE ALL ON containers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON containers TO aps_writer;
-- Requires the `containers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER containers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'containers')
    EXECUTE FUNCTION require_containers_row();
-- Keeps a asset from losing its `containers` row.
CREATE CONSTRAINT TRIGGER containers_kept AFTER DELETE ON containers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_containers_row();

CREATE TABLE volumetric_containers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES containers (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    volumetric_container_model_namespace_id UUID NOT NULL,
    volumetric_container_model_id UUID NOT NULL,
    volumetric_container_model_organization_namespace_id UUID NOT NULL,
    volumetric_container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (volumetric_container_model_namespace_id, volumetric_container_model_id, volumetric_container_model_organization_namespace_id, volumetric_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, volumetric_container_model_namespace_id, volumetric_container_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    volumetric_container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (volumetric_container_model_namespace_id, volumetric_container_model_id, volumetric_container_model_archived, volumetric_container_model_organization_namespace_id, volumetric_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE volumetric_containers IS 'Physical containers whose model explicitly carries volumetric metadata.';
COMMENT ON COLUMN volumetric_containers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN volumetric_containers.id IS 'Stable asset identifier inherited from `containers`.';
COMMENT ON COLUMN volumetric_containers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN volumetric_containers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN volumetric_containers.volumetric_container_model_namespace_id IS 'Namespace of `volumetric_container_model_id`.';
COMMENT ON COLUMN volumetric_containers.volumetric_container_model_id IS 'Volumetric model instantiated by this container.';
COMMENT ON COLUMN volumetric_containers.volumetric_container_model_organization_namespace_id IS 'Namespace of `volumetric_container_model_organization_id`.';
COMMENT ON COLUMN volumetric_containers.volumetric_container_model_organization_id IS 'connetto organization owning the row named by `volumetric_container_model_id`.';
COMMENT ON COLUMN volumetric_containers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN volumetric_containers.volumetric_container_model_archived IS 'Archive state of the row named by `volumetric_container_model_id`.';
-- Supports lookups by `volumetric_container_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON volumetric_containers (volumetric_container_model_namespace_id, volumetric_container_model_id);
INSERT INTO table_names (id) VALUES ('volumetric_containers');
UPDATE table_names SET instance_table_name_id = 'volumetric_containers'
    WHERE id = 'volumetric_container_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'volumetric_containers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('containers')
    UNION SELECT 'volumetric_containers', 'volumetric_containers';
-- Rejects a `volumetric_containers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER volumetric_containers_path AFTER INSERT ON volumetric_containers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `volumetric_containers` row its table requires.
CREATE FUNCTION require_volumetric_containers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'volumetric_containers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.volumetric_containers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'volumetric_containers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_volumetric_containers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_volumetric_containers_row() FROM PUBLIC;
REVOKE ALL ON volumetric_containers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON volumetric_containers TO aps_writer;
-- Requires the `volumetric_containers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER volumetric_containers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'volumetric_containers')
    EXECUTE FUNCTION require_volumetric_containers_row();
-- Keeps a asset from losing its `volumetric_containers` row.
CREATE CONSTRAINT TRIGGER volumetric_containers_kept AFTER DELETE ON volumetric_containers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_volumetric_containers_row();

CREATE TABLE container_sealer_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE container_sealer_models IS 'Catalog of models whose primary role is sealing container openings.';
COMMENT ON COLUMN container_sealer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN container_sealer_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN container_sealer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN container_sealer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN container_sealer_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('container_sealer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'container_sealer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'container_sealer_models', 'container_sealer_models';
-- Rejects a `container_sealer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER container_sealer_models_path AFTER INSERT ON container_sealer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `container_sealer_models` row its table requires.
CREATE FUNCTION require_container_sealer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'container_sealer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.container_sealer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'container_sealer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_container_sealer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_container_sealer_models_row() FROM PUBLIC;
REVOKE ALL ON container_sealer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON container_sealer_models TO aps_writer;
-- Requires the `container_sealer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER container_sealer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'container_sealer_models')
    EXECUTE FUNCTION require_container_sealer_models_row();
-- Keeps a model from losing its `container_sealer_models` row.
CREATE CONSTRAINT TRIGGER container_sealer_models_kept AFTER DELETE ON container_sealer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_container_sealer_models_row();

GRANT SELECT, INSERT ON container_models TO authenticated, bot_installation, delegated;
ALTER TABLE container_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE container_models FORCE ROW LEVEL SECURITY;
CREATE POLICY container_models_select ON container_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_models_insert ON container_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY container_models_archived_insert ON container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY container_models_blocked_select ON container_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_models_blocked_insert ON container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

REVOKE ALL ON container_compatibility_rules FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, quantity), UPDATE (quantity)
    ON container_compatibility_rules TO authenticated, bot_installation, delegated;
ALTER TABLE container_compatibility_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE container_compatibility_rules FORCE ROW LEVEL SECURITY;
CREATE POLICY container_compatibility_rules_select ON container_compatibility_rules FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR (container_model_namespace_id, container_model_id) IN (SELECT * FROM public.readable_models()));
CREATE POLICY container_compatibility_rules_insert ON container_compatibility_rules FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (container_model_namespace_id, container_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (contained_asset_model_namespace_id, contained_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_compatibility_rules_update ON container_compatibility_rules FOR UPDATE TO authenticated, bot_installation, delegated
    USING ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR ((namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))
            AND (container_model_namespace_id, container_model_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY container_compatibility_rules_archived_insert ON container_compatibility_rules AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT container_model_archived AND NOT contained_asset_model_archived);
CREATE POLICY container_compatibility_rules_archived_update ON container_compatibility_rules AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY container_compatibility_rules_blocked_select ON container_compatibility_rules AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_compatibility_rules_blocked_insert ON container_compatibility_rules AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_compatibility_rules_blocked_update ON container_compatibility_rules AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (mass_kg) ON weighed_container_models TO authenticated, bot_installation, delegated;
ALTER TABLE weighed_container_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighed_container_models FORCE ROW LEVEL SECURITY;
CREATE POLICY weighed_container_models_select ON weighed_container_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighed_container_models_insert ON weighed_container_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY weighed_container_models_update ON weighed_container_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY weighed_container_models_archived_insert ON weighed_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY weighed_container_models_archived_update ON weighed_container_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY weighed_container_models_blocked_select ON weighed_container_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighed_container_models_blocked_insert ON weighed_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighed_container_models_blocked_update ON weighed_container_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, volume_l), UPDATE (volume_l) ON volumetric_container_models TO authenticated, bot_installation, delegated;
ALTER TABLE volumetric_container_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE volumetric_container_models FORCE ROW LEVEL SECURITY;
CREATE POLICY volumetric_container_models_select ON volumetric_container_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY volumetric_container_models_insert ON volumetric_container_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY volumetric_container_models_update ON volumetric_container_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY volumetric_container_models_archived_insert ON volumetric_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY volumetric_container_models_archived_update ON volumetric_container_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY volumetric_container_models_blocked_select ON volumetric_container_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY volumetric_container_models_blocked_insert ON volumetric_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY volumetric_container_models_blocked_update ON volumetric_container_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON containers TO authenticated, bot_installation, delegated;
ALTER TABLE containers ENABLE ROW LEVEL SECURITY;
ALTER TABLE containers FORCE ROW LEVEL SECURITY;
CREATE POLICY containers_select ON containers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY containers_insert ON containers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((container_model_organization_namespace_id, container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (container_model_namespace_id, container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY containers_archived_insert ON containers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT container_model_archived);
CREATE POLICY containers_blocked_select ON containers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY containers_blocked_insert ON containers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON volumetric_containers TO authenticated, bot_installation, delegated;
ALTER TABLE volumetric_containers ENABLE ROW LEVEL SECURITY;
ALTER TABLE volumetric_containers FORCE ROW LEVEL SECURITY;
CREATE POLICY volumetric_containers_select ON volumetric_containers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY volumetric_containers_insert ON volumetric_containers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((volumetric_container_model_organization_namespace_id, volumetric_container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (volumetric_container_model_namespace_id, volumetric_container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY volumetric_containers_archived_insert ON volumetric_containers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT volumetric_container_model_archived);
CREATE POLICY volumetric_containers_blocked_select ON volumetric_containers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY volumetric_containers_blocked_insert ON volumetric_containers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON container_sealer_models TO authenticated, bot_installation, delegated;
ALTER TABLE container_sealer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE container_sealer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY container_sealer_models_select ON container_sealer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_sealer_models_insert ON container_sealer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY container_sealer_models_archived_insert ON container_sealer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY container_sealer_models_blocked_select ON container_sealer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_sealer_models_blocked_insert ON container_sealer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON weighed_volumetric_container_models TO authenticated, bot_installation, delegated;
ALTER TABLE weighed_volumetric_container_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighed_volumetric_container_models FORCE ROW LEVEL SECURITY;
CREATE POLICY weighed_volumetric_container_models_select ON weighed_volumetric_container_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighed_volumetric_container_models_insert ON weighed_volumetric_container_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY weighed_volumetric_container_models_archived_insert ON weighed_volumetric_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY weighed_volumetric_container_models_blocked_select ON weighed_volumetric_container_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighed_volumetric_container_models_blocked_insert ON weighed_volumetric_container_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER container_models_audit AFTER INSERT OR DELETE ON container_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `container_models` row in connetto's `audit_events`.
CREATE TRIGGER container_models_update_audit AFTER UPDATE ON container_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `container_compatibility_rules` row in connetto's `audit_events`.
CREATE TRIGGER container_compatibility_rules_audit AFTER INSERT OR DELETE ON container_compatibility_rules
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `container_compatibility_rules` row in connetto's `audit_events`.
CREATE TRIGGER container_compatibility_rules_update_audit AFTER UPDATE ON container_compatibility_rules
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `weighed_container_models` row in connetto's `audit_events`.
CREATE TRIGGER weighed_container_models_audit AFTER INSERT OR DELETE ON weighed_container_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighed_container_models` row in connetto's `audit_events`.
CREATE TRIGGER weighed_container_models_update_audit AFTER UPDATE ON weighed_container_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `volumetric_container_models` row in connetto's `audit_events`.
CREATE TRIGGER volumetric_container_models_audit AFTER INSERT OR DELETE ON volumetric_container_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `volumetric_container_models` row in connetto's `audit_events`.
CREATE TRIGGER volumetric_container_models_update_audit AFTER UPDATE ON volumetric_container_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `weighed_volumetric_container_models` row in connetto's `audit_events`.
CREATE TRIGGER weighed_volumetric_container_models_audit AFTER INSERT OR DELETE ON weighed_volumetric_container_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighed_volumetric_container_models` row in connetto's `audit_events`.
CREATE TRIGGER weighed_volumetric_container_models_update_audit AFTER UPDATE ON weighed_volumetric_container_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `containers` row in connetto's `audit_events`.
CREATE TRIGGER containers_audit AFTER INSERT OR DELETE ON containers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `containers` row in connetto's `audit_events`.
CREATE TRIGGER containers_update_audit AFTER UPDATE ON containers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `volumetric_containers` row in connetto's `audit_events`.
CREATE TRIGGER volumetric_containers_audit AFTER INSERT OR DELETE ON volumetric_containers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `volumetric_containers` row in connetto's `audit_events`.
CREATE TRIGGER volumetric_containers_update_audit AFTER UPDATE ON volumetric_containers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `container_sealer_models` row in connetto's `audit_events`.
CREATE TRIGGER container_sealer_models_audit AFTER INSERT OR DELETE ON container_sealer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `container_sealer_models` row in connetto's `audit_events`.
CREATE TRIGGER container_sealer_models_update_audit AFTER UPDATE ON container_sealer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
