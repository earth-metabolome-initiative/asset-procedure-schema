-- Migration: 002-storage-procedures
-- Purpose: Typed storage slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- storage_procedure_templates
-- +-- procedures -- storage_procedures
-- Slot | Role | Meaning
-- `stored_into` | `input` | The storage container remains in use.
-- `stored_asset` | `input` | The stored asset remains available.

CREATE TABLE storage_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    stored_into_slot_namespace_id UUID NOT NULL,
    stored_into_slot_id UUID NOT NULL,
    stored_into_model_namespace_id UUID NOT NULL,
    stored_into_model_id UUID NOT NULL,
    stored_into_model_organization_namespace_id UUID NOT NULL,
    stored_into_model_organization_id UUID NOT NULL,
    FOREIGN KEY (stored_into_model_namespace_id, stored_into_model_id, stored_into_model_organization_namespace_id, stored_into_model_organization_id) REFERENCES container_models (namespace_id, id, organization_namespace_id, organization_id),
    stored_into_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    stored_asset_slot_namespace_id UUID NOT NULL,
    stored_asset_slot_id UUID NOT NULL,
    stored_asset_model_namespace_id UUID NOT NULL,
    stored_asset_model_id UUID NOT NULL,
    stored_asset_model_organization_namespace_id UUID NOT NULL,
    stored_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_model_organization_namespace_id, stored_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    stored_asset_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    temperature_k DOUBLE PRECISION NOT NULL DEFAULT 293.15 CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    temperature_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 1.0 CHECK ( temperature_tolerance_percentage > 0.0 AND temperature_tolerance_percentage <= 100.0 ),
    FOREIGN KEY (stored_into_slot_namespace_id, stored_into_slot_id, namespace_id, id, stored_into_model_namespace_id, stored_into_model_id, stored_into_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (stored_asset_slot_namespace_id, stored_asset_slot_id, namespace_id, id, stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (stored_asset_slot_namespace_id, stored_asset_slot_id, namespace_id, id, stored_into_slot_namespace_id, stored_into_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, placed_into_slot_namespace_id, placed_into_slot_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    stored_into_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    stored_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (stored_into_model_namespace_id, stored_into_model_id, stored_into_model_archived, stored_into_model_organization_namespace_id, stored_into_model_organization_id) REFERENCES container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_model_archived, stored_asset_model_organization_namespace_id, stored_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE storage_procedure_templates IS 'Typed slots and parameters for storage.';
COMMENT ON COLUMN storage_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN storage_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN storage_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN storage_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_slot_namespace_id IS 'Namespace of `stored_into_slot_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_slot_id IS 'Slot declaring the `stored_into` assets.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_model_namespace_id IS 'Namespace of `stored_into_model_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_model_id IS 'Admissible model for the `stored_into` slot.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_model_organization_namespace_id IS 'Namespace of `stored_into_model_organization_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_model_organization_id IS 'connetto organization owning the row named by `stored_into_model_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_slot_role_id IS 'Required role of the `stored_into` slot.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_slot_namespace_id IS 'Namespace of `stored_asset_slot_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_slot_id IS 'Slot declaring the `stored_asset` assets.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_model_namespace_id IS 'Namespace of `stored_asset_model_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_model_id IS 'Admissible model for the `stored_asset` slot.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_model_organization_namespace_id IS 'Namespace of `stored_asset_model_organization_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_model_organization_id IS 'connetto organization owning the row named by `stored_asset_model_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_slot_role_id IS 'Required role of the `stored_asset` slot.';
COMMENT ON COLUMN storage_procedure_templates.temperature_k IS 'Target temperature in kelvin.';
COMMENT ON COLUMN storage_procedure_templates.temperature_tolerance_percentage IS 'Allowed temperature deviation as a percentage of the target.';
COMMENT ON COLUMN storage_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN storage_procedure_templates.stored_into_model_archived IS 'Archive state of the row named by `stored_into_model_id`.';
COMMENT ON COLUMN storage_procedure_templates.stored_asset_model_archived IS 'Archive state of the row named by `stored_asset_model_id`.';
-- Supports lookups by `stored_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON storage_procedure_templates (stored_asset_model_namespace_id, stored_asset_model_id);
-- Supports lookups by `stored_into_model_id` and `stored_asset_model_id`, and the foreign key check from `container_models`.
CREATE INDEX ON storage_procedure_templates (stored_into_model_namespace_id, stored_into_model_id, stored_asset_model_namespace_id, stored_asset_model_id);
INSERT INTO table_names (id) VALUES ('storage_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'storage_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'storage_procedure_templates', 'storage_procedure_templates';
-- Rejects a `storage_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER storage_procedure_templates_guard AFTER INSERT ON storage_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `storage_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER storage_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, stored_into_slot_namespace_id, stored_into_slot_id, stored_into_model_namespace_id, stored_into_model_id, stored_into_slot_role_id, stored_asset_slot_namespace_id, stored_asset_slot_id, stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_slot_role_id, temperature_k, temperature_tolerance_percentage ON storage_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.stored_into_slot_namespace_id IS DISTINCT FROM NEW.stored_into_slot_namespace_id
        OR OLD.stored_into_slot_id IS DISTINCT FROM NEW.stored_into_slot_id
        OR OLD.stored_into_model_namespace_id IS DISTINCT FROM NEW.stored_into_model_namespace_id
        OR OLD.stored_into_model_id IS DISTINCT FROM NEW.stored_into_model_id
        OR OLD.stored_into_slot_role_id IS DISTINCT FROM NEW.stored_into_slot_role_id
        OR OLD.stored_asset_slot_namespace_id IS DISTINCT FROM NEW.stored_asset_slot_namespace_id
        OR OLD.stored_asset_slot_id IS DISTINCT FROM NEW.stored_asset_slot_id
        OR OLD.stored_asset_model_namespace_id IS DISTINCT FROM NEW.stored_asset_model_namespace_id
        OR OLD.stored_asset_model_id IS DISTINCT FROM NEW.stored_asset_model_id
        OR OLD.stored_asset_slot_role_id IS DISTINCT FROM NEW.stored_asset_slot_role_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k
        OR OLD.temperature_tolerance_percentage IS DISTINCT FROM NEW.temperature_tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `storage_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER storage_procedure_templates_delete_guard BEFORE DELETE ON storage_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `storage_procedure_templates` row its table requires.
CREATE FUNCTION require_storage_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'storage_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.storage_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'storage_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_storage_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_storage_procedure_templates_row() FROM PUBLIC;
-- Requires the `storage_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER storage_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'storage_procedure_templates')
    EXECUTE FUNCTION require_storage_procedure_templates_row();
-- Keeps a template from losing its `storage_procedure_templates` row.
CREATE CONSTRAINT TRIGGER storage_procedure_templates_kept AFTER DELETE ON storage_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_storage_procedure_templates_row();

REVOKE ALL ON storage_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (temperature_k, temperature_tolerance_percentage) ON storage_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE storage_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE storage_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY storage_procedure_templates_select ON storage_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY storage_procedure_templates_insert ON storage_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((stored_into_model_organization_namespace_id, stored_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (stored_into_model_namespace_id, stored_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((stored_asset_model_organization_namespace_id, stored_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (stored_asset_model_namespace_id, stored_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY storage_procedure_templates_update ON storage_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY storage_procedure_templates_archived_insert ON storage_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT stored_into_model_archived AND NOT stored_asset_model_archived);
CREATE POLICY storage_procedure_templates_archived_update ON storage_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY storage_procedure_templates_blocked_select ON storage_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY storage_procedure_templates_blocked_insert ON storage_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY storage_procedure_templates_blocked_update ON storage_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE storage_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    storage_procedure_template_namespace_id UUID NOT NULL,
    storage_procedure_template_id UUID NOT NULL,
    storage_procedure_template_organization_namespace_id UUID NOT NULL,
    storage_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (storage_procedure_template_namespace_id, storage_procedure_template_id, storage_procedure_template_organization_namespace_id, storage_procedure_template_organization_id) REFERENCES storage_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    temperature_k DOUBLE PRECISION CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR temperature_k IS NOT NULL),
    FOREIGN KEY (namespace_id, id, storage_procedure_template_namespace_id, storage_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    storage_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (storage_procedure_template_namespace_id, storage_procedure_template_id, storage_procedure_template_archived, storage_procedure_template_organization_namespace_id, storage_procedure_template_organization_id) REFERENCES storage_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE storage_procedures IS 'Recorded execution of a storage template.';
COMMENT ON COLUMN storage_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN storage_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN storage_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN storage_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN storage_procedures.storage_procedure_template_namespace_id IS 'Namespace of `storage_procedure_template_id`.';
COMMENT ON COLUMN storage_procedures.storage_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN storage_procedures.storage_procedure_template_organization_namespace_id IS 'Namespace of `storage_procedure_template_organization_id`.';
COMMENT ON COLUMN storage_procedures.storage_procedure_template_organization_id IS 'connetto organization owning the row named by `storage_procedure_template_id`.';
COMMENT ON COLUMN storage_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN storage_procedures.temperature_k IS 'Measured temperature k.';
COMMENT ON COLUMN storage_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN storage_procedures.storage_procedure_template_archived IS 'Archive state of the row named by `storage_procedure_template_id`.';
-- Supports lookups by `storage_procedure_template_id` and the foreign key check from `storage_procedure_templates`.
CREATE INDEX ON storage_procedures (storage_procedure_template_namespace_id, storage_procedure_template_id);
INSERT INTO table_names (id) VALUES ('storage_procedures');
UPDATE table_names SET instance_table_name_id = 'storage_procedures'
    WHERE id = 'storage_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'storage_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'storage_procedures', 'storage_procedures';
-- Rejects a `storage_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER storage_procedures_guard AFTER INSERT ON storage_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `storage_procedures` row of a closed procedure.
CREATE TRIGGER storage_procedures_guard_update AFTER UPDATE OF namespace_id, id, storage_procedure_template_namespace_id, storage_procedure_template_id, status_id, temperature_k ON storage_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.storage_procedure_template_namespace_id IS DISTINCT FROM NEW.storage_procedure_template_namespace_id
        OR OLD.storage_procedure_template_id IS DISTINCT FROM NEW.storage_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `storage_procedures` row of a closed procedure that still exists.
CREATE TRIGGER storage_procedures_delete_guard BEFORE DELETE ON storage_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `storage_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_storage_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.storage_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON storage_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON storage_procedures TO aps_writer;
ALTER FUNCTION copy_storage_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_storage_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `storage_procedures` row.
CREATE TRIGGER procedures_status_copy_storage_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_storage_procedures_status();

-- Rejects at commit a procedure without the `storage_procedures` row its table requires.
CREATE FUNCTION require_storage_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'storage_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.storage_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'storage_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_storage_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_storage_procedures_row() FROM PUBLIC;
-- Requires the `storage_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER storage_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'storage_procedures')
    EXECUTE FUNCTION require_storage_procedures_row();
-- Keeps a procedure from losing its `storage_procedures` row.
CREATE CONSTRAINT TRIGGER storage_procedures_kept AFTER DELETE ON storage_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_storage_procedures_row();

-- Copies its procedure's status into a new `storage_procedures` row.
CREATE FUNCTION initialize_storage_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.storage_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.storage_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_storage_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_storage_procedures_status() FROM PUBLIC;
-- Gives a new `storage_procedures` row the status of its procedure.
CREATE TRIGGER storage_procedures_status_initialize BEFORE INSERT ON storage_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_storage_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, storage_procedure_template_namespace_id, storage_procedure_template_id, storage_procedure_template_organization_namespace_id, storage_procedure_template_organization_id, temperature_k, archived, storage_procedure_template_archived), UPDATE (temperature_k) ON storage_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE storage_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE storage_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY storage_procedures_select ON storage_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY storage_procedures_insert ON storage_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((storage_procedure_template_organization_namespace_id, storage_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (storage_procedure_template_namespace_id, storage_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY storage_procedures_archived_insert ON storage_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT storage_procedure_template_archived);
CREATE POLICY storage_procedures_blocked_select ON storage_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY storage_procedures_blocked_insert ON storage_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY storage_procedures_blocked_update ON storage_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER storage_procedure_templates_audit AFTER INSERT OR DELETE ON storage_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `storage_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER storage_procedure_templates_update_audit AFTER UPDATE ON storage_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `storage_procedures` row in connetto's `audit_events`.
CREATE TRIGGER storage_procedures_audit AFTER INSERT OR DELETE ON storage_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `storage_procedures` row in connetto's `audit_events`.
CREATE TRIGGER storage_procedures_update_audit AFTER UPDATE ON storage_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE POLICY storage_procedures_update ON storage_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY storage_procedures_archived_update ON storage_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);

-- Keeps the storage destination slot singular.
CREATE FUNCTION check_storage_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    stored_into_slot_namespace_id UUID;
    stored_into_slot UUID;
BEGIN
    SELECT template.stored_into_slot_namespace_id, template.stored_into_slot_id INTO stored_into_slot_namespace_id, stored_into_slot
    FROM public.storage_procedure_templates template
    WHERE template.namespace_id = NEW.namespace_id AND template.id = NEW.id;
    PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, stored_into_slot_namespace_id, stored_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_storage_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_storage_slots() FROM PUBLIC;

-- Checks the storage destination slot after cardinality edits.
CREATE FUNCTION public.check_storage_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    stored_into_slot_namespace_id UUID;
    stored_into_slot UUID;
BEGIN
    SELECT template.stored_into_slot_namespace_id, template.stored_into_slot_id INTO stored_into_slot_namespace_id, stored_into_slot
    FROM public.storage_procedure_templates template
    WHERE template.namespace_id = NEW.procedure_template_namespace_id AND template.id = NEW.procedure_template_id AND template.stored_into_slot_namespace_id = NEW.namespace_id AND template.stored_into_slot_id = NEW.id;
    PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, stored_into_slot_namespace_id, stored_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_storage_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_storage_slot_cardinality() FROM PUBLIC;
-- Requires at commit the destination slot of a written storage template to bind exactly one asset.
CREATE CONSTRAINT TRIGGER storage_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, stored_into_slot_namespace_id, stored_into_slot_id, stored_into_model_namespace_id, stored_into_model_id, stored_into_slot_role_id, stored_asset_slot_namespace_id, stored_asset_slot_id, stored_asset_model_namespace_id, stored_asset_model_id, stored_asset_slot_role_id, temperature_k, temperature_tolerance_percentage ON storage_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_storage_slots();
-- Rechecks at commit the single-asset slot of a storage template after a count change.
CREATE CONSTRAINT TRIGGER storage_slot_counts AFTER UPDATE OF minimum_count, maximum_count ON procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count) EXECUTE FUNCTION public.check_storage_slot_cardinality();
