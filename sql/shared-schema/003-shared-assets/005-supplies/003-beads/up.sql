-- Migration: Shared Assets / Supplies / Beads
-- Purpose: Beads for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- bead_models
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE bead_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    diameter_m DOUBLE PRECISION NOT NULL CHECK (diameter_m > 0.0 AND diameter_m < 'Infinity'::double precision),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE bead_models IS 'Catalog of bead models with diameter metadata.';
COMMENT ON COLUMN bead_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN bead_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN bead_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN bead_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN bead_models.diameter_m IS 'Bead diameter in meters.';
COMMENT ON COLUMN bead_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('bead_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'bead_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'bead_models', 'bead_models';
-- Rejects a `bead_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER bead_models_path AFTER INSERT ON bead_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `bead_models` row its table requires.
CREATE FUNCTION require_bead_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'bead_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.bead_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'bead_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_bead_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_bead_models_row() FROM PUBLIC;
REVOKE ALL ON bead_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON bead_models TO aps_writer;
-- Requires the `bead_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER bead_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'bead_models')
    EXECUTE FUNCTION require_bead_models_row();
-- Keeps a model from losing its `bead_models` row.
CREATE CONSTRAINT TRIGGER bead_models_kept AFTER DELETE ON bead_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_bead_models_row();

GRANT SELECT, INSERT, UPDATE (diameter_m) ON bead_models TO authenticated, bot_installation, delegated;
ALTER TABLE bead_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE bead_models FORCE ROW LEVEL SECURITY;
CREATE POLICY bead_models_select ON bead_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY bead_models_insert ON bead_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY bead_models_update ON bead_models FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY bead_models_archived_insert ON bead_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY bead_models_archived_update ON bead_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY bead_models_blocked_select ON bead_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY bead_models_blocked_insert ON bead_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY bead_models_blocked_update ON bead_models AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER bead_models_audit AFTER INSERT OR DELETE ON bead_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `bead_models` row in connetto's `audit_events`.
CREATE TRIGGER bead_models_update_audit AFTER UPDATE ON bead_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
