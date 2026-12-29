-- Migration: 017-retrieval-procedures
-- Purpose: Typed retrieval slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- retrieval_procedure_templates
-- +-- procedures -- retrieval_procedures
-- Slot | Role | Meaning
-- `retrieved_from` | `input` | The retrieval container remains in use.
-- `retrieved_asset` | `input` | The stored asset remains available.

CREATE TABLE retrieval_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    retrieved_from_slot_namespace_id UUID NOT NULL,
    retrieved_from_slot_id UUID NOT NULL,
    retrieved_from_model_namespace_id UUID NOT NULL,
    retrieved_from_model_id UUID NOT NULL,
    retrieved_from_model_organization_namespace_id UUID NOT NULL,
    retrieved_from_model_organization_id UUID NOT NULL,
    FOREIGN KEY (retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_from_model_organization_namespace_id, retrieved_from_model_organization_id) REFERENCES container_models (namespace_id, id, organization_namespace_id, organization_id),
    retrieved_from_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    retrieved_asset_slot_namespace_id UUID NOT NULL,
    retrieved_asset_slot_id UUID NOT NULL,
    retrieved_asset_model_namespace_id UUID NOT NULL,
    retrieved_asset_model_id UUID NOT NULL,
    retrieved_asset_model_organization_namespace_id UUID NOT NULL,
    retrieved_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (retrieved_asset_model_namespace_id, retrieved_asset_model_id, retrieved_asset_model_organization_namespace_id, retrieved_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    retrieved_asset_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    CHECK ((retrieved_from_slot_namespace_id, retrieved_from_slot_id) <> (retrieved_asset_slot_namespace_id, retrieved_asset_slot_id)),
    FOREIGN KEY (retrieved_from_slot_namespace_id, retrieved_from_slot_id, namespace_id, id, retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_from_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (retrieved_asset_slot_namespace_id, retrieved_asset_slot_id, namespace_id, id, retrieved_asset_model_namespace_id, retrieved_asset_model_id, retrieved_asset_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (retrieved_asset_slot_namespace_id, retrieved_asset_slot_id, namespace_id, id, retrieved_from_slot_namespace_id, retrieved_from_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, retrieved_from_slot_namespace_id, retrieved_from_slot_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    retrieved_from_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    retrieved_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_from_model_archived, retrieved_from_model_organization_namespace_id, retrieved_from_model_organization_id) REFERENCES container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (retrieved_asset_model_namespace_id, retrieved_asset_model_id, retrieved_asset_model_archived, retrieved_asset_model_organization_namespace_id, retrieved_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE retrieval_procedure_templates IS 'Typed slots and parameters for retrieval.';
COMMENT ON COLUMN retrieval_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN retrieval_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN retrieval_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_slot_namespace_id IS 'Namespace of `retrieved_from_slot_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_slot_id IS 'Slot declaring the `retrieved_from` assets.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_model_namespace_id IS 'Namespace of `retrieved_from_model_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_model_id IS 'Admissible model for the `retrieved_from` slot.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_model_organization_namespace_id IS 'Namespace of `retrieved_from_model_organization_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_model_organization_id IS 'connetto organization owning the row named by `retrieved_from_model_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_slot_role_id IS 'Required role of the `retrieved_from` slot.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_slot_namespace_id IS 'Namespace of `retrieved_asset_slot_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_slot_id IS 'Slot declaring the `retrieved_asset` assets.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_model_namespace_id IS 'Namespace of `retrieved_asset_model_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_model_id IS 'Admissible model for the `retrieved_asset` slot.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_model_organization_namespace_id IS 'Namespace of `retrieved_asset_model_organization_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_model_organization_id IS 'connetto organization owning the row named by `retrieved_asset_model_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_slot_role_id IS 'Required role of the `retrieved_asset` slot.';
COMMENT ON COLUMN retrieval_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_from_model_archived IS 'Archive state of the row named by `retrieved_from_model_id`.';
COMMENT ON COLUMN retrieval_procedure_templates.retrieved_asset_model_archived IS 'Archive state of the row named by `retrieved_asset_model_id`.';
-- Supports lookups by `retrieved_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON retrieval_procedure_templates (retrieved_asset_model_namespace_id, retrieved_asset_model_id);
-- Supports lookups by `retrieved_from_model_id` and `retrieved_asset_model_id`, and the foreign key check from `container_models`.
CREATE INDEX ON retrieval_procedure_templates (retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_asset_model_namespace_id, retrieved_asset_model_id);
INSERT INTO table_names (id) VALUES ('retrieval_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'retrieval_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'retrieval_procedure_templates', 'retrieval_procedure_templates';
-- Rejects a `retrieval_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER retrieval_procedure_templates_guard AFTER INSERT ON retrieval_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `retrieval_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER retrieval_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, retrieved_from_slot_namespace_id, retrieved_from_slot_id, retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_from_slot_role_id, retrieved_asset_slot_namespace_id, retrieved_asset_slot_id, retrieved_asset_model_namespace_id, retrieved_asset_model_id, retrieved_asset_slot_role_id ON retrieval_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.retrieved_from_slot_namespace_id, OLD.retrieved_from_slot_id) IS DISTINCT FROM (NEW.retrieved_from_slot_namespace_id, NEW.retrieved_from_slot_id)
        OR (OLD.retrieved_from_model_namespace_id, OLD.retrieved_from_model_id) IS DISTINCT FROM (NEW.retrieved_from_model_namespace_id, NEW.retrieved_from_model_id)
        OR OLD.retrieved_from_slot_role_id IS DISTINCT FROM NEW.retrieved_from_slot_role_id
        OR (OLD.retrieved_asset_slot_namespace_id, OLD.retrieved_asset_slot_id) IS DISTINCT FROM (NEW.retrieved_asset_slot_namespace_id, NEW.retrieved_asset_slot_id)
        OR (OLD.retrieved_asset_model_namespace_id, OLD.retrieved_asset_model_id) IS DISTINCT FROM (NEW.retrieved_asset_model_namespace_id, NEW.retrieved_asset_model_id)
        OR OLD.retrieved_asset_slot_role_id IS DISTINCT FROM NEW.retrieved_asset_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `retrieval_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER retrieval_procedure_templates_delete_guard BEFORE DELETE ON retrieval_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `retrieval_procedure_templates` row its table requires.
CREATE FUNCTION require_retrieval_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'retrieval_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.retrieval_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'retrieval_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_retrieval_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_retrieval_procedure_templates_row() FROM PUBLIC;
-- Requires the `retrieval_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER retrieval_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'retrieval_procedure_templates')
    EXECUTE FUNCTION require_retrieval_procedure_templates_row();
-- Keeps a template from losing its `retrieval_procedure_templates` row.
CREATE CONSTRAINT TRIGGER retrieval_procedure_templates_kept AFTER DELETE ON retrieval_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_retrieval_procedure_templates_row();

REVOKE ALL ON retrieval_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON retrieval_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE retrieval_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE retrieval_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY retrieval_procedure_templates_select ON retrieval_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY retrieval_procedure_templates_insert ON retrieval_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((retrieved_from_model_organization_namespace_id, retrieved_from_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (retrieved_from_model_namespace_id, retrieved_from_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((retrieved_asset_model_organization_namespace_id, retrieved_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (retrieved_asset_model_namespace_id, retrieved_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY retrieval_procedure_templates_archived_insert ON retrieval_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT retrieved_from_model_archived AND NOT retrieved_asset_model_archived);
CREATE POLICY retrieval_procedure_templates_blocked_select ON retrieval_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY retrieval_procedure_templates_blocked_insert ON retrieval_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE retrieval_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    retrieval_procedure_template_namespace_id UUID NOT NULL,
    retrieval_procedure_template_id UUID NOT NULL,
    retrieval_procedure_template_organization_namespace_id UUID NOT NULL,
    retrieval_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (retrieval_procedure_template_namespace_id, retrieval_procedure_template_id, retrieval_procedure_template_organization_namespace_id, retrieval_procedure_template_organization_id) REFERENCES retrieval_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    FOREIGN KEY (namespace_id, id, retrieval_procedure_template_namespace_id, retrieval_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    retrieval_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (retrieval_procedure_template_namespace_id, retrieval_procedure_template_id, retrieval_procedure_template_archived, retrieval_procedure_template_organization_namespace_id, retrieval_procedure_template_organization_id) REFERENCES retrieval_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE retrieval_procedures IS 'Recorded execution of a retrieval template.';
COMMENT ON COLUMN retrieval_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN retrieval_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN retrieval_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN retrieval_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN retrieval_procedures.retrieval_procedure_template_namespace_id IS 'Namespace of `retrieval_procedure_template_id`.';
COMMENT ON COLUMN retrieval_procedures.retrieval_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN retrieval_procedures.retrieval_procedure_template_organization_namespace_id IS 'Namespace of `retrieval_procedure_template_organization_id`.';
COMMENT ON COLUMN retrieval_procedures.retrieval_procedure_template_organization_id IS 'connetto organization owning the row named by `retrieval_procedure_template_id`.';
COMMENT ON COLUMN retrieval_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN retrieval_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN retrieval_procedures.retrieval_procedure_template_archived IS 'Archive state of the row named by `retrieval_procedure_template_id`.';
-- Supports lookups by `retrieval_procedure_template_id` and the foreign key check from `retrieval_procedure_templates`.
CREATE INDEX ON retrieval_procedures (retrieval_procedure_template_namespace_id, retrieval_procedure_template_id);
INSERT INTO table_names (id) VALUES ('retrieval_procedures');
UPDATE table_names SET instance_table_name_id = 'retrieval_procedures'
    WHERE id = 'retrieval_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'retrieval_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'retrieval_procedures', 'retrieval_procedures';
-- Rejects a `retrieval_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER retrieval_procedures_guard AFTER INSERT ON retrieval_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `retrieval_procedures` row of a closed procedure.
CREATE TRIGGER retrieval_procedures_guard_update AFTER UPDATE OF namespace_id, id, retrieval_procedure_template_namespace_id, retrieval_procedure_template_id, status_id ON retrieval_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.retrieval_procedure_template_namespace_id, OLD.retrieval_procedure_template_id) IS DISTINCT FROM (NEW.retrieval_procedure_template_namespace_id, NEW.retrieval_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `retrieval_procedures` row of a closed procedure that still exists.
CREATE TRIGGER retrieval_procedures_delete_guard BEFORE DELETE ON retrieval_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `retrieval_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_retrieval_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.retrieval_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON retrieval_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON retrieval_procedures TO aps_writer;
ALTER FUNCTION copy_retrieval_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_retrieval_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `retrieval_procedures` row.
CREATE TRIGGER procedures_status_copy_retrieval_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_retrieval_procedures_status();

-- Rejects at commit a procedure without the `retrieval_procedures` row its table requires.
CREATE FUNCTION require_retrieval_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'retrieval_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.retrieval_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'retrieval_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_retrieval_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_retrieval_procedures_row() FROM PUBLIC;
-- Requires the `retrieval_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER retrieval_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'retrieval_procedures')
    EXECUTE FUNCTION require_retrieval_procedures_row();
-- Keeps a procedure from losing its `retrieval_procedures` row.
CREATE CONSTRAINT TRIGGER retrieval_procedures_kept AFTER DELETE ON retrieval_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_retrieval_procedures_row();

-- Copies its procedure's status into a new `retrieval_procedures` row.
CREATE FUNCTION initialize_retrieval_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.retrieval_procedure_template_namespace_id, NEW.retrieval_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_retrieval_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_retrieval_procedures_status() FROM PUBLIC;
-- Gives a new `retrieval_procedures` row the status of its procedure.
CREATE TRIGGER retrieval_procedures_status_initialize BEFORE INSERT ON retrieval_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_retrieval_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, retrieval_procedure_template_namespace_id, retrieval_procedure_template_id, retrieval_procedure_template_organization_namespace_id, retrieval_procedure_template_organization_id, archived, retrieval_procedure_template_archived) ON retrieval_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE retrieval_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE retrieval_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY retrieval_procedures_select ON retrieval_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY retrieval_procedures_insert ON retrieval_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((retrieval_procedure_template_organization_namespace_id, retrieval_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (retrieval_procedure_template_namespace_id, retrieval_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY retrieval_procedures_archived_insert ON retrieval_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT retrieval_procedure_template_archived);
CREATE POLICY retrieval_procedures_blocked_select ON retrieval_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY retrieval_procedures_blocked_insert ON retrieval_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER retrieval_procedure_templates_audit AFTER INSERT OR DELETE ON retrieval_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `retrieval_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER retrieval_procedure_templates_update_audit AFTER UPDATE ON retrieval_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `retrieval_procedures` row in connetto's `audit_events`.
CREATE TRIGGER retrieval_procedures_audit AFTER INSERT OR DELETE ON retrieval_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `retrieval_procedures` row in connetto's `audit_events`.
CREATE TRIGGER retrieval_procedures_update_audit AFTER UPDATE ON retrieval_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Checks the typed slot contract of the retrieved-from slot after definition edits.
CREATE FUNCTION public.check_retrieval_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    retrieved_from_slot_namespace UUID;
    retrieved_from_slot UUID;
BEGIN
    FOR retrieved_from_slot_namespace, retrieved_from_slot IN
        SELECT template.retrieved_from_slot_namespace_id, template.retrieved_from_slot_id FROM public.retrieval_procedure_templates template
        WHERE (template.namespace_id, template.id) = (NEW.namespace_id, NEW.id)
    LOOP
        PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, retrieved_from_slot_namespace, retrieved_from_slot);
    END LOOP;
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_retrieval_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_retrieval_slots() FROM PUBLIC;

-- Checks the retrieval slot contract after cardinality edits.
CREATE FUNCTION public.check_retrieval_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    retrieved_from_slot_namespace UUID;
    retrieved_from_slot UUID;
BEGIN
    FOR retrieved_from_slot_namespace, retrieved_from_slot IN
        SELECT template.retrieved_from_slot_namespace_id, template.retrieved_from_slot_id FROM public.retrieval_procedure_templates template
        WHERE (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND (template.retrieved_from_slot_namespace_id, template.retrieved_from_slot_id) = (NEW.namespace_id, NEW.id)
    LOOP
        PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, retrieved_from_slot_namespace, retrieved_from_slot);
    END LOOP;
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_retrieval_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_retrieval_slot_cardinality() FROM PUBLIC;
GRANT SELECT ON public.retrieval_procedure_templates, public.retrieval_procedures TO aps_writer;
-- Requires at commit the source slot of a written retrieval template to bind exactly one asset.
CREATE CONSTRAINT TRIGGER retrieval_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, retrieved_from_slot_namespace_id, retrieved_from_slot_id, retrieved_from_model_namespace_id, retrieved_from_model_id, retrieved_from_slot_role_id, retrieved_asset_slot_namespace_id, retrieved_asset_slot_id, retrieved_asset_model_namespace_id, retrieved_asset_model_id, retrieved_asset_slot_role_id ON public.retrieval_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.check_retrieval_slots();
-- Rechecks at commit the single-asset slot of a retrieval template after a count change.
CREATE CONSTRAINT TRIGGER retrieval_slot_cardinality AFTER UPDATE OF minimum_count, maximum_count ON public.procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
    WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count)
    EXECUTE FUNCTION public.check_retrieval_slot_cardinality();
