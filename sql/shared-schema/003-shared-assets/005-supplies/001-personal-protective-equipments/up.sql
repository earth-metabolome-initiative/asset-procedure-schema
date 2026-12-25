-- Migration: Shared Assets / Supplies / Personal Protective Equipment
-- Purpose: Personal Protective Equipment for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- personal_protective_equipment_models
--                   +-- commercial_personal_protective_equipment_models
--               +-- commercial_product_lots
--                   +-- commercial_personal_protective_equipment_lots
--       +-- assets
--           +-- physical_assets
--               +-- personal_protective_equipments
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE personal_protective_equipment_models (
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
COMMENT ON TABLE personal_protective_equipment_models IS 'Catalog of personal protective equipment model definitions.';
COMMENT ON COLUMN personal_protective_equipment_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN personal_protective_equipment_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN personal_protective_equipment_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN personal_protective_equipment_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN personal_protective_equipment_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('personal_protective_equipment_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'personal_protective_equipment_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'personal_protective_equipment_models', 'personal_protective_equipment_models';
-- Rejects a `personal_protective_equipment_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER personal_protective_equipment_models_path AFTER INSERT ON personal_protective_equipment_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `personal_protective_equipment_models` row its table requires.
CREATE FUNCTION require_personal_protective_equipment_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'personal_protective_equipment_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.personal_protective_equipment_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'personal_protective_equipment_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_personal_protective_equipment_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_personal_protective_equipment_models_row() FROM PUBLIC;
REVOKE ALL ON personal_protective_equipment_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON personal_protective_equipment_models TO aps_writer;
-- Requires the `personal_protective_equipment_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER personal_protective_equipment_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'personal_protective_equipment_models')
    EXECUTE FUNCTION require_personal_protective_equipment_models_row();
-- Keeps a model from losing its `personal_protective_equipment_models` row.
CREATE CONSTRAINT TRIGGER personal_protective_equipment_models_kept AFTER DELETE ON personal_protective_equipment_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_personal_protective_equipment_models_row();

CREATE TABLE commercial_personal_protective_equipment_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES personal_protective_equipment_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    personal_protective_equipment_model_namespace_id UUID NOT NULL,
    personal_protective_equipment_model_id UUID NOT NULL,
    personal_protective_equipment_model_organization_namespace_id UUID NOT NULL,
    personal_protective_equipment_model_organization_id UUID NOT NULL,
    FOREIGN KEY (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id, personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id) REFERENCES personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    personal_protective_equipment_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id, personal_protective_equipment_model_archived, personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id) REFERENCES personal_protective_equipment_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_personal_protective_equipment_models IS 'Catalog of commercial personal protective equipment models.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.personal_protective_equipment_model_namespace_id IS 'Namespace of `personal_protective_equipment_model_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.personal_protective_equipment_model_id IS 'Base PPE model represented by this commercial model.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.personal_protective_equipment_model_organization_namespace_id IS 'Namespace of `personal_protective_equipment_model_organization_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.personal_protective_equipment_model_organization_id IS 'connetto organization owning the row named by `personal_protective_equipment_model_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_personal_protective_equipment_models.personal_protective_equipment_model_archived IS 'Archive state of the row named by `personal_protective_equipment_model_id`.';
