-- Migration: Shared Assets / Devices / Cameras
-- Purpose: Cameras for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- camera_models
--                   +-- commercial_camera_models
--               +-- commercial_product_lots
--                   +-- commercial_camera_lots
--       +-- assets
--           +-- physical_assets
--               +-- cameras
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE camera_models (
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
COMMENT ON TABLE camera_models IS 'Catalog of camera model definitions.';
COMMENT ON COLUMN camera_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN camera_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN camera_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN camera_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN camera_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('camera_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'camera_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'camera_models', 'camera_models';
-- Rejects a `camera_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER camera_models_path AFTER INSERT ON camera_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `camera_models` row its table requires.
CREATE FUNCTION require_camera_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'camera_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.camera_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'camera_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_camera_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_camera_models_row() FROM PUBLIC;
REVOKE ALL ON camera_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON camera_models TO aps_writer;
-- Requires the `camera_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER camera_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'camera_models')
    EXECUTE FUNCTION require_camera_models_row();
-- Keeps a model from losing its `camera_models` row.
CREATE CONSTRAINT TRIGGER camera_models_kept AFTER DELETE ON camera_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_camera_models_row();

CREATE TABLE commercial_camera_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES camera_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    camera_model_namespace_id UUID NOT NULL,
    camera_model_id UUID NOT NULL,
    camera_model_organization_namespace_id UUID NOT NULL,
    camera_model_organization_id UUID NOT NULL,
    FOREIGN KEY (camera_model_namespace_id, camera_model_id, camera_model_organization_namespace_id, camera_model_organization_id) REFERENCES camera_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, camera_model_namespace_id, camera_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    camera_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (camera_model_namespace_id, camera_model_id, camera_model_archived, camera_model_organization_namespace_id, camera_model_organization_id) REFERENCES camera_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_camera_models IS 'Catalog of commercial camera models.';
COMMENT ON COLUMN commercial_camera_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_camera_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_camera_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_camera_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_camera_models.camera_model_namespace_id IS 'Namespace of `camera_model_id`.';
COMMENT ON COLUMN commercial_camera_models.camera_model_id IS 'Base camera model represented by this commercial model.';
COMMENT ON COLUMN commercial_camera_models.camera_model_organization_namespace_id IS 'Namespace of `camera_model_organization_id`.';
COMMENT ON COLUMN commercial_camera_models.camera_model_organization_id IS 'connetto organization owning the row named by `camera_model_id`.';
COMMENT ON COLUMN commercial_camera_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_camera_models.camera_model_archived IS 'Archive state of the row named by `camera_model_id`.';
-- Supports lookups by `camera_model_id` and the foreign key check from `camera_models`.
CREATE INDEX ON commercial_camera_models (camera_model_namespace_id, camera_model_id);
INSERT INTO table_names (id) VALUES ('commercial_camera_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_camera_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('camera_models', 'commercial_products')
    UNION SELECT 'commercial_camera_models', 'commercial_camera_models';
-- Rejects a `commercial_camera_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_camera_models_path AFTER INSERT ON commercial_camera_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_camera_models` row its table requires.
CREATE FUNCTION require_commercial_camera_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_camera_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_camera_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_camera_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_camera_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_camera_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_camera_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_camera_models TO aps_writer;
-- Requires the `commercial_camera_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_camera_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_camera_models')
    EXECUTE FUNCTION require_commercial_camera_models_row();
-- Keeps a model from losing its `commercial_camera_models` row.
CREATE CONSTRAINT TRIGGER commercial_camera_models_kept AFTER DELETE ON commercial_camera_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_camera_models_row();

CREATE TABLE commercial_camera_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES camera_models (namespace_id, id) ON DELETE CASCADE,
    commercial_camera_model_namespace_id UUID NOT NULL,
    commercial_camera_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_camera_model_namespace_id, commercial_camera_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_camera_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_camera_model_namespace_id, commercial_camera_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_camera_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_camera_model_namespace_id, commercial_camera_model_id, commercial_camera_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_camera_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_camera_lots IS 'Catalog of lot-specific commercial camera models.';
COMMENT ON COLUMN commercial_camera_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_camera_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_camera_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_camera_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_camera_lots.commercial_camera_model_namespace_id IS 'Namespace of `commercial_camera_model_id`.';
COMMENT ON COLUMN commercial_camera_lots.commercial_camera_model_id IS 'Commercial camera model from which this lot derives.';
COMMENT ON COLUMN commercial_camera_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_camera_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_camera_model_id`.';
COMMENT ON COLUMN commercial_camera_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_camera_lots.commercial_camera_model_archived IS 'Archive state of the row named by `commercial_camera_model_id`.';
-- Supports lookups by `commercial_camera_model_id` and the foreign key check from `commercial_camera_models`.
CREATE INDEX ON commercial_camera_lots (commercial_camera_model_namespace_id, commercial_camera_model_id);
INSERT INTO table_names (id) VALUES ('commercial_camera_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_camera_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'camera_models')
    UNION SELECT 'commercial_camera_lots', 'commercial_camera_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_camera_lots', 'commercial_camera_models');
-- Rejects a `commercial_camera_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_camera_lots_path AFTER INSERT ON commercial_camera_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_camera_lots` row its table requires.
CREATE FUNCTION require_commercial_camera_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_camera_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_camera_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_camera_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_camera_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_camera_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_camera_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_camera_lots TO aps_writer;
-- Requires the `commercial_camera_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_camera_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_camera_lots')
    EXECUTE FUNCTION require_commercial_camera_lots_row();
-- Keeps a model from losing its `commercial_camera_lots` row.
CREATE CONSTRAINT TRIGGER commercial_camera_lots_kept AFTER DELETE ON commercial_camera_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_camera_lots_row();

CREATE TABLE cameras (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_camera_lot_namespace_id UUID NOT NULL,
    commercial_camera_lot_id UUID NOT NULL,
    commercial_camera_lot_organization_namespace_id UUID NOT NULL,
    commercial_camera_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_camera_lot_namespace_id, commercial_camera_lot_id, commercial_camera_lot_organization_namespace_id, commercial_camera_lot_organization_id) REFERENCES commercial_camera_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_camera_lot_namespace_id, commercial_camera_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_camera_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_camera_lot_namespace_id, commercial_camera_lot_id, commercial_camera_lot_archived, commercial_camera_lot_organization_namespace_id, commercial_camera_lot_organization_id) REFERENCES commercial_camera_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE cameras IS 'Physical cameras tracked in APS inventory.';
COMMENT ON COLUMN cameras.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN cameras.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN cameras.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN cameras.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN cameras.commercial_camera_lot_namespace_id IS 'Namespace of `commercial_camera_lot_id`.';
COMMENT ON COLUMN cameras.commercial_camera_lot_id IS 'Commercial lot model instantiated by this physical asset.';
COMMENT ON COLUMN cameras.commercial_camera_lot_organization_namespace_id IS 'Namespace of `commercial_camera_lot_organization_id`.';
COMMENT ON COLUMN cameras.commercial_camera_lot_organization_id IS 'connetto organization owning the row named by `commercial_camera_lot_id`.';
COMMENT ON COLUMN cameras.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN cameras.commercial_camera_lot_archived IS 'Archive state of the row named by `commercial_camera_lot_id`.';
-- Supports lookups by `commercial_camera_lot_id` and the foreign key check from `commercial_camera_lots`.
CREATE INDEX ON cameras (commercial_camera_lot_namespace_id, commercial_camera_lot_id);
INSERT INTO table_names (id) VALUES ('cameras');
UPDATE table_names SET instance_table_name_id = 'cameras'
    WHERE id = 'commercial_camera_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'cameras'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'cameras', 'cameras';
-- Rejects a `cameras` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER cameras_path AFTER INSERT ON cameras
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `cameras` row its table requires.
CREATE FUNCTION require_cameras_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'cameras'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.cameras subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'cameras'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_cameras_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_cameras_row() FROM PUBLIC;
REVOKE ALL ON cameras FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON cameras TO aps_writer;
-- Requires the `cameras` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER cameras_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'cameras')
    EXECUTE FUNCTION require_cameras_row();
-- Keeps a asset from losing its `cameras` row.
CREATE CONSTRAINT TRIGGER cameras_kept AFTER DELETE ON cameras
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_cameras_row();

GRANT SELECT, INSERT ON camera_models TO authenticated, bot_installation, delegated;
ALTER TABLE camera_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE camera_models FORCE ROW LEVEL SECURITY;
CREATE POLICY camera_models_select ON camera_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY camera_models_insert ON camera_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY camera_models_archived_insert ON camera_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY camera_models_blocked_select ON camera_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY camera_models_blocked_insert ON camera_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_camera_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_camera_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_camera_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_camera_models_select ON commercial_camera_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_camera_models_insert ON commercial_camera_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((camera_model_organization_namespace_id, camera_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (camera_model_namespace_id, camera_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_camera_models_archived_insert ON commercial_camera_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT camera_model_archived);
CREATE POLICY commercial_camera_models_blocked_select ON commercial_camera_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_camera_models_blocked_insert ON commercial_camera_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_camera_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_camera_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_camera_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_camera_lots_select ON commercial_camera_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_camera_lots_insert ON commercial_camera_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_camera_model_namespace_id, commercial_camera_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_camera_lots_archived_insert ON commercial_camera_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_camera_model_archived);
CREATE POLICY commercial_camera_lots_blocked_select ON commercial_camera_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_camera_lots_blocked_insert ON commercial_camera_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON cameras TO authenticated, bot_installation, delegated;
ALTER TABLE cameras ENABLE ROW LEVEL SECURITY;
ALTER TABLE cameras FORCE ROW LEVEL SECURITY;
CREATE POLICY cameras_select ON cameras FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY cameras_insert ON cameras FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_camera_lot_organization_namespace_id, commercial_camera_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_camera_lot_namespace_id, commercial_camera_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY cameras_archived_insert ON cameras AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_camera_lot_archived);
CREATE POLICY cameras_blocked_select ON cameras AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY cameras_blocked_insert ON cameras AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER camera_models_audit AFTER INSERT OR DELETE ON camera_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `camera_models` row in connetto's `audit_events`.
CREATE TRIGGER camera_models_update_audit AFTER UPDATE ON camera_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_camera_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_camera_models_audit AFTER INSERT OR DELETE ON commercial_camera_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_camera_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_camera_models_update_audit AFTER UPDATE ON commercial_camera_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_camera_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_camera_lots_audit AFTER INSERT OR DELETE ON commercial_camera_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_camera_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_camera_lots_update_audit AFTER UPDATE ON commercial_camera_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `cameras` row in connetto's `audit_events`.
CREATE TRIGGER cameras_audit AFTER INSERT OR DELETE ON cameras
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `cameras` row in connetto's `audit_events`.
CREATE TRIGGER cameras_update_audit AFTER UPDATE ON cameras
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
