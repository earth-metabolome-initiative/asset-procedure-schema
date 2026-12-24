-- Migration: Shared Assets / Mass Spectrometers
-- Purpose: Mass Spectrometers for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- mass_spectrometer_models
--                   +-- commercial_mass_spectrometer_models
--               +-- commercial_product_lots
--                   +-- commercial_mass_spectrometer_lots
--       +-- assets
--           +-- physical_assets
--               +-- mass_spectrometers
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE mass_spectrometer_models (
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
COMMENT ON TABLE mass_spectrometer_models IS 'Catalog of mass spectrometer model definitions.';
COMMENT ON COLUMN mass_spectrometer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN mass_spectrometer_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN mass_spectrometer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN mass_spectrometer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN mass_spectrometer_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('mass_spectrometer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'mass_spectrometer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'mass_spectrometer_models', 'mass_spectrometer_models';
-- Rejects a `mass_spectrometer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER mass_spectrometer_models_path AFTER INSERT ON mass_spectrometer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `mass_spectrometer_models` row its table requires.
CREATE FUNCTION require_mass_spectrometer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'mass_spectrometer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.mass_spectrometer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'mass_spectrometer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_mass_spectrometer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_mass_spectrometer_models_row() FROM PUBLIC;
REVOKE ALL ON mass_spectrometer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON mass_spectrometer_models TO aps_writer;
-- Requires the `mass_spectrometer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER mass_spectrometer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'mass_spectrometer_models')
    EXECUTE FUNCTION require_mass_spectrometer_models_row();
-- Keeps a model from losing its `mass_spectrometer_models` row.
CREATE CONSTRAINT TRIGGER mass_spectrometer_models_kept AFTER DELETE ON mass_spectrometer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_mass_spectrometer_models_row();

CREATE TABLE commercial_mass_spectrometer_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES mass_spectrometer_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    mass_spectrometer_model_namespace_id UUID NOT NULL,
    mass_spectrometer_model_id UUID NOT NULL,
    mass_spectrometer_model_organization_namespace_id UUID NOT NULL,
    mass_spectrometer_model_organization_id UUID NOT NULL,
    FOREIGN KEY (mass_spectrometer_model_namespace_id, mass_spectrometer_model_id, mass_spectrometer_model_organization_namespace_id, mass_spectrometer_model_organization_id) REFERENCES mass_spectrometer_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, mass_spectrometer_model_namespace_id, mass_spectrometer_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    mass_spectrometer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (mass_spectrometer_model_namespace_id, mass_spectrometer_model_id, mass_spectrometer_model_archived, mass_spectrometer_model_organization_namespace_id, mass_spectrometer_model_organization_id) REFERENCES mass_spectrometer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_mass_spectrometer_models IS 'Catalog of commercial mass spectrometer models sold by brands.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.mass_spectrometer_model_namespace_id IS 'Namespace of `mass_spectrometer_model_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.mass_spectrometer_model_id IS 'Base mass spectrometer model represented by this commercial model.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.mass_spectrometer_model_organization_namespace_id IS 'Namespace of `mass_spectrometer_model_organization_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.mass_spectrometer_model_organization_id IS 'connetto organization owning the row named by `mass_spectrometer_model_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_mass_spectrometer_models.mass_spectrometer_model_archived IS 'Archive state of the row named by `mass_spectrometer_model_id`.';
-- Supports lookups by `mass_spectrometer_model_id` and the foreign key check from `mass_spectrometer_models`.
CREATE INDEX ON commercial_mass_spectrometer_models (mass_spectrometer_model_namespace_id, mass_spectrometer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_mass_spectrometer_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_mass_spectrometer_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('mass_spectrometer_models', 'commercial_products')
    UNION SELECT 'commercial_mass_spectrometer_models', 'commercial_mass_spectrometer_models';
-- Rejects a `commercial_mass_spectrometer_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_mass_spectrometer_models_path AFTER INSERT ON commercial_mass_spectrometer_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_mass_spectrometer_models` row its table requires.
CREATE FUNCTION require_commercial_mass_spectrometer_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_mass_spectrometer_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_mass_spectrometer_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_mass_spectrometer_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_mass_spectrometer_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_mass_spectrometer_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_mass_spectrometer_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_mass_spectrometer_models TO aps_writer;
-- Requires the `commercial_mass_spectrometer_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_mass_spectrometer_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_mass_spectrometer_models')
    EXECUTE FUNCTION require_commercial_mass_spectrometer_models_row();
-- Keeps a model from losing its `commercial_mass_spectrometer_models` row.
CREATE CONSTRAINT TRIGGER commercial_mass_spectrometer_models_kept AFTER DELETE ON commercial_mass_spectrometer_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_mass_spectrometer_models_row();

CREATE TABLE commercial_mass_spectrometer_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES mass_spectrometer_models (namespace_id, id) ON DELETE CASCADE,
    commercial_mass_spectrometer_model_namespace_id UUID NOT NULL,
    commercial_mass_spectrometer_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_mass_spectrometer_model_namespace_id, commercial_mass_spectrometer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_mass_spectrometer_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_mass_spectrometer_model_namespace_id, commercial_mass_spectrometer_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_mass_spectrometer_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (commercial_mass_spectrometer_model_namespace_id, commercial_mass_spectrometer_model_id, commercial_mass_spectrometer_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_mass_spectrometer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_mass_spectrometer_lots IS 'Catalog of lot-specific commercial mass spectrometer models.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.commercial_mass_spectrometer_model_namespace_id IS 'Namespace of `commercial_mass_spectrometer_model_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.commercial_mass_spectrometer_model_id IS 'Commercial model from which this lot-level model descends.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_mass_spectrometer_model_id`.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_mass_spectrometer_lots.commercial_mass_spectrometer_model_archived IS 'Archive state of the row named by `commercial_mass_spectrometer_model_id`.';
-- Supports lookups by `commercial_mass_spectrometer_model_id` and the foreign key check from `commercial_mass_spectrometer_models`.
CREATE INDEX ON commercial_mass_spectrometer_lots (commercial_mass_spectrometer_model_namespace_id, commercial_mass_spectrometer_model_id);
INSERT INTO table_names (id) VALUES ('commercial_mass_spectrometer_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_mass_spectrometer_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'mass_spectrometer_models')
    UNION SELECT 'commercial_mass_spectrometer_lots', 'commercial_mass_spectrometer_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_mass_spectrometer_lots', 'commercial_mass_spectrometer_models');
-- Rejects a `commercial_mass_spectrometer_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_mass_spectrometer_lots_path AFTER INSERT ON commercial_mass_spectrometer_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_mass_spectrometer_lots` row its table requires.
CREATE FUNCTION require_commercial_mass_spectrometer_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_mass_spectrometer_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_mass_spectrometer_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_mass_spectrometer_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_mass_spectrometer_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_mass_spectrometer_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_mass_spectrometer_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_mass_spectrometer_lots TO aps_writer;
-- Requires the `commercial_mass_spectrometer_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_mass_spectrometer_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_mass_spectrometer_lots')
    EXECUTE FUNCTION require_commercial_mass_spectrometer_lots_row();
-- Keeps a model from losing its `commercial_mass_spectrometer_lots` row.
CREATE CONSTRAINT TRIGGER commercial_mass_spectrometer_lots_kept AFTER DELETE ON commercial_mass_spectrometer_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_mass_spectrometer_lots_row();

CREATE TABLE mass_spectrometers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    commercial_mass_spectrometer_lot_namespace_id UUID NOT NULL,
    commercial_mass_spectrometer_lot_id UUID NOT NULL,
    commercial_mass_spectrometer_lot_organization_namespace_id UUID NOT NULL,
    commercial_mass_spectrometer_lot_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_mass_spectrometer_lot_namespace_id, commercial_mass_spectrometer_lot_id, commercial_mass_spectrometer_lot_organization_namespace_id, commercial_mass_spectrometer_lot_organization_id) REFERENCES commercial_mass_spectrometer_lots (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_mass_spectrometer_lot_namespace_id, commercial_mass_spectrometer_lot_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_mass_spectrometer_lot_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_mass_spectrometer_lot_namespace_id, commercial_mass_spectrometer_lot_id, commercial_mass_spectrometer_lot_archived, commercial_mass_spectrometer_lot_organization_namespace_id, commercial_mass_spectrometer_lot_organization_id) REFERENCES commercial_mass_spectrometer_lots (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE mass_spectrometers IS 'Physical mass spectrometers tracked in APS inventory and procedures.';
COMMENT ON COLUMN mass_spectrometers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN mass_spectrometers.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN mass_spectrometers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN mass_spectrometers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN mass_spectrometers.commercial_mass_spectrometer_lot_namespace_id IS 'Namespace of `commercial_mass_spectrometer_lot_id`.';
COMMENT ON COLUMN mass_spectrometers.commercial_mass_spectrometer_lot_id IS 'Commercial lot model instantiated by this physical instrument.';
COMMENT ON COLUMN mass_spectrometers.commercial_mass_spectrometer_lot_organization_namespace_id IS 'Namespace of `commercial_mass_spectrometer_lot_organization_id`.';
COMMENT ON COLUMN mass_spectrometers.commercial_mass_spectrometer_lot_organization_id IS 'connetto organization owning the row named by `commercial_mass_spectrometer_lot_id`.';
COMMENT ON COLUMN mass_spectrometers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN mass_spectrometers.commercial_mass_spectrometer_lot_archived IS 'Archive state of the row named by `commercial_mass_spectrometer_lot_id`.';
-- Supports lookups by `commercial_mass_spectrometer_lot_id` and the foreign key check from `commercial_mass_spectrometer_lots`.
CREATE INDEX ON mass_spectrometers (commercial_mass_spectrometer_lot_namespace_id, commercial_mass_spectrometer_lot_id);
INSERT INTO table_names (id) VALUES ('mass_spectrometers');
UPDATE table_names SET instance_table_name_id = 'mass_spectrometers'
    WHERE id = 'commercial_mass_spectrometer_lots';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'mass_spectrometers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'mass_spectrometers', 'mass_spectrometers';
-- Rejects a `mass_spectrometers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER mass_spectrometers_path AFTER INSERT ON mass_spectrometers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `mass_spectrometers` row its table requires.
CREATE FUNCTION require_mass_spectrometers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'mass_spectrometers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.mass_spectrometers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'mass_spectrometers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_mass_spectrometers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_mass_spectrometers_row() FROM PUBLIC;
REVOKE ALL ON mass_spectrometers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON mass_spectrometers TO aps_writer;
-- Requires the `mass_spectrometers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER mass_spectrometers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'mass_spectrometers')
    EXECUTE FUNCTION require_mass_spectrometers_row();
-- Keeps a asset from losing its `mass_spectrometers` row.
CREATE CONSTRAINT TRIGGER mass_spectrometers_kept AFTER DELETE ON mass_spectrometers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_mass_spectrometers_row();

GRANT SELECT, INSERT ON mass_spectrometer_models TO authenticated, bot_installation, delegated;
ALTER TABLE mass_spectrometer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE mass_spectrometer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY mass_spectrometer_models_select ON mass_spectrometer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY mass_spectrometer_models_insert ON mass_spectrometer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY mass_spectrometer_models_archived_insert ON mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY mass_spectrometer_models_blocked_select ON mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY mass_spectrometer_models_blocked_insert ON mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_mass_spectrometer_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_mass_spectrometer_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_mass_spectrometer_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_mass_spectrometer_models_select ON commercial_mass_spectrometer_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_mass_spectrometer_models_insert ON commercial_mass_spectrometer_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((mass_spectrometer_model_organization_namespace_id, mass_spectrometer_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (mass_spectrometer_model_namespace_id, mass_spectrometer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_mass_spectrometer_models_archived_insert ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT mass_spectrometer_model_archived);
CREATE POLICY commercial_mass_spectrometer_models_blocked_select ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_mass_spectrometer_models_blocked_insert ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_mass_spectrometer_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_mass_spectrometer_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_mass_spectrometer_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_mass_spectrometer_lots_select ON commercial_mass_spectrometer_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_mass_spectrometer_lots_insert ON commercial_mass_spectrometer_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_mass_spectrometer_model_namespace_id, commercial_mass_spectrometer_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_mass_spectrometer_lots_archived_insert ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_mass_spectrometer_model_archived);
CREATE POLICY commercial_mass_spectrometer_lots_blocked_select ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_mass_spectrometer_lots_blocked_insert ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON mass_spectrometers TO authenticated, bot_installation, delegated;
ALTER TABLE mass_spectrometers ENABLE ROW LEVEL SECURITY;
ALTER TABLE mass_spectrometers FORCE ROW LEVEL SECURITY;
CREATE POLICY mass_spectrometers_select ON mass_spectrometers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY mass_spectrometers_insert ON mass_spectrometers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((commercial_mass_spectrometer_lot_organization_namespace_id, commercial_mass_spectrometer_lot_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_mass_spectrometer_lot_namespace_id, commercial_mass_spectrometer_lot_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY mass_spectrometers_archived_insert ON mass_spectrometers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_mass_spectrometer_lot_archived);
CREATE POLICY mass_spectrometers_blocked_select ON mass_spectrometers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY mass_spectrometers_blocked_insert ON mass_spectrometers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER mass_spectrometer_models_audit AFTER INSERT OR DELETE ON mass_spectrometer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `mass_spectrometer_models` row in connetto's `audit_events`.
CREATE TRIGGER mass_spectrometer_models_update_audit AFTER UPDATE ON mass_spectrometer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_mass_spectrometer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_mass_spectrometer_models_audit AFTER INSERT OR DELETE ON commercial_mass_spectrometer_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_mass_spectrometer_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_mass_spectrometer_models_update_audit AFTER UPDATE ON commercial_mass_spectrometer_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_mass_spectrometer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_mass_spectrometer_lots_audit AFTER INSERT OR DELETE ON commercial_mass_spectrometer_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_mass_spectrometer_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_mass_spectrometer_lots_update_audit AFTER UPDATE ON commercial_mass_spectrometer_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `mass_spectrometers` row in connetto's `audit_events`.
CREATE TRIGGER mass_spectrometers_audit AFTER INSERT OR DELETE ON mass_spectrometers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `mass_spectrometers` row in connetto's `audit_events`.
CREATE TRIGGER mass_spectrometers_update_audit AFTER UPDATE ON mass_spectrometers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
