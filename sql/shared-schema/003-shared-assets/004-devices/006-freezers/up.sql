-- Migration: Shared Assets / Devices / Freezers
-- Purpose: Freezers for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- freezer_models
--                   +-- commercial_freezer_models
--               +-- commercial_product_lots
--                   +-- commercial_freezer_lots
--       +-- assets
--           +-- physical_assets
--               +-- freezers
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE freezer_models (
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
COMMENT ON TABLE freezer_models IS 'Catalog of freezer model definitions.';
COMMENT ON COLUMN freezer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freezer_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN freezer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freezer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN freezer_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('freezer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freezer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'freezer_models', 'freezer_models';
-- Rejects a `freezer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER freezer_models_path AFTER INSERT ON freezer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `freezer_models` row its table requires.
CREATE FUNCTION require_freezer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freezer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freezer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freezer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freezer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freezer_models_row() FROM PUBLIC;
REVOKE ALL ON freezer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON freezer_models TO aps_writer;
-- Requires the `freezer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER freezer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freezer_models')
    EXECUTE FUNCTION require_freezer_models_row();
-- Keeps a model from losing its `freezer_models` row.
CREATE CONSTRAINT TRIGGER freezer_models_kept AFTER DELETE ON freezer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freezer_models_row();

CREATE TABLE commercial_freezer_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES freezer_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    freezer_model_namespace_id UUID NOT NULL,
    freezer_model_id UUID NOT NULL,
    freezer_model_organization_namespace_id UUID NOT NULL,
    freezer_model_organization_id UUID NOT NULL,
    FOREIGN KEY (freezer_model_namespace_id, freezer_model_id, freezer_model_organization_namespace_id, freezer_model_organization_id) REFERENCES freezer_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, freezer_model_namespace_id, freezer_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    freezer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (freezer_model_namespace_id, freezer_model_id, freezer_model_archived, freezer_model_organization_namespace_id, freezer_model_organization_id) REFERENCES freezer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_freezer_models IS 'Catalog of commercial freezer models.';
COMMENT ON COLUMN commercial_freezer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_freezer_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_freezer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_freezer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_freezer_models.freezer_model_namespace_id IS 'Namespace of `freezer_model_id`.';
COMMENT ON COLUMN commercial_freezer_models.freezer_model_id IS 'Base freezer model represented by this commercial model.';
COMMENT ON COLUMN commercial_freezer_models.freezer_model_organization_namespace_id IS 'Namespace of `freezer_model_organization_id`.';
COMMENT ON COLUMN commercial_freezer_models.freezer_model_organization_id IS 'connetto organization owning the row named by `freezer_model_id`.';
COMMENT ON COLUMN commercial_freezer_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_freezer_models.freezer_model_archived IS 'Archive state of the row named by `freezer_model_id`.';
-- Supports lookups by `freezer_model_id` and the foreign key check from `freezer_models`.
CREATE INDEX ON commercial_freezer_models (freezer_model_namespace_id, freezer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_freezer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_freezer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('freezer_models', 'commercial_products')
    UNION SELECT 'commercial_freezer_models', 'commercial_freezer_models';
-- Rejects a `commercial_freezer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_freezer_models_path AFTER INSERT ON commercial_freezer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_freezer_models` row its table requires.
CREATE FUNCTION require_commercial_freezer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_freezer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_freezer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_freezer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_freezer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_freezer_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_freezer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_freezer_models TO aps_writer;
-- Requires the `commercial_freezer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_freezer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_freezer_models')
    EXECUTE FUNCTION require_commercial_freezer_models_row();
-- Keeps a model from losing its `commercial_freezer_models` row.
CREATE CONSTRAINT TRIGGER commercial_freezer_models_kept AFTER DELETE ON commercial_freezer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_freezer_models_row();

CREATE TABLE commercial_freezer_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES freezer_models (namespace_id, id) ON DELETE CASCADE,
    commercial_freezer_model_namespace_id UUID NOT NULL,
    commercial_freezer_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_freezer_model_namespace_id, commercial_freezer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_freezer_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_freezer_model_namespace_id, commercial_freezer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_freezer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_freezer_model_namespace_id, commercial_freezer_model_id, commercial_freezer_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_freezer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_freezer_lots IS 'Catalog of lot-specific commercial freezer models.';
COMMENT ON COLUMN commercial_freezer_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_freezer_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_freezer_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_freezer_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_freezer_lots.commercial_freezer_model_namespace_id IS 'Namespace of `commercial_freezer_model_id`.';
COMMENT ON COLUMN commercial_freezer_lots.commercial_freezer_model_id IS 'Commercial freezer model from which this lot derives.';
COMMENT ON COLUMN commercial_freezer_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_freezer_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_freezer_model_id`.';
COMMENT ON COLUMN commercial_freezer_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_freezer_lots.commercial_freezer_model_archived IS 'Archive state of the row named by `commercial_freezer_model_id`.';
-- Supports lookups by `commercial_freezer_model_id` and the foreign key check from `commercial_freezer_models`.
CREATE INDEX ON commercial_freezer_lots (commercial_freezer_model_namespace_id, commercial_freezer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_freezer_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_freezer_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'freezer_models')
    UNION SELECT 'commercial_freezer_lots', 'commercial_freezer_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_freezer_lots', 'commercial_freezer_models');
-- Rejects a `commercial_freezer_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_freezer_lots_path AFTER INSERT ON commercial_freezer_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_freezer_lots` row its table requires.
CREATE FUNCTION require_commercial_freezer_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_freezer_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_freezer_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_freezer_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_freezer_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_freezer_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_freezer_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_freezer_lots TO aps_writer;
-- Requires the `commercial_freezer_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_freezer_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_freezer_lots')
    EXECUTE FUNCTION require_commercial_freezer_lots_row();
-- Keeps a model from losing its `commercial_freezer_lots` row.
CREATE CONSTRAINT TRIGGER commercial_freezer_lots_kept AFTER DELETE ON commercial_freezer_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_freezer_lots_row();

CREATE TABLE freezers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_freezer_lot_namespace_id UUID NOT NULL,
    commercial_freezer_lot_id UUID NOT NULL,
    commercial_freezer_lot_organization_namespace_id UUID NOT NULL,
    commercial_freezer_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id, commercial_freezer_lot_organization_namespace_id, commercial_freezer_lot_organization_id) REFERENCES commercial_freezer_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_freezer_lot_namespace_id, commercial_freezer_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_freezer_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id, commercial_freezer_lot_archived, commercial_freezer_lot_organization_namespace_id, commercial_freezer_lot_organization_id) REFERENCES commercial_freezer_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE freezers IS 'Physical freezers tracked in APS inventory.';
COMMENT ON COLUMN freezers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freezers.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN freezers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freezers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN freezers.commercial_freezer_lot_namespace_id IS 'Namespace of `commercial_freezer_lot_id`.';
COMMENT ON COLUMN freezers.commercial_freezer_lot_id IS 'Commercial lot model instantiated by this physical asset.';
COMMENT ON COLUMN freezers.commercial_freezer_lot_organization_namespace_id IS 'Namespace of `commercial_freezer_lot_organization_id`.';
COMMENT ON COLUMN freezers.commercial_freezer_lot_organization_id IS 'connetto organization owning the row named by `commercial_freezer_lot_id`.';
COMMENT ON COLUMN freezers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN freezers.commercial_freezer_lot_archived IS 'Archive state of the row named by `commercial_freezer_lot_id`.';
-- Supports lookups by `commercial_freezer_lot_id` and the foreign key check from `commercial_freezer_lots`.
CREATE INDEX ON freezers (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id);
INSERT INTO table_names (id) VALUES ('freezers');
UPDATE table_names SET instance_table_name_id = 'freezers'
    WHERE id = 'commercial_freezer_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freezers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'freezers', 'freezers';
-- Rejects a `freezers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER freezers_path AFTER INSERT ON freezers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `freezers` row its table requires.
CREATE FUNCTION require_freezers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freezers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freezers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freezers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freezers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freezers_row() FROM PUBLIC;
REVOKE ALL ON freezers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON freezers TO aps_writer;
-- Requires the `freezers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER freezers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freezers')
    EXECUTE FUNCTION require_freezers_row();
-- Keeps a asset from losing its `freezers` row.
CREATE CONSTRAINT TRIGGER freezers_kept AFTER DELETE ON freezers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freezers_row();

GRANT SELECT, INSERT ON freezer_models TO authenticated, bot_installation, delegated;
ALTER TABLE freezer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE freezer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY freezer_models_select ON freezer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezer_models_insert ON freezer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY freezer_models_archived_insert ON freezer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY freezer_models_blocked_select ON freezer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezer_models_blocked_insert ON freezer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_freezer_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_freezer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_freezer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_freezer_models_select ON commercial_freezer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freezer_models_insert ON commercial_freezer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((freezer_model_organization_namespace_id, freezer_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (freezer_model_namespace_id, freezer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freezer_models_archived_insert ON commercial_freezer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT freezer_model_archived);
CREATE POLICY commercial_freezer_models_blocked_select ON commercial_freezer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_freezer_models_blocked_insert ON commercial_freezer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_freezer_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_freezer_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_freezer_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_freezer_lots_select ON commercial_freezer_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freezer_lots_insert ON commercial_freezer_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_freezer_model_namespace_id, commercial_freezer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_freezer_lots_archived_insert ON commercial_freezer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_freezer_model_archived);
CREATE POLICY commercial_freezer_lots_blocked_select ON commercial_freezer_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_freezer_lots_blocked_insert ON commercial_freezer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON freezers TO authenticated, bot_installation, delegated;
ALTER TABLE freezers ENABLE ROW LEVEL SECURITY;
ALTER TABLE freezers FORCE ROW LEVEL SECURITY;
CREATE POLICY freezers_select ON freezers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezers_insert ON freezers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_freezer_lot_organization_namespace_id, commercial_freezer_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_freezer_lot_namespace_id, commercial_freezer_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezers_archived_insert ON freezers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_freezer_lot_archived);
CREATE POLICY freezers_blocked_select ON freezers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezers_blocked_insert ON freezers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER freezer_models_audit AFTER INSERT OR DELETE ON freezer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freezer_models` row in connetto's `audit_events`.
CREATE TRIGGER freezer_models_update_audit AFTER UPDATE ON freezer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_freezer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freezer_models_audit AFTER INSERT OR DELETE ON commercial_freezer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_freezer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freezer_models_update_audit AFTER UPDATE ON commercial_freezer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_freezer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freezer_lots_audit AFTER INSERT OR DELETE ON commercial_freezer_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_freezer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_freezer_lots_update_audit AFTER UPDATE ON commercial_freezer_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `freezers` row in connetto's `audit_events`.
CREATE TRIGGER freezers_audit AFTER INSERT OR DELETE ON freezers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freezers` row in connetto's `audit_events`.
CREATE TRIGGER freezers_update_audit AFTER UPDATE ON freezers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
