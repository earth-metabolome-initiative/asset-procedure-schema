-- Migration: Shared Assets / Marking Assets / Markers
-- Purpose: Markers for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- marker_models
--                   +-- commercial_marker_models
--               +-- commercial_product_lots
--                   +-- commercial_marker_lots
--       +-- assets
--           +-- physical_assets
--               +-- markers
-- Commercial tables decision: Vendor models and lots provide purchase traceability.

CREATE TABLE marker_models (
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
COMMENT ON TABLE marker_models IS 'Catalog of marker model definitions.';
COMMENT ON COLUMN marker_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN marker_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN marker_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN marker_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN marker_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('marker_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'marker_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'marker_models', 'marker_models';
-- Rejects a `marker_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER marker_models_path AFTER INSERT ON marker_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `marker_models` row its table requires.
CREATE FUNCTION require_marker_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'marker_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.marker_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'marker_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_marker_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_marker_models_row() FROM PUBLIC;
REVOKE ALL ON marker_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON marker_models TO aps_writer;
-- Requires the `marker_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER marker_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'marker_models')
    EXECUTE FUNCTION require_marker_models_row();
-- Keeps a model from losing its `marker_models` row.
CREATE CONSTRAINT TRIGGER marker_models_kept AFTER DELETE ON marker_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_marker_models_row();

CREATE TABLE commercial_marker_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES marker_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    marker_model_namespace_id UUID NOT NULL,
    marker_model_id UUID NOT NULL,
    marker_model_organization_namespace_id UUID NOT NULL,
    marker_model_organization_id UUID NOT NULL,
    FOREIGN KEY (marker_model_namespace_id, marker_model_id, marker_model_organization_namespace_id, marker_model_organization_id) REFERENCES marker_models (namespace_id, id, organization_namespace_id, organization_id) ON DELETE RESTRICT,
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_products (namespace_id, id) ON DELETE CASCADE,
    FOREIGN KEY (namespace_id, id, marker_model_namespace_id, marker_model_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    marker_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (marker_model_namespace_id, marker_model_id, marker_model_archived, marker_model_organization_namespace_id, marker_model_organization_id) REFERENCES marker_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_marker_models IS 'Catalog of commercial marker models.';
COMMENT ON COLUMN commercial_marker_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_marker_models.id IS 'Stable commercial model identifier shared with parent model tables.';
COMMENT ON COLUMN commercial_marker_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_marker_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_marker_models.marker_model_namespace_id IS 'Namespace of `marker_model_id`.';
COMMENT ON COLUMN commercial_marker_models.marker_model_id IS 'Base marker model represented by this commercial model.';
COMMENT ON COLUMN commercial_marker_models.marker_model_organization_namespace_id IS 'Namespace of `marker_model_organization_id`.';
COMMENT ON COLUMN commercial_marker_models.marker_model_organization_id IS 'connetto organization owning the row named by `marker_model_id`.';
COMMENT ON COLUMN commercial_marker_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_marker_models.marker_model_archived IS 'Archive state of the row named by `marker_model_id`.';
-- Supports lookups by `marker_model_id` and the foreign key check from `marker_models`.
CREATE INDEX ON commercial_marker_models (marker_model_namespace_id, marker_model_id);
INSERT INTO table_names (id) VALUES ('commercial_marker_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_marker_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('marker_models', 'commercial_products')
    UNION SELECT 'commercial_marker_models', 'commercial_marker_models';
-- Rejects a `commercial_marker_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_marker_models_path AFTER INSERT ON commercial_marker_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_marker_models` row its table requires.
CREATE FUNCTION require_commercial_marker_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_marker_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_marker_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_marker_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_marker_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_marker_models_row() FROM PUBLIC;
REVOKE ALL ON commercial_marker_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_marker_models TO aps_writer;
-- Requires the `commercial_marker_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_marker_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_marker_models')
    EXECUTE FUNCTION require_commercial_marker_models_row();
-- Keeps a model from losing its `commercial_marker_models` row.
CREATE CONSTRAINT TRIGGER commercial_marker_models_kept AFTER DELETE ON commercial_marker_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_marker_models_row();

CREATE TABLE commercial_marker_lots (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES commercial_product_lots (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    FOREIGN KEY (namespace_id, id) REFERENCES marker_models (namespace_id, id) ON DELETE CASCADE,
    commercial_marker_model_namespace_id UUID NOT NULL,
    commercial_marker_model_id UUID NOT NULL,
    parent_model_organization_namespace_id UUID NOT NULL,
    parent_model_organization_id UUID NOT NULL,
    FOREIGN KEY (commercial_marker_model_namespace_id, commercial_marker_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_marker_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, commercial_marker_model_namespace_id, commercial_marker_model_id, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES asset_models (namespace_id, id, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    commercial_marker_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (commercial_marker_model_namespace_id, commercial_marker_model_id, commercial_marker_model_archived, parent_model_organization_namespace_id, parent_model_organization_id) REFERENCES commercial_marker_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE commercial_marker_lots IS 'Catalog of lot-specific commercial marker models.';
COMMENT ON COLUMN commercial_marker_lots.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN commercial_marker_lots.id IS 'Stable lot-model identifier shared with parent lot/model tables.';
COMMENT ON COLUMN commercial_marker_lots.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN commercial_marker_lots.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN commercial_marker_lots.commercial_marker_model_namespace_id IS 'Namespace of `commercial_marker_model_id`.';
COMMENT ON COLUMN commercial_marker_lots.commercial_marker_model_id IS 'Commercial marker model from which this lot derives.';
COMMENT ON COLUMN commercial_marker_lots.parent_model_organization_namespace_id IS 'Namespace of `parent_model_organization_id`.';
COMMENT ON COLUMN commercial_marker_lots.parent_model_organization_id IS 'connetto organization owning the row named by `commercial_marker_model_id`.';
COMMENT ON COLUMN commercial_marker_lots.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN commercial_marker_lots.commercial_marker_model_archived IS 'Archive state of the row named by `commercial_marker_model_id`.';
-- Supports lookups by `commercial_marker_model_id` and the foreign key check from `commercial_marker_models`.
CREATE INDEX ON commercial_marker_lots (commercial_marker_model_namespace_id, commercial_marker_model_id);
INSERT INTO table_names (id) VALUES ('commercial_marker_lots');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'commercial_marker_lots'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('commercial_product_lots', 'marker_models')
    UNION SELECT 'commercial_marker_lots', 'commercial_marker_lots';
INSERT INTO table_name_admitted_parents (table_name_id, parent_table_name_id)
    VALUES ('commercial_marker_lots', 'commercial_marker_models');
-- Rejects a `commercial_marker_lots` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER commercial_marker_lots_path AFTER INSERT ON commercial_marker_lots
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `commercial_marker_lots` row its table requires.
CREATE FUNCTION require_commercial_marker_lots_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'commercial_marker_lots'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.commercial_marker_lots subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'commercial_marker_lots'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_commercial_marker_lots_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_commercial_marker_lots_row() FROM PUBLIC;
REVOKE ALL ON commercial_marker_lots FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON commercial_marker_lots TO aps_writer;
-- Requires the `commercial_marker_lots` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER commercial_marker_lots_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'commercial_marker_lots')
    EXECUTE FUNCTION require_commercial_marker_lots_row();
-- Keeps a model from losing its `commercial_marker_lots` row.
CREATE CONSTRAINT TRIGGER commercial_marker_lots_kept AFTER DELETE ON commercial_marker_lots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_commercial_marker_lots_row();

CREATE TABLE markers (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    marker_model_namespace_id UUID NOT NULL,
    marker_model_id UUID NOT NULL,
    marker_model_organization_namespace_id UUID NOT NULL,
    marker_model_organization_id UUID NOT NULL,
    FOREIGN KEY (marker_model_namespace_id, marker_model_id, marker_model_organization_namespace_id, marker_model_organization_id) REFERENCES marker_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, marker_model_namespace_id, marker_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    marker_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (marker_model_namespace_id, marker_model_id, marker_model_archived, marker_model_organization_namespace_id, marker_model_organization_id) REFERENCES marker_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE markers IS 'Physical markers tracked in APS inventory.';
COMMENT ON COLUMN markers.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN markers.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN markers.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN markers.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN markers.marker_model_namespace_id IS 'Namespace of `marker_model_id`.';
COMMENT ON COLUMN markers.marker_model_id IS 'Marker model instantiated by this physical asset.';
COMMENT ON COLUMN markers.marker_model_organization_namespace_id IS 'Namespace of `marker_model_organization_id`.';
COMMENT ON COLUMN markers.marker_model_organization_id IS 'connetto organization owning the row named by `marker_model_id`.';
COMMENT ON COLUMN markers.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN markers.marker_model_archived IS 'Archive state of the row named by `marker_model_id`.';
-- Supports lookups by `marker_model_id` and the foreign key check from `marker_models`.
CREATE INDEX ON markers (marker_model_namespace_id, marker_model_id);
INSERT INTO table_names (id) VALUES ('markers');
UPDATE table_names SET instance_table_name_id = 'markers'
    WHERE id = 'marker_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'markers'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'markers', 'markers';
-- Rejects a `markers` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER markers_path AFTER INSERT ON markers
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `markers` row its table requires.
CREATE FUNCTION require_markers_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'markers'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.markers subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'markers'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_markers_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_markers_row() FROM PUBLIC;
REVOKE ALL ON markers FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON markers TO aps_writer;
-- Requires the `markers` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER markers_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'markers')
    EXECUTE FUNCTION require_markers_row();
-- Keeps a asset from losing its `markers` row.
CREATE CONSTRAINT TRIGGER markers_kept AFTER DELETE ON markers
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_markers_row();

GRANT SELECT, INSERT ON marker_models TO authenticated, bot_installation, delegated;
ALTER TABLE marker_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE marker_models FORCE ROW LEVEL SECURITY;
CREATE POLICY marker_models_select ON marker_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY marker_models_insert ON marker_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY marker_models_archived_insert ON marker_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY marker_models_blocked_select ON marker_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY marker_models_blocked_insert ON marker_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_marker_models TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_marker_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_marker_models FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_marker_models_select ON commercial_marker_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_marker_models_insert ON commercial_marker_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((marker_model_organization_namespace_id, marker_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (marker_model_namespace_id, marker_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_marker_models_archived_insert ON commercial_marker_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT marker_model_archived);
CREATE POLICY commercial_marker_models_blocked_select ON commercial_marker_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_marker_models_blocked_insert ON commercial_marker_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON commercial_marker_lots TO authenticated, bot_installation, delegated;
ALTER TABLE commercial_marker_lots ENABLE ROW LEVEL SECURITY;
ALTER TABLE commercial_marker_lots FORCE ROW LEVEL SECURITY;
CREATE POLICY commercial_marker_lots_select ON commercial_marker_lots FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_marker_lots_insert ON commercial_marker_lots FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((parent_model_organization_namespace_id, parent_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (commercial_marker_model_namespace_id, commercial_marker_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY commercial_marker_lots_archived_insert ON commercial_marker_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT commercial_marker_model_archived);
CREATE POLICY commercial_marker_lots_blocked_select ON commercial_marker_lots AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY commercial_marker_lots_blocked_insert ON commercial_marker_lots AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON markers TO authenticated, bot_installation, delegated;
ALTER TABLE markers ENABLE ROW LEVEL SECURITY;
ALTER TABLE markers FORCE ROW LEVEL SECURITY;
CREATE POLICY markers_select ON markers FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY markers_insert ON markers FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((marker_model_organization_namespace_id, marker_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (marker_model_namespace_id, marker_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY markers_archived_insert ON markers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT marker_model_archived);
CREATE POLICY markers_blocked_select ON markers AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY markers_blocked_insert ON markers AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER marker_models_audit AFTER INSERT OR DELETE ON marker_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `marker_models` row in connetto's `audit_events`.
CREATE TRIGGER marker_models_update_audit AFTER UPDATE ON marker_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_marker_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_marker_models_audit AFTER INSERT OR DELETE ON commercial_marker_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_marker_models` row in connetto's `audit_events`.
CREATE TRIGGER commercial_marker_models_update_audit AFTER UPDATE ON commercial_marker_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `commercial_marker_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_marker_lots_audit AFTER INSERT OR DELETE ON commercial_marker_lots
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `commercial_marker_lots` row in connetto's `audit_events`.
CREATE TRIGGER commercial_marker_lots_update_audit AFTER UPDATE ON commercial_marker_lots
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `markers` row in connetto's `audit_events`.
CREATE TRIGGER markers_audit AFTER INSERT OR DELETE ON markers
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `markers` row in connetto's `audit_events`.
CREATE TRIGGER markers_update_audit AFTER UPDATE ON markers
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
