-- Migration: 003-capping-procedures
-- Purpose: Typed container sealing slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- container_sealing_procedure_templates
-- +-- procedures -- container_sealing_procedures
-- Slot | Role | Meaning
-- `sealable_container` | `input` | The container remains after sealing.
-- `sealed_with` | `input` | The cap remains attached to the container.

CREATE TABLE container_sealing_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    sealable_container_slot_namespace_id UUID NOT NULL,
    sealable_container_slot_id UUID NOT NULL,
    sealable_container_model_namespace_id UUID NOT NULL,
    sealable_container_model_id UUID NOT NULL,
    sealable_container_model_organization_namespace_id UUID NOT NULL,
    sealable_container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sealable_container_model_namespace_id, sealable_container_model_id, sealable_container_model_organization_namespace_id, sealable_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    sealable_container_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    sealed_with_slot_namespace_id UUID NOT NULL,
    sealed_with_slot_id UUID NOT NULL,
    sealed_with_model_namespace_id UUID NOT NULL,
    sealed_with_model_id UUID NOT NULL,
    sealed_with_model_organization_namespace_id UUID NOT NULL,
    sealed_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sealed_with_model_namespace_id, sealed_with_model_id, sealed_with_model_organization_namespace_id, sealed_with_model_organization_id) REFERENCES container_sealer_models (namespace_id, id, organization_namespace_id, organization_id),
    sealed_with_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    FOREIGN KEY (sealable_container_slot_namespace_id, sealable_container_slot_id, namespace_id, id, sealable_container_model_namespace_id, sealable_container_model_id, sealable_container_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sealed_with_slot_namespace_id, sealed_with_slot_id, namespace_id, id, sealed_with_model_namespace_id, sealed_with_model_id, sealed_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    sealable_container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    sealed_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (sealable_container_model_namespace_id, sealable_container_model_id, sealable_container_model_archived, sealable_container_model_organization_namespace_id, sealable_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sealed_with_model_namespace_id, sealed_with_model_id, sealed_with_model_archived, sealed_with_model_organization_namespace_id, sealed_with_model_organization_id) REFERENCES container_sealer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE container_sealing_procedure_templates IS 'Typed slots and parameters for container sealing.';
COMMENT ON COLUMN container_sealing_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN container_sealing_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN container_sealing_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_slot_namespace_id IS 'Namespace of `sealable_container_slot_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_slot_id IS 'Slot declaring the `sealable_container` assets.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_model_namespace_id IS 'Namespace of `sealable_container_model_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_model_id IS 'Admissible model for the `sealable_container` slot.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_model_organization_namespace_id IS 'Namespace of `sealable_container_model_organization_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_model_organization_id IS 'connetto organization owning the row named by `sealable_container_model_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_slot_role_id IS 'Required role of the `sealable_container` slot.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_slot_namespace_id IS 'Namespace of `sealed_with_slot_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_slot_id IS 'Slot declaring the `sealed_with` assets.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_model_namespace_id IS 'Namespace of `sealed_with_model_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_model_id IS 'Admissible model for the `sealed_with` slot.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_model_organization_namespace_id IS 'Namespace of `sealed_with_model_organization_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_model_organization_id IS 'connetto organization owning the row named by `sealed_with_model_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_slot_role_id IS 'Required role of the `sealed_with` slot.';
COMMENT ON COLUMN container_sealing_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealable_container_model_archived IS 'Archive state of the row named by `sealable_container_model_id`.';
COMMENT ON COLUMN container_sealing_procedure_templates.sealed_with_model_archived IS 'Archive state of the row named by `sealed_with_model_id`.';
-- Supports lookups by `sealable_container_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON container_sealing_procedure_templates (sealable_container_model_namespace_id, sealable_container_model_id);
-- Supports lookups by `sealed_with_model_id` and the foreign key check from `container_sealer_models`.
CREATE INDEX ON container_sealing_procedure_templates (sealed_with_model_namespace_id, sealed_with_model_id);
INSERT INTO table_names (id) VALUES ('container_sealing_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'container_sealing_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'container_sealing_procedure_templates', 'container_sealing_procedure_templates';
-- Rejects a `container_sealing_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER container_sealing_procedure_templates_guard AFTER INSERT ON container_sealing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `container_sealing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER container_sealing_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, sealable_container_slot_namespace_id, sealable_container_slot_id, sealable_container_model_namespace_id, sealable_container_model_id, sealable_container_slot_role_id, sealed_with_slot_namespace_id, sealed_with_slot_id, sealed_with_model_namespace_id, sealed_with_model_id, sealed_with_slot_role_id ON container_sealing_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.sealable_container_slot_namespace_id IS DISTINCT FROM NEW.sealable_container_slot_namespace_id
        OR OLD.sealable_container_slot_id IS DISTINCT FROM NEW.sealable_container_slot_id
        OR OLD.sealable_container_model_namespace_id IS DISTINCT FROM NEW.sealable_container_model_namespace_id
        OR OLD.sealable_container_model_id IS DISTINCT FROM NEW.sealable_container_model_id
        OR OLD.sealable_container_slot_role_id IS DISTINCT FROM NEW.sealable_container_slot_role_id
        OR OLD.sealed_with_slot_namespace_id IS DISTINCT FROM NEW.sealed_with_slot_namespace_id
        OR OLD.sealed_with_slot_id IS DISTINCT FROM NEW.sealed_with_slot_id
        OR OLD.sealed_with_model_namespace_id IS DISTINCT FROM NEW.sealed_with_model_namespace_id
        OR OLD.sealed_with_model_id IS DISTINCT FROM NEW.sealed_with_model_id
        OR OLD.sealed_with_slot_role_id IS DISTINCT FROM NEW.sealed_with_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `container_sealing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER container_sealing_procedure_templates_delete_guard BEFORE DELETE ON container_sealing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `container_sealing_procedure_templates` row its table requires.
CREATE FUNCTION require_container_sealing_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'container_sealing_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.container_sealing_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'container_sealing_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_container_sealing_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_container_sealing_procedure_templates_row() FROM PUBLIC;
-- Requires the `container_sealing_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER container_sealing_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'container_sealing_procedure_templates')
    EXECUTE FUNCTION require_container_sealing_procedure_templates_row();
-- Keeps a template from losing its `container_sealing_procedure_templates` row.
CREATE CONSTRAINT TRIGGER container_sealing_procedure_templates_kept AFTER DELETE ON container_sealing_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_container_sealing_procedure_templates_row();

REVOKE ALL ON container_sealing_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON container_sealing_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE container_sealing_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE container_sealing_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY container_sealing_procedure_templates_select ON container_sealing_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_sealing_procedure_templates_insert ON container_sealing_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((sealable_container_model_organization_namespace_id, sealable_container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (sealable_container_model_namespace_id, sealable_container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((sealed_with_model_organization_namespace_id, sealed_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (sealed_with_model_namespace_id, sealed_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_sealing_procedure_templates_archived_insert ON container_sealing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT sealable_container_model_archived AND NOT sealed_with_model_archived);
CREATE POLICY container_sealing_procedure_templates_blocked_select ON container_sealing_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_sealing_procedure_templates_blocked_insert ON container_sealing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE container_sealing_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    container_sealing_procedure_template_namespace_id UUID NOT NULL,
    container_sealing_procedure_template_id UUID NOT NULL,
    container_sealing_procedure_template_organization_namespace_id UUID NOT NULL,
    container_sealing_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id, container_sealing_procedure_template_organization_namespace_id, container_sealing_procedure_template_organization_id) REFERENCES container_sealing_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    FOREIGN KEY (namespace_id, id, container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    container_sealing_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id, container_sealing_procedure_template_archived, container_sealing_procedure_template_organization_namespace_id, container_sealing_procedure_template_organization_id) REFERENCES container_sealing_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE container_sealing_procedures IS 'Recorded execution of a container sealing template.';
COMMENT ON COLUMN container_sealing_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN container_sealing_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN container_sealing_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN container_sealing_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN container_sealing_procedures.container_sealing_procedure_template_namespace_id IS 'Namespace of `container_sealing_procedure_template_id`.';
COMMENT ON COLUMN container_sealing_procedures.container_sealing_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN container_sealing_procedures.container_sealing_procedure_template_organization_namespace_id IS 'Namespace of `container_sealing_procedure_template_organization_id`.';
COMMENT ON COLUMN container_sealing_procedures.container_sealing_procedure_template_organization_id IS 'connetto organization owning the row named by `container_sealing_procedure_template_id`.';
COMMENT ON COLUMN container_sealing_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN container_sealing_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN container_sealing_procedures.container_sealing_procedure_template_archived IS 'Archive state of the row named by `container_sealing_procedure_template_id`.';
-- Supports lookups by `container_sealing_procedure_template_id` and the foreign key check from `container_sealing_procedure_templates`.
CREATE INDEX ON container_sealing_procedures (container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id);
INSERT INTO table_names (id) VALUES ('container_sealing_procedures');
UPDATE table_names SET instance_table_name_id = 'container_sealing_procedures'
    WHERE id = 'container_sealing_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'container_sealing_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'container_sealing_procedures', 'container_sealing_procedures';
-- Rejects a `container_sealing_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER container_sealing_procedures_guard AFTER INSERT ON container_sealing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `container_sealing_procedures` row of a closed procedure.
CREATE TRIGGER container_sealing_procedures_guard_update AFTER UPDATE OF namespace_id, id, container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id, status_id ON container_sealing_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.container_sealing_procedure_template_namespace_id IS DISTINCT FROM NEW.container_sealing_procedure_template_namespace_id
        OR OLD.container_sealing_procedure_template_id IS DISTINCT FROM NEW.container_sealing_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `container_sealing_procedures` row of a closed procedure that still exists.
CREATE TRIGGER container_sealing_procedures_delete_guard BEFORE DELETE ON container_sealing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `container_sealing_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_container_sealing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.container_sealing_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON container_sealing_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON container_sealing_procedures TO aps_writer;
ALTER FUNCTION copy_container_sealing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_container_sealing_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `container_sealing_procedures` row.
CREATE TRIGGER procedures_status_copy_container_sealing_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_container_sealing_procedures_status();

-- Rejects at commit a procedure without the `container_sealing_procedures` row its table requires.
CREATE FUNCTION require_container_sealing_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'container_sealing_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.container_sealing_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'container_sealing_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_container_sealing_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_container_sealing_procedures_row() FROM PUBLIC;
-- Requires the `container_sealing_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER container_sealing_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'container_sealing_procedures')
    EXECUTE FUNCTION require_container_sealing_procedures_row();
