-- Migration: Shared Assets / Devices / Ball Mill Machines
-- Purpose: Ball Mill Machines for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- ball_mill_machine_models
--                   +-- commercial_ball_mill_machine_models
--               +-- commercial_product_lots
--                   +-- commercial_ball_mill_machine_lots
--       +-- assets
--           +-- physical_assets
--               +-- ball_mill_machines
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE ball_mill_machine_models (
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
COMMENT ON TABLE ball_mill_machine_models IS 'Catalog of ball mill machine model definitions.';
COMMENT ON COLUMN ball_mill_machine_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN ball_mill_machine_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN ball_mill_machine_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN ball_mill_machine_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN ball_mill_machine_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('ball_mill_machine_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'ball_mill_machine_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'ball_mill_machine_models', 'ball_mill_machine_models';
-- Rejects a `ball_mill_machine_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER ball_mill_machine_models_path AFTER INSERT ON ball_mill_machine_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `ball_mill_machine_models` row its table requires.
CREATE FUNCTION require_ball_mill_machine_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'ball_mill_machine_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.ball_mill_machine_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'ball_mill_machine_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_ball_mill_machine_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_ball_mill_machine_models_row() FROM PUBLIC;
REVOKE ALL ON ball_mill_machine_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON ball_mill_machine_models TO aps_writer;
-- Requires the `ball_mill_machine_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER ball_mill_machine_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'ball_mill_machine_models')
    EXECUTE FUNCTION require_ball_mill_machine_models_row();
-- Keeps a model from losing its `ball_mill_machine_models` row.
CREATE CONSTRAINT TRIGGER ball_mill_machine_models_kept AFTER DELETE ON ball_mill_machine_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_ball_mill_machine_models_row();

CREATE TABLE commercial_ball_mill_machine_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES ball_mill_machine_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    ball_mill_machine_model_namespace_id UUID NOT NULL,
    ball_mill_machine_model_id UUID NOT NULL,
    ball_mill_machine_model_organization_namespace_id UUID NOT NULL,
    ball_mill_machine_model_organization_id UUID NOT NULL,
    FOREIGN KEY (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id, ball_mill_machine_model_organization_namespace_id, ball_mill_machine_model_organization_id) REFERENCES ball_mill_machine_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, ball_mill_machine_model_namespace_id, ball_mill_machine_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    ball_mill_machine_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id, ball_mill_machine_model_archived, ball_mill_machine_model_organization_namespace_id, ball_mill_machine_model_organization_id) REFERENCES ball_mill_machine_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_ball_mill_machine_models IS 'Catalog of commercial ball mill machine models.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.ball_mill_machine_model_namespace_id IS 'Namespace of `ball_mill_machine_model_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.ball_mill_machine_model_id IS 'Base ball-mill model represented by this commercial model.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.ball_mill_machine_model_organization_namespace_id IS 'Namespace of `ball_mill_machine_model_organization_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.ball_mill_machine_model_organization_id IS 'connetto organization owning the row named by `ball_mill_machine_model_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_ball_mill_machine_models.ball_mill_machine_model_archived IS 'Archive state of the row named by `ball_mill_machine_model_id`.';
