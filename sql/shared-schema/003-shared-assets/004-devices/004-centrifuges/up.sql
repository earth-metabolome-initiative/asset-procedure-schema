-- Migration: Shared Assets / Devices / Centrifuges
-- Purpose: Centrifuges for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- centrifuge_models
--                   +-- commercial_centrifuge_models
--               +-- commercial_product_lots
--                   +-- commercial_centrifuge_lots
--       +-- assets
--           +-- physical_assets
--               +-- centrifuges
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE centrifuge_models (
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
COMMENT ON TABLE centrifuge_models IS 'Catalog of centrifuge model definitions.';
COMMENT ON COLUMN centrifuge_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN centrifuge_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN centrifuge_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN centrifuge_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN centrifuge_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('centrifuge_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'centrifuge_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'centrifuge_models', 'centrifuge_models';
-- Rejects a `centrifuge_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER centrifuge_models_path AFTER INSERT ON centrifuge_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `centrifuge_models` row its table requires.
CREATE FUNCTION require_centrifuge_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'centrifuge_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.centrifuge_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'centrifuge_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_centrifuge_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_centrifuge_models_row() FROM PUBLIC;
REVOKE ALL ON centrifuge_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON centrifuge_models TO aps_writer;
-- Requires the `centrifuge_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER centrifuge_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'centrifuge_models')
    EXECUTE FUNCTION require_centrifuge_models_row();
-- Keeps a model from losing its `centrifuge_models` row.
CREATE CONSTRAINT TRIGGER centrifuge_models_kept AFTER DELETE ON centrifuge_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_centrifuge_models_row();

CREATE TABLE commercial_centrifuge_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES centrifuge_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    centrifuge_model_namespace_id UUID NOT NULL,
    centrifuge_model_id UUID NOT NULL,
    centrifuge_model_organization_namespace_id UUID NOT NULL,
    centrifuge_model_organization_id UUID NOT NULL,
    FOREIGN KEY (centrifuge_model_namespace_id, centrifuge_model_id, centrifuge_model_organization_namespace_id, centrifuge_model_organization_id) REFERENCES centrifuge_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, centrifuge_model_namespace_id, centrifuge_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    centrifuge_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (centrifuge_model_namespace_id, centrifuge_model_id, centrifuge_model_archived, centrifuge_model_organization_namespace_id, centrifuge_model_organization_id) REFERENCES centrifuge_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_centrifuge_models IS 'Catalog of commercial centrifuge models.';
COMMENT ON COLUMN commercial_centrifuge_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_centrifuge_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_centrifuge_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_centrifuge_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_centrifuge_models.centrifuge_model_namespace_id IS 'Namespace of `centrifuge_model_id`.';
COMMENT ON COLUMN commercial_centrifuge_models.centrifuge_model_id IS 'Base centrifuge model represented by this commercial model.';
COMMENT ON COLUMN commercial_centrifuge_models.centrifuge_model_organization_namespace_id IS 'Namespace of `centrifuge_model_organization_id`.';
COMMENT ON COLUMN commercial_centrifuge_models.centrifuge_model_organization_id IS 'connetto organization owning the row named by `centrifuge_model_id`.';
COMMENT ON COLUMN commercial_centrifuge_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_centrifuge_models.centrifuge_model_archived IS 'Archive state of the row named by `centrifuge_model_id`.';
-- Supports lookups by `centrifuge_model_id` and the foreign key check from `centrifuge_models`.
CREATE INDEX ON commercial_centrifuge_models (centrifuge_model_namespace_id, centrifuge_model_id);
INSERT INTO table_names (id) VALUES ('commercial_centrifuge_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_centrifuge_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('centrifuge_models', 'commercial_products')
    UNION SELECT 'commercial_centrifuge_models', 'commercial_centrifuge_models';
-- Rejects a `commercial_centrifuge_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_centrifuge_models_path AFTER INSERT ON commercial_centrifuge_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_centrifuge_models` row its table requires.
CREATE FUNCTION require_commercial_centrifuge_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_centrifuge_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_centrifuge_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_centrifuge_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_centrifuge_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_centrifuge_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_centrifuge_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_centrifuge_models TO aps_writer;
-- Requires the `commercial_centrifuge_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_centrifuge_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_centrifuge_models')
    EXECUTE FUNCTION require_commercial_centrifuge_models_row();
-- Keeps a model from losing its `commercial_centrifuge_models` row.
CREATE CONSTRAINT TRIGGER commercial_centrifuge_models_kept AFTER DELETE ON commercial_centrifuge_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_centrifuge_models_row();

CREATE TABLE commercial_centrifuge_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES centrifuge_models (namespace_id, id) ON DELETE CASCADE,
    commercial_centrifuge_model_namespace_id UUID NOT NULL,
    commercial_centrifuge_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_centrifuge_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_centrifuge_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id, commercial_centrifuge_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_centrifuge_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_centrifuge_lots IS 'Catalog of lot-specific commercial centrifuge models.';
COMMENT ON COLUMN commercial_centrifuge_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_centrifuge_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_centrifuge_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_centrifuge_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_centrifuge_lots.commercial_centrifuge_model_namespace_id IS 'Namespace of `commercial_centrifuge_model_id`.';
COMMENT ON COLUMN commercial_centrifuge_lots.commercial_centrifuge_model_id IS 'Commercial centrifuge model from which this lot derives.';
COMMENT ON COLUMN commercial_centrifuge_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_centrifuge_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_centrifuge_model_id`.';
COMMENT ON COLUMN commercial_centrifuge_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_centrifuge_lots.commercial_centrifuge_model_archived IS 'Archive state of the row named by `commercial_centrifuge_model_id`.';
-- Supports lookups by `commercial_centrifuge_model_id` and the foreign key check from `commercial_centrifuge_models`.
CREATE INDEX ON commercial_centrifuge_lots (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id);
INSERT INTO table_names (id) VALUES ('commercial_centrifuge_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_centrifuge_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'centrifuge_models')
    UNION SELECT 'commercial_centrifuge_lots', 'commercial_centrifuge_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_centrifuge_lots', 'commercial_centrifuge_models');
-- Rejects a `commercial_centrifuge_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_centrifuge_lots_path AFTER INSERT ON commercial_centrifuge_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_centrifuge_lots` row its table requires.
CREATE FUNCTION require_commercial_centrifuge_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_centrifuge_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_centrifuge_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_centrifuge_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_centrifuge_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_centrifuge_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_centrifuge_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_centrifuge_lots TO aps_writer;
-- Requires the `commercial_centrifuge_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_centrifuge_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_centrifuge_lots')
    EXECUTE FUNCTION require_commercial_centrifuge_lots_row();
-- Keeps a model from losing its `commercial_centrifuge_lots` row.
CREATE CONSTRAINT TRIGGER commercial_centrifuge_lots_kept AFTER DELETE ON commercial_centrifuge_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_centrifuge_lots_row();

CREATE TABLE centrifuges (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_centrifuge_lot_namespace_id UUID NOT NULL,
    commercial_centrifuge_lot_id UUID NOT NULL,
    commercial_centrifuge_lot_organization_namespace_id UUID NOT NULL,
    commercial_centrifuge_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id, commercial_centrifuge_lot_organization_namespace_id, commercial_centrifuge_lot_organization_id) REFERENCES commercial_centrifuge_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_centrifuge_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id, commercial_centrifuge_lot_archived, commercial_centrifuge_lot_organization_namespace_id, commercial_centrifuge_lot_organization_id) REFERENCES commercial_centrifuge_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE centrifuges IS 'Physical centrifuges tracked in APS inventory.';
COMMENT ON COLUMN centrifuges.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN centrifuges.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN centrifuges.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN centrifuges.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN centrifuges.commercial_centrifuge_lot_namespace_id IS 'Namespace of `commercial_centrifuge_lot_id`.';
COMMENT ON COLUMN centrifuges.commercial_centrifuge_lot_id IS 'Commercial lot model instantiated by this physical asset.';
COMMENT ON COLUMN centrifuges.commercial_centrifuge_lot_organization_namespace_id IS 'Namespace of `commercial_centrifuge_lot_organization_id`.';
COMMENT ON COLUMN centrifuges.commercial_centrifuge_lot_organization_id IS 'connetto organization owning the row named by `commercial_centrifuge_lot_id`.';
COMMENT ON COLUMN centrifuges.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN centrifuges.commercial_centrifuge_lot_archived IS 'Archive state of the row named by `commercial_centrifuge_lot_id`.';
-- Supports lookups by `commercial_centrifuge_lot_id` and the foreign key check from `commercial_centrifuge_lots`.
CREATE INDEX ON centrifuges (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id);
INSERT INTO table_names (id) VALUES ('centrifuges');
UPDATE table_names SET instance_table_name_id = 'centrifuges'
    WHERE id = 'commercial_centrifuge_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'centrifuges'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'centrifuges', 'centrifuges';
-- Rejects a `centrifuges` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER centrifuges_path AFTER INSERT ON centrifuges
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `centrifuges` row its table requires.
CREATE FUNCTION require_centrifuges_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'centrifuges'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.centrifuges subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'centrifuges'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_centrifuges_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_centrifuges_row() FROM PUBLIC;
REVOKE ALL ON centrifuges FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON centrifuges TO aps_writer;
-- Requires the `centrifuges` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER centrifuges_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'centrifuges')
    EXECUTE FUNCTION require_centrifuges_row();
-- Keeps a asset from losing its `centrifuges` row.
CREATE CONSTRAINT TRIGGER centrifuges_kept AFTER DELETE ON centrifuges
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_centrifuges_row();

GRANT SELECT, INSERT ON centrifuge_models TO authenticated, bot_installation, delegated;
ALTER TABLE centrifuge_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE centrifuge_models FORCE ROW LEVEL SECURITY;
CREATE POLICY centrifuge_models_select ON centrifuge_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuge_models_insert ON centrifuge_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY centrifuge_models_archived_insert ON centrifuge_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY centrifuge_models_blocked_select ON centrifuge_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuge_models_blocked_insert ON centrifuge_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_centrifuge_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_centrifuge_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_centrifuge_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_centrifuge_models_select ON commercial_centrifuge_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_centrifuge_models_insert ON commercial_centrifuge_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((centrifuge_model_organization_namespace_id, centrifuge_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (centrifuge_model_namespace_id, centrifuge_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_centrifuge_models_archived_insert ON commercial_centrifuge_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT centrifuge_model_archived);
CREATE POLICY commercial_centrifuge_models_blocked_select ON commercial_centrifuge_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_centrifuge_models_blocked_insert ON commercial_centrifuge_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_centrifuge_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_centrifuge_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_centrifuge_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_centrifuge_lots_select ON commercial_centrifuge_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_centrifuge_lots_insert ON commercial_centrifuge_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_centrifuge_model_namespace_id, commercial_centrifuge_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_centrifuge_lots_archived_insert ON commercial_centrifuge_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_centrifuge_model_archived);
CREATE POLICY commercial_centrifuge_lots_blocked_select ON commercial_centrifuge_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_centrifuge_lots_blocked_insert ON commercial_centrifuge_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON centrifuges TO authenticated, bot_installation, delegated;
ALTER TABLE centrifuges ENABLE ROW LEVEL SECURITY;
ALTER TABLE centrifuges FORCE ROW LEVEL SECURITY;
CREATE POLICY centrifuges_select ON centrifuges FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuges_insert ON centrifuges FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_centrifuge_lot_organization_namespace_id, commercial_centrifuge_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_centrifuge_lot_namespace_id, commercial_centrifuge_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuges_archived_insert ON centrifuges AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_centrifuge_lot_archived);
CREATE POLICY centrifuges_blocked_select ON centrifuges AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuges_blocked_insert ON centrifuges AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER centrifuge_models_audit AFTER INSERT OR DELETE ON centrifuge_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `centrifuge_models` row in connetto's `audit_events`.
CREATE TRIGGER centrifuge_models_update_audit AFTER UPDATE ON centrifuge_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_centrifuge_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_centrifuge_models_audit AFTER INSERT OR DELETE ON commercial_centrifuge_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_centrifuge_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_centrifuge_models_update_audit AFTER UPDATE ON commercial_centrifuge_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_centrifuge_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_centrifuge_lots_audit AFTER INSERT OR DELETE ON commercial_centrifuge_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_centrifuge_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_centrifuge_lots_update_audit AFTER UPDATE ON commercial_centrifuge_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `centrifuges` row in connetto's `audit_events`.
CREATE TRIGGER centrifuges_audit AFTER INSERT OR DELETE ON centrifuges
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `centrifuges` row in connetto's `audit_events`.
CREATE TRIGGER centrifuges_update_audit AFTER UPDATE ON centrifuges
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
