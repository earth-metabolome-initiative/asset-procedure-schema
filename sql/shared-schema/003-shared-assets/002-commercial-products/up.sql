-- Migration: Shared Assets / Commercial Products
-- Purpose: Commercial Products for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- commercial_products
--           +-- physical_asset_models
--               +-- commercial_product_lots
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE commercial_products (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    brand_namespace_id UUID NOT NULL,
    brand_id UUID NOT NULL,
    brand_organization_namespace_id UUID NOT NULL,
    brand_organization_id UUID NOT NULL,
    FOREIGN KEY (brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id) REFERENCES brands (namespace_id, id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    brand_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (brand_namespace_id, brand_id, brand_archived, brand_organization_namespace_id, brand_organization_id) REFERENCES brands (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_products IS 'Catalog of branded product models that extend APS asset models.';
COMMENT ON COLUMN commercial_products.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_products.id IS 'Stable model identifier inherited from `asset_models`.';
COMMENT ON COLUMN commercial_products.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_products.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_products.brand_namespace_id IS 'Namespace of `brand_id`.';
COMMENT ON COLUMN commercial_products.brand_id IS 'Brand responsible for manufacturing or distributing this product model.';
COMMENT ON COLUMN commercial_products.brand_organization_namespace_id IS 'Namespace of `brand_organization_id`.';
COMMENT ON COLUMN commercial_products.brand_organization_id IS 'connetto organization owning the row named by `brand_id`.';
COMMENT ON COLUMN commercial_products.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_products.brand_archived IS 'Archive state of the row named by `brand_id`.';
-- Supports lookups by `brand_id` and the foreign key check from `brands`.
CREATE INDEX ON commercial_products (brand_namespace_id, brand_id);
INSERT INTO table_names (id) VALUES ('commercial_products');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_products'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('asset_models')
    UNION SELECT 'commercial_products', 'commercial_products';
-- Rejects a `commercial_products` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_products_path AFTER INSERT ON commercial_products
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_products` row its table requires.
CREATE FUNCTION require_commercial_products_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_products'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_products subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_products'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_products_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_products_row() FROM PUBLIC;
REVOKE ALL ON commercial_products FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_products TO aps_writer;
-- Requires the `commercial_products` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_products_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_products')
    EXECUTE FUNCTION require_commercial_products_row();
-- Keeps a model from losing its `commercial_products` row.
CREATE CONSTRAINT TRIGGER commercial_products_kept AFTER DELETE ON commercial_products
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_products_row();

CREATE TABLE commercial_product_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    project_namespace_id UUID NOT NULL,
    project_id UUID NOT NULL,
    lot TEXT NOT NULL CHECK (lot <> '' AND length(lot) <= 255),
    product_model_namespace_id UUID NOT NULL,
    product_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (product_model_namespace_id, product_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_products (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    UNIQUE (project_namespace_id, project_id, lot, product_model_namespace_id, product_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, product_model_namespace_id, product_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, project_namespace_id, project_id) REFERENCES resources (namespace_id, id, parent_namespace_id, parent_id) ON UPDATE CASCADE ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    kind authz.resource_kind NOT NULL DEFAULT 'ownable' CHECK (kind = 'ownable'::authz.resource_kind),
    product_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (product_model_namespace_id, product_model_id, product_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_products (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, kind, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, kind, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_product_lots IS 'Catalog of lot-level model variants under a commercial product model.';
COMMENT ON COLUMN commercial_product_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_product_lots.id IS 'Stable lot-model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN commercial_product_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_product_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_product_lots.project_namespace_id IS 'Namespace of `project_id`.';
COMMENT ON COLUMN commercial_product_lots.project_id IS 'connetto project holding the lot, kept equal to its ownable''s.';
COMMENT ON COLUMN commercial_product_lots.lot IS 'Manufacturer or supplier lot label.';
COMMENT ON COLUMN commercial_product_lots.product_model_namespace_id IS 'Namespace of `product_model_id`.';
COMMENT ON COLUMN commercial_product_lots.product_model_id IS 'Commercial product model associated with this lot.';
COMMENT ON COLUMN commercial_product_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_product_lots.parent_model_organization_id IS 'connetto organization owning the row named by `product_model_id`.';
COMMENT ON COLUMN commercial_product_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_product_lots.kind IS 'Resource kind fixed to `''ownable''`.';
COMMENT ON COLUMN commercial_product_lots.product_model_archived IS 'Archive state of the row named by `product_model_id`.';
-- Supports lookups by `product_model_id` and the foreign key check from `commercial_products`.
CREATE INDEX ON commercial_product_lots (product_model_namespace_id, product_model_id);
INSERT INTO table_names (id) VALUES ('commercial_product_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_product_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'commercial_product_lots', 'commercial_product_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_product_lots', 'commercial_products');
-- Rejects a `commercial_product_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_product_lots_path AFTER INSERT ON commercial_product_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_product_lots` row its table requires.
CREATE FUNCTION require_commercial_product_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_product_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_product_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_product_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_product_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_product_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_product_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_product_lots TO aps_writer;
-- Requires the `commercial_product_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_product_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_product_lots')
    EXECUTE FUNCTION require_commercial_product_lots_row();
-- Keeps a model from losing its `commercial_product_lots` row.
CREATE CONSTRAINT TRIGGER commercial_product_lots_kept AFTER DELETE ON commercial_product_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_product_lots_row();

GRANT SELECT, INSERT, UPDATE (brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id) ON commercial_products TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_products ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_products FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_products_select ON commercial_products FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_products_insert ON commercial_products FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((brand_organization_namespace_id, brand_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (brand_namespace_id, brand_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_products_update ON commercial_products FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((brand_organization_namespace_id, brand_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (brand_namespace_id, brand_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_products_archived_insert ON commercial_products AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT brand_archived);
CREATE POLICY commercial_products_archived_update ON commercial_products AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived AND NOT brand_archived);
CREATE POLICY commercial_products_blocked_select ON commercial_products AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_products_blocked_insert ON commercial_products AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_products_blocked_update ON commercial_products AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT, UPDATE (lot) ON commercial_product_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_product_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_product_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_product_lots_select ON commercial_product_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        OR ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_product_lots_insert ON commercial_product_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (product_model_namespace_id, product_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_product_lots_update ON commercial_product_lots FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((organization_namespace_id, organization_id, 'project'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (project_namespace_id, project_id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY commercial_product_lots_archived_insert ON commercial_product_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT product_model_archived);
CREATE POLICY commercial_product_lots_archived_update ON commercial_product_lots AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY commercial_product_lots_blocked_select ON commercial_product_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_product_lots_blocked_insert ON commercial_product_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_product_lots_blocked_update ON commercial_product_lots AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER commercial_products_audit AFTER INSERT OR DELETE ON commercial_products
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_products` row in connetto's `audit_events`.
CREATE TRIGGER commercial_products_update_audit AFTER UPDATE ON commercial_products
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_product_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_product_lots_audit AFTER INSERT OR DELETE ON commercial_product_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_product_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_product_lots_update_audit AFTER UPDATE ON commercial_product_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Clears the archive flag a product copied from its previous brand.
CREATE FUNCTION reset_brand_archived() RETURNS TRIGGER
LANGUAGE plpgsql SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    NEW.brand_archived := FALSE;
    RETURN NEW;
END;
$$;
ALTER FUNCTION reset_brand_archived() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION reset_brand_archived() FROM PUBLIC;
-- Lets a product that names another brand start from that brand's state.
CREATE TRIGGER commercial_products_brand_archive_reset BEFORE UPDATE OF brand_namespace_id, brand_id ON commercial_products
    FOR EACH ROW WHEN (OLD.brand_namespace_id IS DISTINCT FROM NEW.brand_namespace_id OR OLD.brand_id IS DISTINCT FROM NEW.brand_id) EXECUTE FUNCTION reset_brand_archived();
