-- Migration: Shared Assets / Supplies / Coolants
-- Purpose: Coolants that keep samples cold, such as liquid nitrogen, liquid argon, dry ice or silica.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- coolant_models
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE coolant_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    symbol TEXT CHECK ((symbol ~ '^[^[:space:]](.*[^[:space:]])?$') AND length(symbol) <= 16),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE coolant_models IS 'Catalog of coolants, each with the chemical symbol a vessel holding it shows.';
COMMENT ON COLUMN coolant_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN coolant_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN coolant_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN coolant_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN coolant_models.symbol IS 'Chemical symbol of the coolant, such as `N₂` or `Ar`, absent for a coolant without one such as dry ice. A child model is another substance and does not inherit it.';
COMMENT ON COLUMN coolant_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('coolant_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'coolant_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'coolant_models', 'coolant_models';
-- Rejects a coolant row whose model is not recorded as a coolant.
CREATE TRIGGER coolant_models_path AFTER INSERT ON coolant_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects a coolant model without its `coolant_models` row at commit.
CREATE FUNCTION require_coolant_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'coolant_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.coolant_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'coolant_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_coolant_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_coolant_models_row() FROM PUBLIC;
REVOKE ALL ON coolant_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON coolant_models TO aps_writer;
-- Requires the `coolant_models` row of a model inserted as a coolant.
CREATE CONSTRAINT TRIGGER coolant_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'coolant_models')
    EXECUTE FUNCTION require_coolant_models_row();
-- Keeps a coolant model from losing its `coolant_models` row.
CREATE CONSTRAINT TRIGGER coolant_models_kept AFTER DELETE ON coolant_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_coolant_models_row();

GRANT SELECT, INSERT, UPDATE (symbol) ON coolant_models TO authenticated, bot_installation, delegated;
ALTER TABLE coolant_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE coolant_models FORCE ROW LEVEL SECURITY;
CREATE POLICY coolant_models_select ON coolant_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY coolant_models_insert ON coolant_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY coolant_models_update ON coolant_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY coolant_models_archived_insert ON coolant_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY coolant_models_archived_update ON coolant_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY coolant_models_blocked_select ON coolant_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY coolant_models_blocked_insert ON coolant_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY coolant_models_blocked_update ON coolant_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER coolant_models_audit AFTER INSERT OR DELETE ON coolant_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed coolant row in connetto's `audit_events`.
CREATE TRIGGER coolant_models_update_audit AFTER UPDATE ON coolant_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