-- Supports lookups by `ball_mill_machine_model_id` and the foreign key check from `ball_mill_machine_models`.
CREATE INDEX ON commercial_ball_mill_machine_models (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id);
INSERT INTO table_names (id) VALUES ('commercial_ball_mill_machine_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_ball_mill_machine_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('ball_mill_machine_models', 'commercial_products')
    UNION SELECT 'commercial_ball_mill_machine_models', 'commercial_ball_mill_machine_models';
-- Rejects a `commercial_ball_mill_machine_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_ball_mill_machine_models_path AFTER INSERT ON commercial_ball_mill_machine_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_ball_mill_machine_models` row its table requires.
CREATE FUNCTION require_commercial_ball_mill_machine_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_ball_mill_machine_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_ball_mill_machine_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_ball_mill_machine_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_ball_mill_machine_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_ball_mill_machine_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_ball_mill_machine_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_ball_mill_machine_models TO aps_writer;
-- Requires the `commercial_ball_mill_machine_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_ball_mill_machine_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_ball_mill_machine_models')
    EXECUTE FUNCTION require_commercial_ball_mill_machine_models_row();
-- Keeps a model from losing its `commercial_ball_mill_machine_models` row.
CREATE CONSTRAINT TRIGGER commercial_ball_mill_machine_models_kept AFTER DELETE ON commercial_ball_mill_machine_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_ball_mill_machine_models_row();

CREATE TABLE commercial_ball_mill_machine_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES ball_mill_machine_models (namespace_id, id) ON DELETE CASCADE,
    commercial_ball_mill_machine_model_namespace_id UUID NOT NULL,
    commercial_ball_mill_machine_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_ball_mill_machine_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_ball_mill_machine_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id, commercial_ball_mill_machine_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_ball_mill_machine_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_ball_mill_machine_lots IS 'Catalog of lot-specific commercial ball mill machine models.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.commercial_ball_mill_machine_model_namespace_id IS 'Namespace of `commercial_ball_mill_machine_model_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.commercial_ball_mill_machine_model_id IS 'Commercial ball-mill model from which this lot derives.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_ball_mill_machine_model_id`.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_ball_mill_machine_lots.commercial_ball_mill_machine_model_archived IS 'Archive state of the row named by `commercial_ball_mill_machine_model_id`.';
-- Supports lookups by `commercial_ball_mill_machine_model_id` and the foreign key check from `commercial_ball_mill_machine_models`.
CREATE INDEX ON commercial_ball_mill_machine_lots (commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id);
INSERT INTO table_names (id) VALUES ('commercial_ball_mill_machine_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_ball_mill_machine_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'ball_mill_machine_models')
    UNION SELECT 'commercial_ball_mill_machine_lots', 'commercial_ball_mill_machine_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_ball_mill_machine_lots', 'commercial_ball_mill_machine_models');
-- Rejects a `commercial_ball_mill_machine_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_ball_mill_machine_lots_path AFTER INSERT ON commercial_ball_mill_machine_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_ball_mill_machine_lots` row its table requires.
CREATE FUNCTION require_commercial_ball_mill_machine_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_ball_mill_machine_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_ball_mill_machine_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_ball_mill_machine_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_ball_mill_machine_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_ball_mill_machine_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_ball_mill_machine_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_ball_mill_machine_lots TO aps_writer;
-- Requires the `commercial_ball_mill_machine_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_ball_mill_machine_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_ball_mill_machine_lots')
    EXECUTE FUNCTION require_commercial_ball_mill_machine_lots_row();
-- Keeps a model from losing its `commercial_ball_mill_machine_lots` row.
CREATE CONSTRAINT TRIGGER commercial_ball_mill_machine_lots_kept AFTER DELETE ON commercial_ball_mill_machine_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_ball_mill_machine_lots_row();

CREATE TABLE ball_mill_machines (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_ball_mill_machine_lot_namespace_id UUID NOT NULL,
    commercial_ball_mill_machine_lot_id UUID NOT NULL,
    commercial_ball_mill_machine_lot_organization_namespace_id UUID NOT NULL,
    commercial_ball_mill_machine_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id, commercial_ball_mill_machine_lot_organization_namespace_id, commercial_ball_mill_machine_lot_organization_id) REFERENCES commercial_ball_mill_machine_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_ball_mill_machine_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id, commercial_ball_mill_machine_lot_archived, commercial_ball_mill_machine_lot_organization_namespace_id, commercial_ball_mill_machine_lot_organization_id) REFERENCES commercial_ball_mill_machine_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE ball_mill_machines IS 'Physical ball mill machines tracked in APS inventory.';
COMMENT ON COLUMN ball_mill_machines.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN ball_mill_machines.id IS 'Stable asset identifier inherited from `physical_assets`.';
COMMENT ON COLUMN ball_mill_machines.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN ball_mill_machines.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN ball_mill_machines.commercial_ball_mill_machine_lot_namespace_id IS 'Namespace of `commercial_ball_mill_machine_lot_id`.';
COMMENT ON COLUMN ball_mill_machines.commercial_ball_mill_machine_lot_id IS 'Commercial lot model instantiated by this physical machine.';
COMMENT ON COLUMN ball_mill_machines.commercial_ball_mill_machine_lot_organization_namespace_id IS 'Namespace of `commercial_ball_mill_machine_lot_organization_id`.';
COMMENT ON COLUMN ball_mill_machines.commercial_ball_mill_machine_lot_organization_id IS 'connetto organization owning the row named by `commercial_ball_mill_machine_lot_id`.';
COMMENT ON COLUMN ball_mill_machines.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN ball_mill_machines.commercial_ball_mill_machine_lot_archived IS 'Archive state of the row named by `commercial_ball_mill_machine_lot_id`.';
-- Supports lookups by `commercial_ball_mill_machine_lot_id` and the foreign key check from `commercial_ball_mill_machine_lots`.
CREATE INDEX ON ball_mill_machines (commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id);
INSERT INTO table_names (id) VALUES ('ball_mill_machines');
UPDATE table_names SET instance_table_name_id = 'ball_mill_machines'
    WHERE id = 'commercial_ball_mill_machine_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'ball_mill_machines'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'ball_mill_machines', 'ball_mill_machines';
-- Rejects a `ball_mill_machines` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER ball_mill_machines_path AFTER INSERT ON ball_mill_machines
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `ball_mill_machines` row its table requires.
CREATE FUNCTION require_ball_mill_machines_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'ball_mill_machines'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.ball_mill_machines subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'ball_mill_machines'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_ball_mill_machines_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_ball_mill_machines_row() FROM PUBLIC;
REVOKE ALL ON ball_mill_machines FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON ball_mill_machines TO aps_writer;
-- Requires the `ball_mill_machines` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER ball_mill_machines_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'ball_mill_machines')
    EXECUTE FUNCTION require_ball_mill_machines_row();
-- Keeps a asset from losing its `ball_mill_machines` row.
CREATE CONSTRAINT TRIGGER ball_mill_machines_kept AFTER DELETE ON ball_mill_machines
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_ball_mill_machines_row();

GRANT SELECT, INSERT ON ball_mill_machine_models TO authenticated, bot_installation, delegated;
ALTER TABLE ball_mill_machine_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE ball_mill_machine_models FORCE ROW LEVEL SECURITY;
CREATE POLICY ball_mill_machine_models_select ON ball_mill_machine_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY ball_mill_machine_models_insert ON ball_mill_machine_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY ball_mill_machine_models_archived_insert ON ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY ball_mill_machine_models_blocked_select ON ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY ball_mill_machine_models_blocked_insert ON ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_ball_mill_machine_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_ball_mill_machine_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_ball_mill_machine_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_ball_mill_machine_models_select ON commercial_ball_mill_machine_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_ball_mill_machine_models_insert ON commercial_ball_mill_machine_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((ball_mill_machine_model_organization_namespace_id, ball_mill_machine_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (ball_mill_machine_model_namespace_id, ball_mill_machine_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_ball_mill_machine_models_archived_insert ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT ball_mill_machine_model_archived);
CREATE POLICY commercial_ball_mill_machine_models_blocked_select ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_ball_mill_machine_models_blocked_insert ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_ball_mill_machine_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_ball_mill_machine_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_ball_mill_machine_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_ball_mill_machine_lots_select ON commercial_ball_mill_machine_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_ball_mill_machine_lots_insert ON commercial_ball_mill_machine_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_ball_mill_machine_model_namespace_id, commercial_ball_mill_machine_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_ball_mill_machine_lots_archived_insert ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_ball_mill_machine_model_archived);
CREATE POLICY commercial_ball_mill_machine_lots_blocked_select ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_ball_mill_machine_lots_blocked_insert ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON ball_mill_machines TO authenticated, bot_installation, delegated;
ALTER TABLE ball_mill_machines ENABLE ROW LEVEL SECURITY;
ALTER TABLE ball_mill_machines FORCE ROW LEVEL SECURITY;
CREATE POLICY ball_mill_machines_select ON ball_mill_machines FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY ball_mill_machines_insert ON ball_mill_machines FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_ball_mill_machine_lot_organization_namespace_id, commercial_ball_mill_machine_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_ball_mill_machine_lot_namespace_id, commercial_ball_mill_machine_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY ball_mill_machines_archived_insert ON ball_mill_machines AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_ball_mill_machine_lot_archived);
CREATE POLICY ball_mill_machines_blocked_select ON ball_mill_machines AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY ball_mill_machines_blocked_insert ON ball_mill_machines AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER ball_mill_machine_models_audit AFTER INSERT OR DELETE ON ball_mill_machine_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `ball_mill_machine_models` row in connetto's `audit_events`.
CREATE TRIGGER ball_mill_machine_models_update_audit AFTER UPDATE ON ball_mill_machine_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_ball_mill_machine_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_ball_mill_machine_models_audit AFTER INSERT OR DELETE ON commercial_ball_mill_machine_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_ball_mill_machine_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_ball_mill_machine_models_update_audit AFTER UPDATE ON commercial_ball_mill_machine_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_ball_mill_machine_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_ball_mill_machine_lots_audit AFTER INSERT OR DELETE ON commercial_ball_mill_machine_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_ball_mill_machine_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_ball_mill_machine_lots_update_audit AFTER UPDATE ON commercial_ball_mill_machine_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `ball_mill_machines` row in connetto's `audit_events`.
CREATE TRIGGER ball_mill_machines_audit AFTER INSERT OR DELETE ON ball_mill_machines
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `ball_mill_machines` row in connetto's `audit_events`.
CREATE TRIGGER ball_mill_machines_update_audit AFTER UPDATE ON ball_mill_machines
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
