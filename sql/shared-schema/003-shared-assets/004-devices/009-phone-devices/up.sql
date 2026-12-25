-- Migration: Shared Assets / Devices / Phone Devices
-- Purpose: Phone Devices for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- camera_models
--                   +-- phone_device_models
--                   +-- commercial_camera_models
--                       +-- commercial_phone_device_models
--               +-- commercial_product_lots
--                   +-- commercial_camera_lots
--                       +-- commercial_phone_device_lots
--       +-- assets
--           +-- physical_assets
--               +-- cameras
--                   +-- phone_devices
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE phone_device_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES camera_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    CONSTRAINT phone_device_models_geopositioning
    FOREIGN KEY (namespace_id, id) REFERENCES geopositioning_device_models (namespace_id, id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE phone_device_models IS 'Model catalog for phone-capable devices. A row exists only when the same model identity is valid as both a camera model and a geopositioning device model.';
COMMENT ON COLUMN phone_device_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN phone_device_models.id IS 'Stable model identifier shared with parent camera/geopositioning models.';
COMMENT ON COLUMN phone_device_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN phone_device_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN phone_device_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('phone_device_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'phone_device_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('camera_models', 'geopositioning_device_models')
    UNION SELECT 'phone_device_models', 'phone_device_models';
-- Rejects a `phone_device_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER phone_device_models_path AFTER INSERT ON phone_device_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `phone_device_models` row its table requires.
CREATE FUNCTION require_phone_device_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'phone_device_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.phone_device_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'phone_device_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_phone_device_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_phone_device_models_row() FROM PUBLIC;
REVOKE ALL ON phone_device_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON phone_device_models TO aps_writer;
-- Requires the `phone_device_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER phone_device_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'phone_device_models')
    EXECUTE FUNCTION require_phone_device_models_row();
-- Keeps a model from losing its `phone_device_models` row.
CREATE CONSTRAINT TRIGGER phone_device_models_kept AFTER DELETE ON phone_device_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_phone_device_models_row();

CREATE TABLE commercial_phone_device_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_camera_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_geopositioning_device_models (namespace_id, id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_phone_device_models IS 'Commercial phone model catalog. This table is an id-only DAG bridge over commercial camera and commercial geopositioning models, so each row must satisfy both commercial ancestries.';
COMMENT ON COLUMN commercial_phone_device_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_phone_device_models.id IS 'Stable commercial model identifier shared with both commercial parent models.';
COMMENT ON COLUMN commercial_phone_device_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_phone_device_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_phone_device_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('commercial_phone_device_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_phone_device_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_camera_models', 'commercial_geopositioning_device_models')
    UNION SELECT 'commercial_phone_device_models', 'commercial_phone_device_models';
-- Rejects a `commercial_phone_device_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_phone_device_models_path AFTER INSERT ON commercial_phone_device_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_phone_device_models` row its table requires.
CREATE FUNCTION require_commercial_phone_device_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_phone_device_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_phone_device_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_phone_device_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_phone_device_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_phone_device_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_phone_device_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_phone_device_models TO aps_writer;
-- Requires the `commercial_phone_device_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_phone_device_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_phone_device_models')
    EXECUTE FUNCTION require_commercial_phone_device_models_row();
-- Keeps a model from losing its `commercial_phone_device_models` row.
CREATE CONSTRAINT TRIGGER commercial_phone_device_models_kept AFTER DELETE ON commercial_phone_device_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_phone_device_models_row();

CREATE TABLE commercial_phone_device_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_camera_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    CONSTRAINT commercial_phone_device_lots_geopositioning
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_geopositioning_device_lots (namespace_id, id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_phone_device_lots IS 'Commercial lot catalog for phone devices. A row exists only when the same lot identity is valid as both a commercial camera lot and a commercial geopositioning-device lot.';
COMMENT ON COLUMN commercial_phone_device_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_phone_device_lots.id IS 'Stable lot identifier shared with both commercial parent lot tables.';
COMMENT ON COLUMN commercial_phone_device_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_phone_device_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_phone_device_lots.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('commercial_phone_device_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_phone_device_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_camera_lots', 'commercial_geopositioning_device_lots')
    UNION SELECT 'commercial_phone_device_lots', 'commercial_phone_device_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_phone_device_lots', 'commercial_phone_device_models');
-- Rejects a `commercial_phone_device_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_phone_device_lots_path AFTER INSERT ON commercial_phone_device_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_phone_device_lots` row its table requires.
CREATE FUNCTION require_commercial_phone_device_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_phone_device_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_phone_device_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_phone_device_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_phone_device_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_phone_device_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_phone_device_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_phone_device_lots TO aps_writer;
-- Requires the `commercial_phone_device_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_phone_device_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_phone_device_lots')
    EXECUTE FUNCTION require_commercial_phone_device_lots_row();
-- Keeps a model from losing its `commercial_phone_device_lots` row.
CREATE CONSTRAINT TRIGGER commercial_phone_device_lots_kept AFTER DELETE ON commercial_phone_device_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_phone_device_lots_row();

CREATE TABLE phone_devices (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES cameras (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_phone_device_lot_namespace_id UUID NOT NULL,
    commercial_phone_device_lot_id UUID NOT NULL,
    commercial_phone_device_lot_organization_namespace_id UUID NOT NULL,
    commercial_phone_device_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id, commercial_phone_device_lot_organization_namespace_id, commercial_phone_device_lot_organization_id) REFERENCES commercial_phone_device_lots (namespace_id, id, organization_namespace_id, organization_id),
    CONSTRAINT phone_devices_geopositioning
    FOREIGN KEY (namespace_id, id) REFERENCES geopositioning_devices (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_phone_device_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id, commercial_phone_device_lot_archived, commercial_phone_device_lot_organization_namespace_id, commercial_phone_device_lot_organization_id) REFERENCES commercial_phone_device_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE phone_devices IS 'Physical phone devices tracked in inventory and procedure execution. A row exists only when the same physical asset identity is valid as both a camera and a geopositioning device.';
COMMENT ON COLUMN phone_devices.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN phone_devices.id IS 'Stable device identifier shared with parent camera/geopositioning devices.';
COMMENT ON COLUMN phone_devices.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN phone_devices.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN phone_devices.commercial_phone_device_lot_namespace_id IS 'Namespace of `commercial_phone_device_lot_id`.';
COMMENT ON COLUMN phone_devices.commercial_phone_device_lot_id IS 'Commercial lot model instantiated by this physical asset.';
COMMENT ON COLUMN phone_devices.commercial_phone_device_lot_organization_namespace_id IS 'Namespace of `commercial_phone_device_lot_organization_id`.';
COMMENT ON COLUMN phone_devices.commercial_phone_device_lot_organization_id IS 'connetto organization owning the row named by `commercial_phone_device_lot_id`.';
COMMENT ON COLUMN phone_devices.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN phone_devices.commercial_phone_device_lot_archived IS 'Archive state of the row named by `commercial_phone_device_lot_id`.';
-- Supports lookups by `commercial_phone_device_lot_id` and the foreign key check from `commercial_phone_device_lots`.
CREATE INDEX ON phone_devices (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id);
INSERT INTO table_names (id) VALUES ('phone_devices');
UPDATE table_names SET instance_table_name_id = 'phone_devices'
    WHERE id = 'commercial_phone_device_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'phone_devices'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('cameras', 'geopositioning_devices')
    UNION SELECT 'phone_devices', 'phone_devices';
-- Rejects a `phone_devices` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER phone_devices_path AFTER INSERT ON phone_devices
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `phone_devices` row its table requires.
CREATE FUNCTION require_phone_devices_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'phone_devices'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.phone_devices subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'phone_devices'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_phone_devices_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_phone_devices_row() FROM PUBLIC;
REVOKE ALL ON phone_devices FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON phone_devices TO aps_writer;
-- Requires the `phone_devices` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER phone_devices_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'phone_devices')
    EXECUTE FUNCTION require_phone_devices_row();
-- Keeps a asset from losing its `phone_devices` row.
CREATE CONSTRAINT TRIGGER phone_devices_kept AFTER DELETE ON phone_devices
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_phone_devices_row();

GRANT SELECT, INSERT ON phone_device_models TO authenticated, bot_installation, delegated;
ALTER TABLE phone_device_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE phone_device_models FORCE ROW LEVEL SECURITY;
CREATE POLICY phone_device_models_select ON phone_device_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY phone_device_models_insert ON phone_device_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY phone_device_models_archived_insert ON phone_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY phone_device_models_blocked_select ON phone_device_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY phone_device_models_blocked_insert ON phone_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_phone_device_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_phone_device_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_phone_device_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_phone_device_models_select ON commercial_phone_device_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_phone_device_models_insert ON commercial_phone_device_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY commercial_phone_device_models_archived_insert ON commercial_phone_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY commercial_phone_device_models_blocked_select ON commercial_phone_device_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_phone_device_models_blocked_insert ON commercial_phone_device_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_phone_device_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_phone_device_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_phone_device_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_phone_device_lots_select ON commercial_phone_device_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_phone_device_lots_insert ON commercial_phone_device_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY commercial_phone_device_lots_archived_insert ON commercial_phone_device_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY commercial_phone_device_lots_blocked_select ON commercial_phone_device_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_phone_device_lots_blocked_insert ON commercial_phone_device_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON phone_devices TO authenticated, bot_installation, delegated;
ALTER TABLE phone_devices ENABLE ROW LEVEL SECURITY;
ALTER TABLE phone_devices FORCE ROW LEVEL SECURITY;
CREATE POLICY phone_devices_select ON phone_devices FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY phone_devices_insert ON phone_devices FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_phone_device_lot_organization_namespace_id, commercial_phone_device_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_phone_device_lot_namespace_id, commercial_phone_device_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY phone_devices_archived_insert ON phone_devices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_phone_device_lot_archived);
CREATE POLICY phone_devices_blocked_select ON phone_devices AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY phone_devices_blocked_insert ON phone_devices AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER phone_device_models_audit AFTER INSERT OR DELETE ON phone_device_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `phone_device_models` row in connetto's `audit_events`.
CREATE TRIGGER phone_device_models_update_audit AFTER UPDATE ON phone_device_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_phone_device_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_phone_device_models_audit AFTER INSERT OR DELETE ON commercial_phone_device_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_phone_device_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_phone_device_models_update_audit AFTER UPDATE ON commercial_phone_device_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_phone_device_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_phone_device_lots_audit AFTER INSERT OR DELETE ON commercial_phone_device_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_phone_device_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_phone_device_lots_update_audit AFTER UPDATE ON commercial_phone_device_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `phone_devices` row in connetto's `audit_events`.
CREATE TRIGGER phone_devices_audit AFTER INSERT OR DELETE ON phone_devices
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `phone_devices` row in connetto's `audit_events`.
CREATE TRIGGER phone_devices_update_audit AFTER UPDATE ON phone_devices
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
