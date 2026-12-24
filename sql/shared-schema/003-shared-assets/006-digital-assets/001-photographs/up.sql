-- Migration: Shared Assets / Digital Assets / Photographs
-- Purpose: Photographs for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- assets
--           +-- digital_assets
--               +-- photographs
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE photograph_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES digital_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    mime_type TEXT NOT NULL CHECK (mime_type LIKE 'image/%'),
    FOREIGN KEY (namespace_id, id, mime_type, organization_namespace_id, organization_id) REFERENCES digital_asset_models (namespace_id, id, mime_type, organization_namespace_id, organization_id) ON UPDATE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE photograph_models IS 'Digital models describing image files.';
COMMENT ON COLUMN photograph_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN photograph_models.id IS 'Model inherited from the digital model catalog.';
COMMENT ON COLUMN photograph_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN photograph_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN photograph_models.mime_type IS 'Image media type pinned to the digital model.';
COMMENT ON COLUMN photograph_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('photograph_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'photograph_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('digital_asset_models')
    UNION SELECT 'photograph_models', 'photograph_models';
-- Rejects a `photograph_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER photograph_models_path AFTER INSERT ON photograph_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `photograph_models` row its table requires.
CREATE FUNCTION require_photograph_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'photograph_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.photograph_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'photograph_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_photograph_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_photograph_models_row() FROM PUBLIC;
REVOKE ALL ON photograph_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON photograph_models TO aps_writer;
-- Requires the `photograph_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER photograph_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'photograph_models')
    EXECUTE FUNCTION require_photograph_models_row();
-- Keeps a model from losing its `photograph_models` row.
CREATE CONSTRAINT TRIGGER photograph_models_kept AFTER DELETE ON photograph_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_photograph_models_row();

CREATE TABLE photographs (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES digital_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    photograph_model_namespace_id UUID NOT NULL,
    photograph_model_id UUID NOT NULL,
    photograph_model_organization_namespace_id UUID NOT NULL,
    photograph_model_organization_id UUID NOT NULL,
    FOREIGN KEY (photograph_model_namespace_id, photograph_model_id, photograph_model_organization_namespace_id, photograph_model_organization_id) REFERENCES photograph_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, photograph_model_namespace_id, photograph_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    photograph_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (photograph_model_namespace_id, photograph_model_id, photograph_model_archived, photograph_model_organization_namespace_id, photograph_model_organization_id) REFERENCES photograph_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE photographs IS 'Digital assets containing photographs.';
COMMENT ON COLUMN photographs.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN photographs.id IS 'Stable asset identifier inherited from `digital_assets`.';
COMMENT ON COLUMN photographs.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN photographs.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN photographs.photograph_model_namespace_id IS 'Namespace of `photograph_model_id`.';
COMMENT ON COLUMN photographs.photograph_model_id IS 'Image model instantiated by this photograph.';
COMMENT ON COLUMN photographs.photograph_model_organization_namespace_id IS 'Namespace of `photograph_model_organization_id`.';
COMMENT ON COLUMN photographs.photograph_model_organization_id IS 'connetto organization owning the row named by `photograph_model_id`.';
COMMENT ON COLUMN photographs.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN photographs.photograph_model_archived IS 'Archive state of the row named by `photograph_model_id`.';
-- Supports lookups by `photograph_model_id` and the foreign key check from `photograph_models`.
CREATE INDEX ON photographs (photograph_model_namespace_id, photograph_model_id);
INSERT INTO table_names (id) VALUES ('photographs');
UPDATE table_names SET instance_table_name_id = 'photographs'
    WHERE id = 'photograph_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'photographs'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('digital_assets')
    UNION SELECT 'photographs', 'photographs';
-- Rejects a `photographs` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER photographs_path AFTER INSERT ON photographs
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `photographs` row its table requires.
CREATE FUNCTION require_photographs_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'photographs'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.photographs subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'photographs'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_photographs_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_photographs_row() FROM PUBLIC;
REVOKE ALL ON photographs FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON photographs TO aps_writer;
-- Requires the `photographs` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER photographs_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'photographs')
    EXECUTE FUNCTION require_photographs_row();
-- Keeps a asset from losing its `photographs` row.
CREATE CONSTRAINT TRIGGER photographs_kept AFTER DELETE ON photographs
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_photographs_row();

GRANT SELECT, INSERT ON photographs TO authenticated, bot_installation, delegated;
ALTER TABLE photographs ENABLE ROW LEVEL SECURITY;
ALTER TABLE photographs FORCE ROW LEVEL SECURITY;
CREATE POLICY photographs_select ON photographs FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photographs_insert ON photographs FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((photograph_model_organization_namespace_id, photograph_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (photograph_model_namespace_id, photograph_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photographs_archived_insert ON photographs AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT photograph_model_archived);
CREATE POLICY photographs_blocked_select ON photographs AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY photographs_blocked_insert ON photographs AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON photograph_models TO authenticated, bot_installation, delegated;
ALTER TABLE photograph_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE photograph_models FORCE ROW LEVEL SECURITY;
CREATE POLICY photograph_models_select ON photograph_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photograph_models_insert ON photograph_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY photograph_models_archived_insert ON photograph_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY photograph_models_blocked_select ON photograph_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY photograph_models_blocked_insert ON photograph_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER photograph_models_audit AFTER INSERT OR DELETE ON photograph_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `photograph_models` row in connetto's `audit_events`.
CREATE TRIGGER photograph_models_update_audit AFTER UPDATE ON photograph_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `photographs` row in connetto's `audit_events`.
CREATE TRIGGER photographs_audit AFTER INSERT OR DELETE ON photographs
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `photographs` row in connetto's `audit_events`.
CREATE TRIGGER photographs_update_audit AFTER UPDATE ON photographs
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