-- Supports lookups by `personal_protective_equipment_model_id` and the foreign key check from `personal_protective_equipment_models`.
CREATE INDEX ON commercial_personal_protective_equipment_models (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id);
INSERT INTO table_names (id) VALUES ('commercial_personal_protective_equipment_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_personal_protective_equipment_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('personal_protective_equipment_models', 'commercial_products')
    UNION SELECT 'commercial_personal_protective_equipment_models', 'commercial_personal_protective_equipment_models';
-- Rejects a `commercial_personal_protective_equipment_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_personal_protective_equipment_models_path AFTER INSERT ON commercial_personal_protective_equipment_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_personal_protective_equipment_models` row its table requires.
CREATE FUNCTION require_commercial_personal_protective_equipment_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_personal_protective_equipment_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_personal_protective_equipment_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_personal_protective_equipment_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_personal_protective_equipment_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_personal_protective_equipment_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_personal_protective_equipment_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_personal_protective_equipment_models TO aps_writer;
-- Requires the `commercial_personal_protective_equipment_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_personal_protective_equipment_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_personal_protective_equipment_models')
    EXECUTE FUNCTION require_commercial_personal_protective_equipment_models_row();
-- Keeps a model from losing its `commercial_personal_protective_equipment_models` row.
CREATE CONSTRAINT TRIGGER commercial_personal_protective_equipment_models_kept AFTER DELETE ON commercial_personal_protective_equipment_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_personal_protective_equipment_models_row();

CREATE TABLE commercial_personal_protective_equipment_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES personal_protective_equipment_models (namespace_id, id) ON DELETE CASCADE,
    commercial_personal_protective_equipment_model_namespace_id UUID NOT NULL,
    commercial_personal_protective_equipment_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_personal_protective_equipment_model_namespace_id, commercial_personal_protective_equipment_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_personal_protective_equipment_model_namespace_id, commercial_personal_protective_equipment_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_personal_protective_equipment_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_personal_protective_equipment_model_namespace_id, commercial_personal_protective_equipment_model_id, commercial_personal_protective_equipment_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_personal_protective_equipment_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_personal_protective_equipment_lots IS 'Catalog of lot-specific commercial personal protective equipment models.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.commercial_personal_protective_equipment_model_namespace_id IS 'Namespace of `commercial_personal_protective_equipment_model_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.commercial_personal_protective_equipment_model_id IS 'Commercial PPE model from which this lot derives.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_personal_protective_equipment_model_id`.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_personal_protective_equipment_lots.commercial_personal_protective_equipment_model_archived IS 'Archive state of the row named by `commercial_personal_protective_equipment_model_id`.';
-- Supports lookups by `commercial_personal_protective_equipment_model_id` and the foreign key check from `commercial_personal_protective_equipment_models`.
CREATE INDEX ON commercial_personal_protective_equipment_lots (commercial_personal_protective_equipment_model_namespace_id, commercial_personal_protective_equipment_model_id);
INSERT INTO table_names (id) VALUES ('commercial_personal_protective_equipment_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_personal_protective_equipment_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'personal_protective_equipment_models')
    UNION SELECT 'commercial_personal_protective_equipment_lots', 'commercial_personal_protective_equipment_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_personal_protective_equipment_lots', 'commercial_personal_protective_equipment_models');
-- Rejects a `commercial_personal_protective_equipment_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_personal_protective_equipment_lots_path AFTER INSERT ON commercial_personal_protective_equipment_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_personal_protective_equipment_lots` row its table requires.
CREATE FUNCTION require_commercial_personal_protective_equipment_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_personal_protective_equipment_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_personal_protective_equipment_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_personal_protective_equipment_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_personal_protective_equipment_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_personal_protective_equipment_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_personal_protective_equipment_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_personal_protective_equipment_lots TO aps_writer;
-- Requires the `commercial_personal_protective_equipment_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_personal_protective_equipment_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_personal_protective_equipment_lots')
    EXECUTE FUNCTION require_commercial_personal_protective_equipment_lots_row();
-- Keeps a model from losing its `commercial_personal_protective_equipment_lots` row.
CREATE CONSTRAINT TRIGGER commercial_personal_protective_equipment_lots_kept AFTER DELETE ON commercial_personal_protective_equipment_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_personal_protective_equipment_lots_row();

CREATE TABLE personal_protective_equipments (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    personal_protective_equipment_model_namespace_id UUID NOT NULL,
    personal_protective_equipment_model_id UUID NOT NULL,
    personal_protective_equipment_model_organization_namespace_id UUID NOT NULL,
    personal_protective_equipment_model_organization_id UUID NOT NULL,
    FOREIGN KEY (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id, personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id) REFERENCES personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    personal_protective_equipment_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id, personal_protective_equipment_model_archived, personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id) REFERENCES personal_protective_equipment_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE personal_protective_equipments IS 'Physical personal protective equipment assets tracked in APS inventory.';
COMMENT ON COLUMN personal_protective_equipments.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN personal_protective_equipments.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN personal_protective_equipments.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN personal_protective_equipments.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN personal_protective_equipments.personal_protective_equipment_model_namespace_id IS 'Namespace of `personal_protective_equipment_model_id`.';
COMMENT ON COLUMN personal_protective_equipments.personal_protective_equipment_model_id IS 'PPE model instantiated by this physical asset.';
COMMENT ON COLUMN personal_protective_equipments.personal_protective_equipment_model_organization_namespace_id IS 'Namespace of `personal_protective_equipment_model_organization_id`.';
COMMENT ON COLUMN personal_protective_equipments.personal_protective_equipment_model_organization_id IS 'connetto organization owning the row named by `personal_protective_equipment_model_id`.';
COMMENT ON COLUMN personal_protective_equipments.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN personal_protective_equipments.personal_protective_equipment_model_archived IS 'Archive state of the row named by `personal_protective_equipment_model_id`.';
-- Supports lookups by `personal_protective_equipment_model_id` and the foreign key check from `personal_protective_equipment_models`.
CREATE INDEX ON personal_protective_equipments (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id);
INSERT INTO table_names (id) VALUES ('personal_protective_equipments');
UPDATE table_names SET instance_table_name_id = 'personal_protective_equipments'
    WHERE id = 'personal_protective_equipment_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'personal_protective_equipments'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'personal_protective_equipments', 'personal_protective_equipments';
-- Rejects a `personal_protective_equipments` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER personal_protective_equipments_path AFTER INSERT ON personal_protective_equipments
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `personal_protective_equipments` row its table requires.
CREATE FUNCTION require_personal_protective_equipments_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'personal_protective_equipments'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.personal_protective_equipments subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'personal_protective_equipments'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_personal_protective_equipments_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_personal_protective_equipments_row() FROM PUBLIC;
REVOKE ALL ON personal_protective_equipments FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON personal_protective_equipments TO aps_writer;
-- Requires the `personal_protective_equipments` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER personal_protective_equipments_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'personal_protective_equipments')
    EXECUTE FUNCTION require_personal_protective_equipments_row();
-- Keeps a asset from losing its `personal_protective_equipments` row.
CREATE CONSTRAINT TRIGGER personal_protective_equipments_kept AFTER DELETE ON personal_protective_equipments
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_personal_protective_equipments_row();

GRANT SELECT, INSERT ON personal_protective_equipment_models TO authenticated, bot_installation, delegated;
ALTER TABLE personal_protective_equipment_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE personal_protective_equipment_models FORCE ROW LEVEL SECURITY;
CREATE POLICY personal_protective_equipment_models_select ON personal_protective_equipment_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY personal_protective_equipment_models_insert ON personal_protective_equipment_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY personal_protective_equipment_models_archived_insert ON personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY personal_protective_equipment_models_blocked_select ON personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY personal_protective_equipment_models_blocked_insert ON personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_personal_protective_equipment_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_personal_protective_equipment_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_personal_protective_equipment_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_personal_protective_equipment_models_select ON commercial_personal_protective_equipment_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_personal_protective_equipment_models_insert ON commercial_personal_protective_equipment_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_personal_protective_equipment_models_archived_insert ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT personal_protective_equipment_model_archived);
CREATE POLICY commercial_personal_protective_equipment_models_blocked_select ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_personal_protective_equipment_models_blocked_insert ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_personal_protective_equipment_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_personal_protective_equipment_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_personal_protective_equipment_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_personal_protective_equipment_lots_select ON commercial_personal_protective_equipment_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_personal_protective_equipment_lots_insert ON commercial_personal_protective_equipment_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_personal_protective_equipment_model_namespace_id, commercial_personal_protective_equipment_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_personal_protective_equipment_lots_archived_insert ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_personal_protective_equipment_model_archived);
CREATE POLICY commercial_personal_protective_equipment_lots_blocked_select ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_personal_protective_equipment_lots_blocked_insert ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON personal_protective_equipments TO authenticated, bot_installation, delegated;
ALTER TABLE personal_protective_equipments ENABLE ROW LEVEL SECURITY;
ALTER TABLE personal_protective_equipments FORCE ROW LEVEL SECURITY;
CREATE POLICY personal_protective_equipments_select ON personal_protective_equipments FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY personal_protective_equipments_insert ON personal_protective_equipments FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY personal_protective_equipments_archived_insert ON personal_protective_equipments AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT personal_protective_equipment_model_archived);
CREATE POLICY personal_protective_equipments_blocked_select ON personal_protective_equipments AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY personal_protective_equipments_blocked_insert ON personal_protective_equipments AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER personal_protective_equipment_models_audit AFTER INSERT OR DELETE ON personal_protective_equipment_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `personal_protective_equipment_models` row in connetto's `audit_events`.
CREATE TRIGGER personal_protective_equipment_models_update_audit AFTER UPDATE ON personal_protective_equipment_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_personal_protective_equipment_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_personal_protective_equipment_models_audit AFTER INSERT OR DELETE ON commercial_personal_protective_equipment_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_personal_protective_equipment_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_personal_protective_equipment_models_update_audit AFTER UPDATE ON commercial_personal_protective_equipment_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_personal_protective_equipment_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_personal_protective_equipment_lots_audit AFTER INSERT OR DELETE ON commercial_personal_protective_equipment_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_personal_protective_equipment_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_personal_protective_equipment_lots_update_audit AFTER UPDATE ON commercial_personal_protective_equipment_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `personal_protective_equipments` row in connetto's `audit_events`.
CREATE TRIGGER personal_protective_equipments_audit AFTER INSERT OR DELETE ON personal_protective_equipments
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `personal_protective_equipments` row in connetto's `audit_events`.
CREATE TRIGGER personal_protective_equipments_update_audit AFTER UPDATE ON personal_protective_equipments
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
