-- Migration: Shared Assets / Supplies / Pipette Tips
-- Purpose: Pipette Tips for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- pipette_tip_models
--                   +-- commercial_pipette_tip_models
--               +-- commercial_product_lots
--                   +-- commercial_pipette_tip_lots
--       +-- assets
--           +-- physical_assets
--               +-- pipette_tips
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE pipette_tip_models (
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
COMMENT ON TABLE pipette_tip_models IS 'Catalog of pipette tip model definitions.';
COMMENT ON COLUMN pipette_tip_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN pipette_tip_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN pipette_tip_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN pipette_tip_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN pipette_tip_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('pipette_tip_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'pipette_tip_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'pipette_tip_models', 'pipette_tip_models';
-- Rejects a `pipette_tip_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER pipette_tip_models_path AFTER INSERT ON pipette_tip_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `pipette_tip_models` row its table requires.
CREATE FUNCTION require_pipette_tip_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'pipette_tip_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.pipette_tip_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'pipette_tip_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_pipette_tip_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_pipette_tip_models_row() FROM PUBLIC;
REVOKE ALL ON pipette_tip_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON pipette_tip_models TO aps_writer;
-- Requires the `pipette_tip_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER pipette_tip_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'pipette_tip_models')
    EXECUTE FUNCTION require_pipette_tip_models_row();
-- Keeps a model from losing its `pipette_tip_models` row.
CREATE CONSTRAINT TRIGGER pipette_tip_models_kept AFTER DELETE ON pipette_tip_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_pipette_tip_models_row();

CREATE TABLE commercial_pipette_tip_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES pipette_tip_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    pipette_tip_model_namespace_id UUID NOT NULL,
    pipette_tip_model_id UUID NOT NULL,
    pipette_tip_model_organization_namespace_id UUID NOT NULL,
    pipette_tip_model_organization_id UUID NOT NULL,
    FOREIGN KEY (pipette_tip_model_namespace_id, pipette_tip_model_id, pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id) REFERENCES pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, pipette_tip_model_namespace_id, pipette_tip_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    pipette_tip_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (pipette_tip_model_namespace_id, pipette_tip_model_id, pipette_tip_model_archived, pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id) REFERENCES pipette_tip_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_pipette_tip_models IS 'Catalog of commercial pipette tip models.';
COMMENT ON COLUMN commercial_pipette_tip_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_pipette_tip_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_pipette_tip_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_pipette_tip_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_pipette_tip_models.pipette_tip_model_namespace_id IS 'Namespace of `pipette_tip_model_id`.';
COMMENT ON COLUMN commercial_pipette_tip_models.pipette_tip_model_id IS 'Base pipette tip model represented by this commercial model.';
COMMENT ON COLUMN commercial_pipette_tip_models.pipette_tip_model_organization_namespace_id IS 'Namespace of `pipette_tip_model_organization_id`.';
COMMENT ON COLUMN commercial_pipette_tip_models.pipette_tip_model_organization_id IS 'connetto organization owning the row named by `pipette_tip_model_id`.';
COMMENT ON COLUMN commercial_pipette_tip_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_pipette_tip_models.pipette_tip_model_archived IS 'Archive state of the row named by `pipette_tip_model_id`.';
-- Supports lookups by `pipette_tip_model_id` and the foreign key check from `pipette_tip_models`.
CREATE INDEX ON commercial_pipette_tip_models (pipette_tip_model_namespace_id, pipette_tip_model_id);
INSERT INTO table_names (id) VALUES ('commercial_pipette_tip_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_pipette_tip_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('pipette_tip_models', 'commercial_products')
    UNION SELECT 'commercial_pipette_tip_models', 'commercial_pipette_tip_models';
-- Rejects a `commercial_pipette_tip_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_pipette_tip_models_path AFTER INSERT ON commercial_pipette_tip_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_pipette_tip_models` row its table requires.
CREATE FUNCTION require_commercial_pipette_tip_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_pipette_tip_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_pipette_tip_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_pipette_tip_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_pipette_tip_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_pipette_tip_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_pipette_tip_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_pipette_tip_models TO aps_writer;
-- Requires the `commercial_pipette_tip_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_pipette_tip_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_pipette_tip_models')
    EXECUTE FUNCTION require_commercial_pipette_tip_models_row();
-- Keeps a model from losing its `commercial_pipette_tip_models` row.
CREATE CONSTRAINT TRIGGER commercial_pipette_tip_models_kept AFTER DELETE ON commercial_pipette_tip_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_pipette_tip_models_row();

CREATE TABLE commercial_pipette_tip_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES pipette_tip_models (namespace_id, id) ON DELETE CASCADE,
    commercial_pipette_tip_model_namespace_id UUID NOT NULL,
    commercial_pipette_tip_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_pipette_tip_model_namespace_id, commercial_pipette_tip_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_pipette_tip_model_namespace_id, commercial_pipette_tip_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_pipette_tip_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_pipette_tip_model_namespace_id, commercial_pipette_tip_model_id, commercial_pipette_tip_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_pipette_tip_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_pipette_tip_lots IS 'Catalog of lot-specific commercial pipette tip models.';
COMMENT ON COLUMN commercial_pipette_tip_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_pipette_tip_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_pipette_tip_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_pipette_tip_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_pipette_tip_lots.commercial_pipette_tip_model_namespace_id IS 'Namespace of `commercial_pipette_tip_model_id`.';
COMMENT ON COLUMN commercial_pipette_tip_lots.commercial_pipette_tip_model_id IS 'Commercial pipette tip model from which this lot derives.';
COMMENT ON COLUMN commercial_pipette_tip_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_pipette_tip_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_pipette_tip_model_id`.';
COMMENT ON COLUMN commercial_pipette_tip_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_pipette_tip_lots.commercial_pipette_tip_model_archived IS 'Archive state of the row named by `commercial_pipette_tip_model_id`.';
-- Supports lookups by `commercial_pipette_tip_model_id` and the foreign key check from `commercial_pipette_tip_models`.
CREATE INDEX ON commercial_pipette_tip_lots (commercial_pipette_tip_model_namespace_id, commercial_pipette_tip_model_id);
INSERT INTO table_names (id) VALUES ('commercial_pipette_tip_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_pipette_tip_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'pipette_tip_models')
    UNION SELECT 'commercial_pipette_tip_lots', 'commercial_pipette_tip_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_pipette_tip_lots', 'commercial_pipette_tip_models');
-- Rejects a `commercial_pipette_tip_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_pipette_tip_lots_path AFTER INSERT ON commercial_pipette_tip_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_pipette_tip_lots` row its table requires.
CREATE FUNCTION require_commercial_pipette_tip_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_pipette_tip_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_pipette_tip_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_pipette_tip_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_pipette_tip_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_pipette_tip_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_pipette_tip_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_pipette_tip_lots TO aps_writer;
-- Requires the `commercial_pipette_tip_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_pipette_tip_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_pipette_tip_lots')
    EXECUTE FUNCTION require_commercial_pipette_tip_lots_row();
-- Keeps a model from losing its `commercial_pipette_tip_lots` row.
CREATE CONSTRAINT TRIGGER commercial_pipette_tip_lots_kept AFTER DELETE ON commercial_pipette_tip_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_pipette_tip_lots_row();

CREATE TABLE pipette_tips (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    pipette_tip_model_namespace_id UUID NOT NULL,
    pipette_tip_model_id UUID NOT NULL,
    pipette_tip_model_organization_namespace_id UUID NOT NULL,
    pipette_tip_model_organization_id UUID NOT NULL,
    FOREIGN KEY (pipette_tip_model_namespace_id, pipette_tip_model_id, pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id) REFERENCES pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, pipette_tip_model_namespace_id, pipette_tip_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    pipette_tip_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (pipette_tip_model_namespace_id, pipette_tip_model_id, pipette_tip_model_archived, pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id) REFERENCES pipette_tip_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE pipette_tips IS 'Physical pipette tip assets tracked in APS inventory.';
COMMENT ON COLUMN pipette_tips.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN pipette_tips.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN pipette_tips.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN pipette_tips.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN pipette_tips.pipette_tip_model_namespace_id IS 'Namespace of `pipette_tip_model_id`.';
COMMENT ON COLUMN pipette_tips.pipette_tip_model_id IS 'Pipette tip model instantiated by this physical asset.';
COMMENT ON COLUMN pipette_tips.pipette_tip_model_organization_namespace_id IS 'Namespace of `pipette_tip_model_organization_id`.';
COMMENT ON COLUMN pipette_tips.pipette_tip_model_organization_id IS 'connetto organization owning the row named by `pipette_tip_model_id`.';
COMMENT ON COLUMN pipette_tips.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN pipette_tips.pipette_tip_model_archived IS 'Archive state of the row named by `pipette_tip_model_id`.';
-- Supports lookups by `pipette_tip_model_id` and the foreign key check from `pipette_tip_models`.
CREATE INDEX ON pipette_tips (pipette_tip_model_namespace_id, pipette_tip_model_id);
INSERT INTO table_names (id) VALUES ('pipette_tips');
UPDATE table_names SET instance_table_name_id = 'pipette_tips'
    WHERE id = 'pipette_tip_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'pipette_tips'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'pipette_tips', 'pipette_tips';
-- Rejects a `pipette_tips` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER pipette_tips_path AFTER INSERT ON pipette_tips
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `pipette_tips` row its table requires.
CREATE FUNCTION require_pipette_tips_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'pipette_tips'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.pipette_tips subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'pipette_tips'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_pipette_tips_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_pipette_tips_row() FROM PUBLIC;
REVOKE ALL ON pipette_tips FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON pipette_tips TO aps_writer;
-- Requires the `pipette_tips` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER pipette_tips_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'pipette_tips')
    EXECUTE FUNCTION require_pipette_tips_row();
-- Keeps a asset from losing its `pipette_tips` row.
CREATE CONSTRAINT TRIGGER pipette_tips_kept AFTER DELETE ON pipette_tips
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_pipette_tips_row();

GRANT SELECT, INSERT ON pipette_tip_models TO authenticated, bot_installation, delegated;
ALTER TABLE pipette_tip_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE pipette_tip_models FORCE ROW LEVEL SECURITY;
CREATE POLICY pipette_tip_models_select ON pipette_tip_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pipette_tip_models_insert ON pipette_tip_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY pipette_tip_models_archived_insert ON pipette_tip_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY pipette_tip_models_blocked_select ON pipette_tip_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pipette_tip_models_blocked_insert ON pipette_tip_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_pipette_tip_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_pipette_tip_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_pipette_tip_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_pipette_tip_models_select ON commercial_pipette_tip_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_pipette_tip_models_insert ON commercial_pipette_tip_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (pipette_tip_model_namespace_id, pipette_tip_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_pipette_tip_models_archived_insert ON commercial_pipette_tip_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT pipette_tip_model_archived);
CREATE POLICY commercial_pipette_tip_models_blocked_select ON commercial_pipette_tip_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_pipette_tip_models_blocked_insert ON commercial_pipette_tip_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_pipette_tip_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_pipette_tip_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_pipette_tip_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_pipette_tip_lots_select ON commercial_pipette_tip_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_pipette_tip_lots_insert ON commercial_pipette_tip_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_pipette_tip_model_namespace_id, commercial_pipette_tip_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_pipette_tip_lots_archived_insert ON commercial_pipette_tip_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_pipette_tip_model_archived);
CREATE POLICY commercial_pipette_tip_lots_blocked_select ON commercial_pipette_tip_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_pipette_tip_lots_blocked_insert ON commercial_pipette_tip_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON pipette_tips TO authenticated, bot_installation, delegated;
ALTER TABLE pipette_tips ENABLE ROW LEVEL SECURITY;
ALTER TABLE pipette_tips FORCE ROW LEVEL SECURITY;
CREATE POLICY pipette_tips_select ON pipette_tips FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pipette_tips_insert ON pipette_tips FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (pipette_tip_model_namespace_id, pipette_tip_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pipette_tips_archived_insert ON pipette_tips AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT pipette_tip_model_archived);
CREATE POLICY pipette_tips_blocked_select ON pipette_tips AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pipette_tips_blocked_insert ON pipette_tips AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER pipette_tip_models_audit AFTER INSERT OR DELETE ON pipette_tip_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `pipette_tip_models` row in connetto's `audit_events`.
CREATE TRIGGER pipette_tip_models_update_audit AFTER UPDATE ON pipette_tip_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_pipette_tip_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_pipette_tip_models_audit AFTER INSERT OR DELETE ON commercial_pipette_tip_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_pipette_tip_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_pipette_tip_models_update_audit AFTER UPDATE ON commercial_pipette_tip_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_pipette_tip_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_pipette_tip_lots_audit AFTER INSERT OR DELETE ON commercial_pipette_tip_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_pipette_tip_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_pipette_tip_lots_update_audit AFTER UPDATE ON commercial_pipette_tip_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `pipette_tips` row in connetto's `audit_events`.
CREATE TRIGGER pipette_tips_audit AFTER INSERT OR DELETE ON pipette_tips
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `pipette_tips` row in connetto's `audit_events`.
CREATE TRIGGER pipette_tips_update_audit AFTER UPDATE ON pipette_tips
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
