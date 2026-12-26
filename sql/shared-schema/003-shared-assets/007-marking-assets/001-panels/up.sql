-- Migration: Shared Assets / Marking Assets / Panels
-- Purpose: Panels for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- panel_models
--       +-- assets
--           +-- physical_assets
--               +-- panels
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE panel_models (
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
COMMENT ON TABLE panel_models IS 'Catalog of panel model definitions.';
COMMENT ON COLUMN panel_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN panel_models.id IS 'Stable model identifier inherited from physical_asset_models.';
COMMENT ON COLUMN panel_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN panel_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN panel_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('panel_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'panel_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'panel_models', 'panel_models';
-- Rejects a `panel_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER panel_models_path AFTER INSERT ON panel_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `panel_models` row its table requires.
CREATE FUNCTION require_panel_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'panel_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.panel_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'panel_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_panel_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_panel_models_row() FROM PUBLIC;
REVOKE ALL ON panel_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON panel_models TO aps_writer;
-- Requires the `panel_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER panel_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'panel_models')
    EXECUTE FUNCTION require_panel_models_row();
-- Keeps a model from losing its `panel_models` row.
CREATE CONSTRAINT TRIGGER panel_models_kept AFTER DELETE ON panel_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_panel_models_row();

CREATE TABLE panels (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    panel_model_namespace_id UUID NOT NULL,
    panel_model_id UUID NOT NULL,
    panel_model_organization_namespace_id UUID NOT NULL,
    panel_model_organization_id UUID NOT NULL,
    FOREIGN KEY (panel_model_namespace_id, panel_model_id, panel_model_organization_namespace_id, panel_model_organization_id) REFERENCES panel_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, panel_model_namespace_id, panel_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    panel_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (panel_model_namespace_id, panel_model_id, panel_model_archived, panel_model_organization_namespace_id, panel_model_organization_id) REFERENCES panel_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE panels IS 'Physical panels tracked in APS inventory.';
COMMENT ON COLUMN panels.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN panels.id IS 'Stable asset identifier inherited from physical_assets.';
COMMENT ON COLUMN panels.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN panels.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN panels.panel_model_namespace_id IS 'Namespace of `panel_model_id`.';
COMMENT ON COLUMN panels.panel_model_id IS 'Panel model instantiated by this physical asset.';
COMMENT ON COLUMN panels.panel_model_organization_namespace_id IS 'Namespace of `panel_model_organization_id`.';
COMMENT ON COLUMN panels.panel_model_organization_id IS 'connetto organization owning the row named by `panel_model_id`.';
COMMENT ON COLUMN panels.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN panels.panel_model_archived IS 'Archive state of the row named by `panel_model_id`.';
-- Supports lookups by `panel_model_id` and the foreign key check from `panel_models`.
CREATE INDEX ON panels (panel_model_namespace_id, panel_model_id);
INSERT INTO table_names (id) VALUES ('panels');
UPDATE table_names SET instance_table_name_id = 'panels'
    WHERE id = 'panel_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'panels'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'panels', 'panels';
-- Rejects a `panels` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER panels_path AFTER INSERT ON panels
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `panels` row its table requires.
CREATE FUNCTION require_panels_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'panels'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.panels subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'panels'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_panels_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_panels_row() FROM PUBLIC;
REVOKE ALL ON panels FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON panels TO aps_writer;
-- Requires the `panels` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER panels_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'panels')
    EXECUTE FUNCTION require_panels_row();
-- Keeps a asset from losing its `panels` row.
CREATE CONSTRAINT TRIGGER panels_kept AFTER DELETE ON panels
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_panels_row();

GRANT SELECT, INSERT ON panel_models TO authenticated, bot_installation, delegated;
ALTER TABLE panel_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE panel_models FORCE ROW LEVEL SECURITY;
CREATE POLICY panel_models_select ON panel_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY panel_models_insert ON panel_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY panel_models_archived_insert ON panel_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY panel_models_blocked_select ON panel_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY panel_models_blocked_insert ON panel_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON panels TO authenticated, bot_installation, delegated;
ALTER TABLE panels ENABLE ROW LEVEL SECURITY;
ALTER TABLE panels FORCE ROW LEVEL SECURITY;
CREATE POLICY panels_select ON panels FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY panels_insert ON panels FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((panel_model_organization_namespace_id, panel_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (panel_model_namespace_id, panel_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY panels_archived_insert ON panels AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT panel_model_archived);
CREATE POLICY panels_blocked_select ON panels AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY panels_blocked_insert ON panels AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER panel_models_audit AFTER INSERT OR DELETE ON panel_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `panel_models` row in connetto's `audit_events`.
CREATE TRIGGER panel_models_update_audit AFTER UPDATE ON panel_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `panels` row in connetto's `audit_events`.
CREATE TRIGGER panels_audit AFTER INSERT OR DELETE ON panels
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `panels` row in connetto's `audit_events`.
CREATE TRIGGER panels_update_audit AFTER UPDATE ON panels
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
