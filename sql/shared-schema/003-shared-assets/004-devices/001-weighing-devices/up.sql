-- Migration: Shared Assets / Devices / Weighing Devices
-- Purpose: Weighing Devices for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- weighing_device_models
--                   +-- commercial_weighing_device_models
--               +-- commercial_product_lots
--                   +-- commercial_weighing_device_lots
--       +-- assets
--           +-- physical_assets
--               +-- weighing_devices
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE weighing_device_models (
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
COMMENT ON TABLE weighing_device_models IS 'Catalog of weighing-device model definitions.';
COMMENT ON COLUMN weighing_device_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighing_device_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN weighing_device_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighing_device_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN weighing_device_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('weighing_device_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighing_device_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'weighing_device_models', 'weighing_device_models';
-- Rejects a `weighing_device_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER weighing_device_models_path AFTER INSERT ON weighing_device_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `weighing_device_models` row its table requires.
CREATE FUNCTION require_weighing_device_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighing_device_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighing_device_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighing_device_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighing_device_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighing_device_models_row() FROM PUBLIC;
REVOKE ALL ON weighing_device_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON weighing_device_models TO aps_writer;
-- Requires the `weighing_device_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER weighing_device_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighing_device_models')
    EXECUTE FUNCTION require_weighing_device_models_row();
-- Keeps a model from losing its `weighing_device_models` row.
CREATE CONSTRAINT TRIGGER weighing_device_models_kept AFTER DELETE ON weighing_device_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighing_device_models_row();

CREATE TABLE commercial_weighing_device_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES weighing_device_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    weighing_device_model_namespace_id UUID NOT NULL,
    weighing_device_model_id UUID NOT NULL,
    weighing_device_model_organization_namespace_id UUID NOT NULL,
    weighing_device_model_organization_id UUID NOT NULL,
    FOREIGN KEY (weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, weighing_device_model_namespace_id, weighing_device_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighing_device_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_archived, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_weighing_device_models IS 'Catalog of commercial weighing-device models.';
COMMENT ON COLUMN commercial_weighing_device_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_weighing_device_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_weighing_device_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_weighing_device_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_weighing_device_models.weighing_device_model_namespace_id IS 'Namespace of `weighing_device_model_id`.';
COMMENT ON COLUMN commercial_weighing_device_models.weighing_device_model_id IS 'Base weighing-device model represented by this commercial model.';
COMMENT ON COLUMN commercial_weighing_device_models.weighing_device_model_organization_namespace_id IS 'Namespace of `weighing_device_model_organization_id`.';
COMMENT ON COLUMN commercial_weighing_device_models.weighing_device_model_organization_id IS 'connetto organization owning the row named by `weighing_device_model_id`.';
COMMENT ON COLUMN commercial_weighing_device_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_weighing_device_models.weighing_device_model_archived IS 'Archive state of the row named by `weighing_device_model_id`.';
-- Supports lookups by `weighing_device_model_id` and the foreign key check from `weighing_device_models`.
CREATE INDEX ON commercial_weighing_device_models (weighing_device_model_namespace_id, weighing_device_model_id);
INSERT INTO table_names (id) VALUES ('commercial_weighing_device_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_weighing_device_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('weighing_device_models', 'commercial_products')
    UNION SELECT 'commercial_weighing_device_models', 'commercial_weighing_device_models';
-- Rejects a `commercial_weighing_device_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_weighing_device_models_path AFTER INSERT ON commercial_weighing_device_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_weighing_device_models` row its table requires.
CREATE FUNCTION require_commercial_weighing_device_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_weighing_device_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_weighing_device_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_weighing_device_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_weighing_device_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_weighing_device_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_weighing_device_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_weighing_device_models TO aps_writer;
-- Requires the `commercial_weighing_device_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_weighing_device_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_weighing_device_models')
    EXECUTE FUNCTION require_commercial_weighing_device_models_row();
-- Keeps a model from losing its `commercial_weighing_device_models` row.
CREATE CONSTRAINT TRIGGER commercial_weighing_device_models_kept AFTER DELETE ON commercial_weighing_device_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_weighing_device_models_row();

CREATE TABLE commercial_weighing_device_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES weighing_device_models (namespace_id, id) ON DELETE CASCADE,
    commercial_weighing_device_model_namespace_id UUID NOT NULL,
    commercial_weighing_device_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_weighing_device_model_namespace_id, commercial_weighing_device_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_weighing_device_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_weighing_device_model_namespace_id, commercial_weighing_device_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_weighing_device_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_weighing_device_model_namespace_id, commercial_weighing_device_model_id, commercial_weighing_device_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_weighing_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_weighing_device_lots IS 'Catalog of commercial lot-specific weighing-device models.';
COMMENT ON COLUMN commercial_weighing_device_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_weighing_device_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_weighing_device_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_weighing_device_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_weighing_device_lots.commercial_weighing_device_model_namespace_id IS 'Namespace of `commercial_weighing_device_model_id`.';
COMMENT ON COLUMN commercial_weighing_device_lots.commercial_weighing_device_model_id IS 'Commercial weighing-device model from which this lot derives.';
COMMENT ON COLUMN commercial_weighing_device_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_weighing_device_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_weighing_device_model_id`.';
COMMENT ON COLUMN commercial_weighing_device_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_weighing_device_lots.commercial_weighing_device_model_archived IS 'Archive state of the row named by `commercial_weighing_device_model_id`.';
-- Supports lookups by `commercial_weighing_device_model_id` and the foreign key check from `commercial_weighing_device_models`.
CREATE INDEX ON commercial_weighing_device_lots (commercial_weighing_device_model_namespace_id, commercial_weighing_device_model_id);
INSERT INTO table_names (id) VALUES ('commercial_weighing_device_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_weighing_device_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'weighing_device_models')
    UNION SELECT 'commercial_weighing_device_lots', 'commercial_weighing_device_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_weighing_device_lots', 'commercial_weighing_device_models');
-- Rejects a `commercial_weighing_device_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_weighing_device_lots_path AFTER INSERT ON commercial_weighing_device_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_weighing_device_lots` row its table requires.
CREATE FUNCTION require_commercial_weighing_device_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_weighing_device_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_weighing_device_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_weighing_device_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_weighing_device_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_weighing_device_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_weighing_device_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_weighing_device_lots TO aps_writer;
-- Requires the `commercial_weighing_device_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_weighing_device_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_weighing_device_lots')
    EXECUTE FUNCTION require_commercial_weighing_device_lots_row();
-- Keeps a model from losing its `commercial_weighing_device_lots` row.
CREATE CONSTRAINT TRIGGER commercial_weighing_device_lots_kept AFTER DELETE ON commercial_weighing_device_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_weighing_device_lots_row();

CREATE TABLE weighing_devices (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    weighing_device_model_namespace_id UUID NOT NULL,
    weighing_device_model_id UUID NOT NULL,
    weighing_device_model_organization_namespace_id UUID NOT NULL,
    weighing_device_model_organization_id UUID NOT NULL,
    FOREIGN KEY (weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, weighing_device_model_namespace_id, weighing_device_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighing_device_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_archived, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE weighing_devices IS 'Physical weighing devices tracked in APS inventory.';
COMMENT ON COLUMN weighing_devices.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighing_devices.id IS 'Stable asset identifier inherited from `physical_assets`.';
COMMENT ON COLUMN weighing_devices.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighing_devices.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN weighing_devices.weighing_device_model_namespace_id IS 'Namespace of `weighing_device_model_id`.';
COMMENT ON COLUMN weighing_devices.weighing_device_model_id IS 'Weighing-device model instantiated by this physical asset.';
COMMENT ON COLUMN weighing_devices.weighing_device_model_organization_namespace_id IS 'Namespace of `weighing_device_model_organization_id`.';
COMMENT ON COLUMN weighing_devices.weighing_device_model_organization_id IS 'connetto organization owning the row named by `weighing_device_model_id`.';
COMMENT ON COLUMN weighing_devices.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN weighing_devices.weighing_device_model_archived IS 'Archive state of the row named by `weighing_device_model_id`.';
-- Supports lookups by `weighing_device_model_id` and the foreign key check from `weighing_device_models`.
CREATE INDEX ON weighing_devices (weighing_device_model_namespace_id, weighing_device_model_id);
INSERT INTO table_names (id) VALUES ('weighing_devices');
UPDATE table_names SET instance_table_name_id = 'weighing_devices'
    WHERE id = 'weighing_device_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighing_devices'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'weighing_devices', 'weighing_devices';
-- Rejects a `weighing_devices` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER weighing_devices_path AFTER INSERT ON weighing_devices
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `weighing_devices` row its table requires.
CREATE FUNCTION require_weighing_devices_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighing_devices'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighing_devices subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighing_devices'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighing_devices_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighing_devices_row() FROM PUBLIC;
REVOKE ALL ON weighing_devices FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON weighing_devices TO aps_writer;
-- Requires the `weighing_devices` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER weighing_devices_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighing_devices')
    EXECUTE FUNCTION require_weighing_devices_row();
-- Keeps a asset from losing its `weighing_devices` row.
CREATE CONSTRAINT TRIGGER weighing_devices_kept AFTER DELETE ON weighing_devices
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighing_devices_row();

GRANT SELECT, INSERT ON weighing_device_models TO authenticated, bot_installation, delegated;
ALTER TABLE weighing_device_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighing_device_models FORCE ROW LEVEL SECURITY;
CREATE POLICY weighing_device_models_select ON weighing_device_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_device_models_insert ON weighing_device_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY weighing_device_models_archived_insert ON weighing_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY weighing_device_models_blocked_select ON weighing_device_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighing_device_models_blocked_insert ON weighing_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_weighing_device_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_weighing_device_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_weighing_device_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_weighing_device_models_select ON commercial_weighing_device_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_weighing_device_models_insert ON commercial_weighing_device_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((weighing_device_model_organization_namespace_id, weighing_device_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (weighing_device_model_namespace_id, weighing_device_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_weighing_device_models_archived_insert ON commercial_weighing_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT weighing_device_model_archived);
CREATE POLICY commercial_weighing_device_models_blocked_select ON commercial_weighing_device_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_weighing_device_models_blocked_insert ON commercial_weighing_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_weighing_device_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_weighing_device_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_weighing_device_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_weighing_device_lots_select ON commercial_weighing_device_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_weighing_device_lots_insert ON commercial_weighing_device_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_weighing_device_model_namespace_id, commercial_weighing_device_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_weighing_device_lots_archived_insert ON commercial_weighing_device_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_weighing_device_model_archived);
CREATE POLICY commercial_weighing_device_lots_blocked_select ON commercial_weighing_device_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_weighing_device_lots_blocked_insert ON commercial_weighing_device_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON weighing_devices TO authenticated, bot_installation, delegated;
ALTER TABLE weighing_devices ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighing_devices FORCE ROW LEVEL SECURITY;
CREATE POLICY weighing_devices_select ON weighing_devices FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_devices_insert ON weighing_devices FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((weighing_device_model_organization_namespace_id, weighing_device_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (weighing_device_model_namespace_id, weighing_device_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_devices_archived_insert ON weighing_devices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT weighing_device_model_archived);
CREATE POLICY weighing_devices_blocked_select ON weighing_devices AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighing_devices_blocked_insert ON weighing_devices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER weighing_device_models_audit AFTER INSERT OR DELETE ON weighing_device_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighing_device_models` row in connetto's `audit_events`.
CREATE TRIGGER weighing_device_models_update_audit AFTER UPDATE ON weighing_device_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_weighing_device_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_weighing_device_models_audit AFTER INSERT OR DELETE ON commercial_weighing_device_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_weighing_device_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_weighing_device_models_update_audit AFTER UPDATE ON commercial_weighing_device_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_weighing_device_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_weighing_device_lots_audit AFTER INSERT OR DELETE ON commercial_weighing_device_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_weighing_device_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_weighing_device_lots_update_audit AFTER UPDATE ON commercial_weighing_device_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `weighing_devices` row in connetto's `audit_events`.
CREATE TRIGGER weighing_devices_audit AFTER INSERT OR DELETE ON weighing_devices
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighing_devices` row in connetto's `audit_events`.
CREATE TRIGGER weighing_devices_update_audit AFTER UPDATE ON weighing_devices
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
