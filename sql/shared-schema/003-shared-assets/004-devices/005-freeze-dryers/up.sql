-- Migration: Shared Assets / Devices / Freeze Dryers
-- Purpose: Freeze Dryers for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- freeze_dryer_models
--                   +-- commercial_freeze_dryer_models
--               +-- commercial_product_lots
--                   +-- commercial_freeze_dryer_lots
--       +-- assets
--           +-- physical_assets
--               +-- freeze_dryers
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE freeze_dryer_models (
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
COMMENT ON TABLE freeze_dryer_models IS 'Catalog of freeze dryer model definitions.';
COMMENT ON COLUMN freeze_dryer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freeze_dryer_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN freeze_dryer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freeze_dryer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN freeze_dryer_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('freeze_dryer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freeze_dryer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'freeze_dryer_models', 'freeze_dryer_models';
-- Rejects a `freeze_dryer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER freeze_dryer_models_path AFTER INSERT ON freeze_dryer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `freeze_dryer_models` row its table requires.
CREATE FUNCTION require_freeze_dryer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freeze_dryer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freeze_dryer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freeze_dryer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freeze_dryer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freeze_dryer_models_row() FROM PUBLIC;
REVOKE ALL ON freeze_dryer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON freeze_dryer_models TO aps_writer;
-- Requires the `freeze_dryer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER freeze_dryer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freeze_dryer_models')
    EXECUTE FUNCTION require_freeze_dryer_models_row();
-- Keeps a model from losing its `freeze_dryer_models` row.
CREATE CONSTRAINT TRIGGER freeze_dryer_models_kept AFTER DELETE ON freeze_dryer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freeze_dryer_models_row();

CREATE TABLE commercial_freeze_dryer_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES freeze_dryer_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    freeze_dryer_model_namespace_id UUID NOT NULL,
    freeze_dryer_model_id UUID NOT NULL,
    freeze_dryer_model_organization_namespace_id UUID NOT NULL,
    freeze_dryer_model_organization_id UUID NOT NULL,
    FOREIGN KEY (freeze_dryer_model_namespace_id, freeze_dryer_model_id, freeze_dryer_model_organization_namespace_id, freeze_dryer_model_organization_id) REFERENCES freeze_dryer_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, freeze_dryer_model_namespace_id, freeze_dryer_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    freeze_dryer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (freeze_dryer_model_namespace_id, freeze_dryer_model_id, freeze_dryer_model_archived, freeze_dryer_model_organization_namespace_id, freeze_dryer_model_organization_id) REFERENCES freeze_dryer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_freeze_dryer_models IS 'Catalog of commercial freeze dryer models.';
COMMENT ON COLUMN commercial_freeze_dryer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_freeze_dryer_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_freeze_dryer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_freeze_dryer_models.freeze_dryer_model_namespace_id IS 'Namespace of `freeze_dryer_model_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_models.freeze_dryer_model_id IS 'Base freeze dryer model represented by this commercial model.';
COMMENT ON COLUMN commercial_freeze_dryer_models.freeze_dryer_model_organization_namespace_id IS 'Namespace of `freeze_dryer_model_organization_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_models.freeze_dryer_model_organization_id IS 'connetto organization owning the row named by `freeze_dryer_model_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_freeze_dryer_models.freeze_dryer_model_archived IS 'Archive state of the row named by `freeze_dryer_model_id`.';
-- Supports lookups by `freeze_dryer_model_id` and the foreign key check from `freeze_dryer_models`.
CREATE INDEX ON commercial_freeze_dryer_models (freeze_dryer_model_namespace_id, freeze_dryer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_freeze_dryer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_freeze_dryer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('freeze_dryer_models', 'commercial_products')
    UNION SELECT 'commercial_freeze_dryer_models', 'commercial_freeze_dryer_models';
-- Rejects a `commercial_freeze_dryer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_freeze_dryer_models_path AFTER INSERT ON commercial_freeze_dryer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_freeze_dryer_models` row its table requires.
CREATE FUNCTION require_commercial_freeze_dryer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_freeze_dryer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_freeze_dryer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_freeze_dryer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_freeze_dryer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_freeze_dryer_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_freeze_dryer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_freeze_dryer_models TO aps_writer;
-- Requires the `commercial_freeze_dryer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_freeze_dryer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_freeze_dryer_models')
    EXECUTE FUNCTION require_commercial_freeze_dryer_models_row();
-- Keeps a model from losing its `commercial_freeze_dryer_models` row.
CREATE CONSTRAINT TRIGGER commercial_freeze_dryer_models_kept AFTER DELETE ON commercial_freeze_dryer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_freeze_dryer_models_row();

CREATE TABLE commercial_freeze_dryer_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES freeze_dryer_models (namespace_id, id) ON DELETE CASCADE,
    commercial_freeze_dryer_model_namespace_id UUID NOT NULL,
    commercial_freeze_dryer_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_freeze_dryer_model_namespace_id, commercial_freeze_dryer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_freeze_dryer_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_freeze_dryer_model_namespace_id, commercial_freeze_dryer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_freeze_dryer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_freeze_dryer_model_namespace_id, commercial_freeze_dryer_model_id, commercial_freeze_dryer_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_freeze_dryer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_freeze_dryer_lots IS 'Catalog of lot-specific commercial freeze dryer models.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.commercial_freeze_dryer_model_namespace_id IS 'Namespace of `commercial_freeze_dryer_model_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.commercial_freeze_dryer_model_id IS 'Commercial freeze dryer model from which this lot derives.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_freeze_dryer_model_id`.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_freeze_dryer_lots.commercial_freeze_dryer_model_archived IS 'Archive state of the row named by `commercial_freeze_dryer_model_id`.';
-- Supports lookups by `commercial_freeze_dryer_model_id` and the foreign key check from `commercial_freeze_dryer_models`.
CREATE INDEX ON commercial_freeze_dryer_lots (commercial_freeze_dryer_model_namespace_id, commercial_freeze_dryer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_freeze_dryer_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_freeze_dryer_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'freeze_dryer_models')
    UNION SELECT 'commercial_freeze_dryer_lots', 'commercial_freeze_dryer_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_freeze_dryer_lots', 'commercial_freeze_dryer_models');
-- Rejects a `commercial_freeze_dryer_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_freeze_dryer_lots_path AFTER INSERT ON commercial_freeze_dryer_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_freeze_dryer_lots` row its table requires.
CREATE FUNCTION require_commercial_freeze_dryer_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_freeze_dryer_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_freeze_dryer_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_freeze_dryer_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_freeze_dryer_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_freeze_dryer_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_freeze_dryer_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_freeze_dryer_lots TO aps_writer;
-- Requires the `commercial_freeze_dryer_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_freeze_dryer_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_freeze_dryer_lots')
    EXECUTE FUNCTION require_commercial_freeze_dryer_lots_row();
-- Keeps a model from losing its `commercial_freeze_dryer_lots` row.
CREATE CONSTRAINT TRIGGER commercial_freeze_dryer_lots_kept AFTER DELETE ON commercial_freeze_dryer_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_freeze_dryer_lots_row();

CREATE TABLE freeze_dryers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_freeze_dryer_lot_namespace_id UUID NOT NULL,
    commercial_freeze_dryer_lot_id UUID NOT NULL,
    commercial_freeze_dryer_lot_organization_namespace_id UUID NOT NULL,
    commercial_freeze_dryer_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_freeze_dryer_lot_namespace_id, commercial_freeze_dryer_lot_id, commercial_freeze_dryer_lot_organization_namespace_id, commercial_freeze_dryer_lot_organization_id) REFERENCES commercial_freeze_dryer_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_freeze_dryer_lot_namespace_id, commercial_freeze_dryer_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_freeze_dryer_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_freeze_dryer_lot_namespace_id, commercial_freeze_dryer_lot_id, commercial_freeze_dryer_lot_archived, commercial_freeze_dryer_lot_organization_namespace_id, commercial_freeze_dryer_lot_organization_id) REFERENCES commercial_freeze_dryer_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE freeze_dryers IS 'Physical freeze dryers tracked in APS inventory.';
COMMENT ON COLUMN freeze_dryers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freeze_dryers.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN freeze_dryers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freeze_dryers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN freeze_dryers.commercial_freeze_dryer_lot_namespace_id IS 'Namespace of `commercial_freeze_dryer_lot_id`.';
COMMENT ON COLUMN freeze_dryers.commercial_freeze_dryer_lot_id IS 'Commercial lot model instantiated by this physical asset.';
COMMENT ON COLUMN freeze_dryers.commercial_freeze_dryer_lot_organization_namespace_id IS 'Namespace of `commercial_freeze_dryer_lot_organization_id`.';
COMMENT ON COLUMN freeze_dryers.commercial_freeze_dryer_lot_organization_id IS 'connetto organization owning the row named by `commercial_freeze_dryer_lot_id`.';
COMMENT ON COLUMN freeze_dryers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN freeze_dryers.commercial_freeze_dryer_lot_archived IS 'Archive state of the row named by `commercial_freeze_dryer_lot_id`.';
-- Supports lookups by `commercial_freeze_dryer_lot_id` and the foreign key check from `commercial_freeze_dryer_lots`.
CREATE INDEX ON freeze_dryers (commercial_freeze_dryer_lot_namespace_id, commercial_freeze_dryer_lot_id);
INSERT INTO table_names (id) VALUES ('freeze_dryers');
UPDATE table_names SET instance_table_name_id = 'freeze_dryers'
    WHERE id = 'commercial_freeze_dryer_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freeze_dryers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'freeze_dryers', 'freeze_dryers';
-- Rejects a `freeze_dryers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER freeze_dryers_path AFTER INSERT ON freeze_dryers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `freeze_dryers` row its table requires.
CREATE FUNCTION require_freeze_dryers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freeze_dryers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freeze_dryers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freeze_dryers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freeze_dryers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freeze_dryers_row() FROM PUBLIC;
REVOKE ALL ON freeze_dryers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON freeze_dryers TO aps_writer;
-- Requires the `freeze_dryers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER freeze_dryers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freeze_dryers')
    EXECUTE FUNCTION require_freeze_dryers_row();
-- Keeps a asset from losing its `freeze_dryers` row.
CREATE CONSTRAINT TRIGGER freeze_dryers_kept AFTER DELETE ON freeze_dryers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freeze_dryers_row();

GRANT SELECT, INSERT ON freeze_dryer_models TO authenticated, bot_installation, delegated;
ALTER TABLE freeze_dryer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE freeze_dryer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY freeze_dryer_models_select ON freeze_dryer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freeze_dryer_models_insert ON freeze_dryer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY freeze_dryer_models_archived_insert ON freeze_dryer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY freeze_dryer_models_blocked_select ON freeze_dryer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freeze_dryer_models_blocked_insert ON freeze_dryer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_freeze_dryer_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_freeze_dryer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_freeze_dryer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_freeze_dryer_models_select ON commercial_freeze_dryer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freeze_dryer_models_insert ON commercial_freeze_dryer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((freeze_dryer_model_organization_namespace_id, freeze_dryer_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (freeze_dryer_model_namespace_id, freeze_dryer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freeze_dryer_models_archived_insert ON commercial_freeze_dryer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT freeze_dryer_model_archived);
CREATE POLICY commercial_freeze_dryer_models_blocked_select ON commercial_freeze_dryer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_freeze_dryer_models_blocked_insert ON commercial_freeze_dryer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_freeze_dryer_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_freeze_dryer_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_freeze_dryer_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_freeze_dryer_lots_select ON commercial_freeze_dryer_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freeze_dryer_lots_insert ON commercial_freeze_dryer_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_freeze_dryer_model_namespace_id, commercial_freeze_dryer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freeze_dryer_lots_archived_insert ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_freeze_dryer_model_archived);
CREATE POLICY commercial_freeze_dryer_lots_blocked_select ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_freeze_dryer_lots_blocked_insert ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON freeze_dryers TO authenticated, bot_installation, delegated;
ALTER TABLE freeze_dryers ENABLE ROW LEVEL SECURITY;
ALTER TABLE freeze_dryers FORCE ROW LEVEL SECURITY;
CREATE POLICY freeze_dryers_select ON freeze_dryers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freeze_dryers_insert ON freeze_dryers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_freeze_dryer_lot_organization_namespace_id, commercial_freeze_dryer_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_freeze_dryer_lot_namespace_id, commercial_freeze_dryer_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freeze_dryers_archived_insert ON freeze_dryers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_freeze_dryer_lot_archived);
CREATE POLICY freeze_dryers_blocked_select ON freeze_dryers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freeze_dryers_blocked_insert ON freeze_dryers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER freeze_dryer_models_audit AFTER INSERT OR DELETE ON freeze_dryer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freeze_dryer_models` row in connetto's `audit_events`.
CREATE TRIGGER freeze_dryer_models_update_audit AFTER UPDATE ON freeze_dryer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_freeze_dryer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freeze_dryer_models_audit AFTER INSERT OR DELETE ON commercial_freeze_dryer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_freeze_dryer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freeze_dryer_models_update_audit AFTER UPDATE ON commercial_freeze_dryer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_freeze_dryer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freeze_dryer_lots_audit AFTER INSERT OR DELETE ON commercial_freeze_dryer_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_freeze_dryer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freeze_dryer_lots_update_audit AFTER UPDATE ON commercial_freeze_dryer_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `freeze_dryers` row in connetto's `audit_events`.
CREATE TRIGGER freeze_dryers_audit AFTER INSERT OR DELETE ON freeze_dryers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freeze_dryers` row in connetto's `audit_events`.
CREATE TRIGGER freeze_dryers_update_audit AFTER UPDATE ON freeze_dryers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