-- Keeps a procedure from losing its `container_sealing_procedures` row.
CREATE CONSTRAINT TRIGGER container_sealing_procedures_kept AFTER DELETE ON container_sealing_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_container_sealing_procedures_row();

-- Copies its procedure's status into a new `container_sealing_procedures` row.
CREATE FUNCTION initialize_container_sealing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.container_sealing_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.container_sealing_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_container_sealing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_container_sealing_procedures_status() FROM PUBLIC;
-- Gives a new `container_sealing_procedures` row the status of its procedure.
CREATE TRIGGER container_sealing_procedures_status_initialize BEFORE INSERT ON container_sealing_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_container_sealing_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id, container_sealing_procedure_template_organization_namespace_id, container_sealing_procedure_template_organization_id, archived, container_sealing_procedure_template_archived) ON container_sealing_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE container_sealing_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE container_sealing_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY container_sealing_procedures_select ON container_sealing_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_sealing_procedures_insert ON container_sealing_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((container_sealing_procedure_template_organization_namespace_id, container_sealing_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (container_sealing_procedure_template_namespace_id, container_sealing_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY container_sealing_procedures_archived_insert ON container_sealing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT container_sealing_procedure_template_archived);
CREATE POLICY container_sealing_procedures_blocked_select ON container_sealing_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY container_sealing_procedures_blocked_insert ON container_sealing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER container_sealing_procedure_templates_audit AFTER INSERT OR DELETE ON container_sealing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `container_sealing_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER container_sealing_procedure_templates_update_audit AFTER UPDATE ON container_sealing_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `container_sealing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER container_sealing_procedures_audit AFTER INSERT OR DELETE ON container_sealing_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `container_sealing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER container_sealing_procedures_update_audit AFTER UPDATE ON container_sealing_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
