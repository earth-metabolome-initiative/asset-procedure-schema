-- Migration: 001-weighing-procedures
-- Purpose: Typed weighing slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- weighing_procedure_templates
-- +-- procedures -- weighing_procedures
-- Slot | Role | Meaning
-- `weighed_asset` | `input` | The weighed asset survives measurement.
-- `weighed_with` | `instrument` | The balance measures mass.

CREATE TABLE weighing_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    weighed_asset_slot_namespace_id UUID NOT NULL,
    weighed_asset_slot_id UUID NOT NULL,
    weighed_asset_model_namespace_id UUID NOT NULL,
    weighed_asset_model_id UUID NOT NULL,
    weighed_asset_model_organization_namespace_id UUID NOT NULL,
    weighed_asset_model_organization_id UUID NOT NULL,
    FOREIGN KEY (weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_model_organization_namespace_id, weighed_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    weighed_asset_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    weighed_with_slot_namespace_id UUID NOT NULL,
    weighed_with_slot_id UUID NOT NULL,
    weighed_with_model_namespace_id UUID NOT NULL,
    weighed_with_model_id UUID NOT NULL,
    weighed_with_model_organization_namespace_id UUID NOT NULL,
    weighed_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_model_organization_namespace_id, weighed_with_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, organization_namespace_id, organization_id),
    weighed_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    FOREIGN KEY (weighed_asset_slot_namespace_id, weighed_asset_slot_id, namespace_id, id, weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (weighed_with_slot_namespace_id, weighed_with_slot_id, namespace_id, id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighed_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighed_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_model_archived, weighed_asset_model_organization_namespace_id, weighed_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_model_archived, weighed_with_model_organization_namespace_id, weighed_with_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE weighing_procedure_templates IS 'Typed slots and parameters for weighing.';
COMMENT ON COLUMN weighing_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighing_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN weighing_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighing_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_slot_namespace_id IS 'Namespace of `weighed_asset_slot_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_slot_id IS 'Slot declaring the `weighed_asset` assets.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_model_namespace_id IS 'Namespace of `weighed_asset_model_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_model_id IS 'Admissible model for the `weighed_asset` slot.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_model_organization_namespace_id IS 'Namespace of `weighed_asset_model_organization_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_model_organization_id IS 'connetto organization owning the row named by `weighed_asset_model_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_slot_role_id IS 'Required role of the `weighed_asset` slot.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_slot_namespace_id IS 'Namespace of `weighed_with_slot_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_slot_id IS 'Slot declaring the `weighed_with` assets.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_model_namespace_id IS 'Namespace of `weighed_with_model_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_model_id IS 'Admissible model for the `weighed_with` slot.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_model_organization_namespace_id IS 'Namespace of `weighed_with_model_organization_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_model_organization_id IS 'connetto organization owning the row named by `weighed_with_model_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_slot_role_id IS 'Required role of the `weighed_with` slot.';
COMMENT ON COLUMN weighing_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_asset_model_archived IS 'Archive state of the row named by `weighed_asset_model_id`.';
COMMENT ON COLUMN weighing_procedure_templates.weighed_with_model_archived IS 'Archive state of the row named by `weighed_with_model_id`.';
-- Supports lookups by `weighed_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON weighing_procedure_templates (weighed_asset_model_namespace_id, weighed_asset_model_id);
-- Supports lookups by `weighed_with_model_id` and the foreign key check from `weighing_device_models`.
CREATE INDEX ON weighing_procedure_templates (weighed_with_model_namespace_id, weighed_with_model_id);
INSERT INTO table_names (id) VALUES ('weighing_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighing_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'weighing_procedure_templates', 'weighing_procedure_templates';
-- Rejects a `weighing_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER weighing_procedure_templates_guard AFTER INSERT ON weighing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `weighing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER weighing_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, weighed_asset_slot_namespace_id, weighed_asset_slot_id, weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_slot_role_id, weighed_with_slot_namespace_id, weighed_with_slot_id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id ON weighing_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.weighed_asset_slot_namespace_id IS DISTINCT FROM NEW.weighed_asset_slot_namespace_id
        OR OLD.weighed_asset_slot_id IS DISTINCT FROM NEW.weighed_asset_slot_id
        OR OLD.weighed_asset_model_namespace_id IS DISTINCT FROM NEW.weighed_asset_model_namespace_id
        OR OLD.weighed_asset_model_id IS DISTINCT FROM NEW.weighed_asset_model_id
        OR OLD.weighed_asset_slot_role_id IS DISTINCT FROM NEW.weighed_asset_slot_role_id
        OR OLD.weighed_with_slot_namespace_id IS DISTINCT FROM NEW.weighed_with_slot_namespace_id
        OR OLD.weighed_with_slot_id IS DISTINCT FROM NEW.weighed_with_slot_id
        OR OLD.weighed_with_model_namespace_id IS DISTINCT FROM NEW.weighed_with_model_namespace_id
        OR OLD.weighed_with_model_id IS DISTINCT FROM NEW.weighed_with_model_id
        OR OLD.weighed_with_slot_role_id IS DISTINCT FROM NEW.weighed_with_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `weighing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER weighing_procedure_templates_delete_guard BEFORE DELETE ON weighing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `weighing_procedure_templates` row its table requires.
CREATE FUNCTION require_weighing_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighing_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighing_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighing_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighing_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighing_procedure_templates_row() FROM PUBLIC;
-- Requires the `weighing_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER weighing_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighing_procedure_templates')
    EXECUTE FUNCTION require_weighing_procedure_templates_row();
-- Keeps a template from losing its `weighing_procedure_templates` row.
CREATE CONSTRAINT TRIGGER weighing_procedure_templates_kept AFTER DELETE ON weighing_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighing_procedure_templates_row();

REVOKE ALL ON weighing_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON weighing_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE weighing_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighing_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY weighing_procedure_templates_select ON weighing_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_procedure_templates_insert ON weighing_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((weighed_asset_model_organization_namespace_id, weighed_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (weighed_asset_model_namespace_id, weighed_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((weighed_with_model_organization_namespace_id, weighed_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (weighed_with_model_namespace_id, weighed_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_procedure_templates_archived_insert ON weighing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT weighed_asset_model_archived AND NOT weighed_with_model_archived);
CREATE POLICY weighing_procedure_templates_blocked_select ON weighing_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighing_procedure_templates_blocked_insert ON weighing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE weighing_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    weighing_procedure_template_namespace_id UUID NOT NULL,
    weighing_procedure_template_id UUID NOT NULL,
    weighing_procedure_template_organization_namespace_id UUID NOT NULL,
    weighing_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id) REFERENCES weighing_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    mass_kg DOUBLE PRECISION CHECK (mass_kg > 0.0 AND mass_kg < 'Infinity'::double precision),
    FOREIGN KEY (namespace_id, id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    CHECK (status_id <> 'completed' OR mass_kg IS NOT NULL),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighing_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_archived, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id) REFERENCES weighing_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE weighing_procedures IS 'Recorded execution of a weighing template.';
COMMENT ON COLUMN weighing_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN weighing_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN weighing_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN weighing_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN weighing_procedures.weighing_procedure_template_namespace_id IS 'Namespace of `weighing_procedure_template_id`.';
COMMENT ON COLUMN weighing_procedures.weighing_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN weighing_procedures.weighing_procedure_template_organization_namespace_id IS 'Namespace of `weighing_procedure_template_organization_id`.';
COMMENT ON COLUMN weighing_procedures.weighing_procedure_template_organization_id IS 'connetto organization owning the row named by `weighing_procedure_template_id`.';
COMMENT ON COLUMN weighing_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN weighing_procedures.mass_kg IS 'Mass in kilograms.';
COMMENT ON COLUMN weighing_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN weighing_procedures.weighing_procedure_template_archived IS 'Archive state of the row named by `weighing_procedure_template_id`.';
-- Supports lookups by `weighing_procedure_template_id` and the foreign key check from `weighing_procedure_templates`.
CREATE INDEX ON weighing_procedures (weighing_procedure_template_namespace_id, weighing_procedure_template_id);
INSERT INTO table_names (id) VALUES ('weighing_procedures');
UPDATE table_names SET instance_table_name_id = 'weighing_procedures'
    WHERE id = 'weighing_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'weighing_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'weighing_procedures', 'weighing_procedures';
-- Rejects a `weighing_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER weighing_procedures_guard AFTER INSERT ON weighing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `weighing_procedures` row of a closed procedure.
CREATE TRIGGER weighing_procedures_guard_update AFTER UPDATE OF namespace_id, id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id, mass_kg ON weighing_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.weighing_procedure_template_namespace_id IS DISTINCT FROM NEW.weighing_procedure_template_namespace_id
        OR OLD.weighing_procedure_template_id IS DISTINCT FROM NEW.weighing_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.mass_kg IS DISTINCT FROM NEW.mass_kg) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `weighing_procedures` row of a closed procedure that still exists.
CREATE TRIGGER weighing_procedures_delete_guard BEFORE DELETE ON weighing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `weighing_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_weighing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.weighing_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON weighing_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON weighing_procedures TO aps_writer;
ALTER FUNCTION copy_weighing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_weighing_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `weighing_procedures` row.
CREATE TRIGGER procedures_status_copy_weighing_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_weighing_procedures_status();

-- Rejects at commit a procedure without the `weighing_procedures` row its table requires.
CREATE FUNCTION require_weighing_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'weighing_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.weighing_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'weighing_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_weighing_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_weighing_procedures_row() FROM PUBLIC;
-- Requires the `weighing_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER weighing_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'weighing_procedures')
    EXECUTE FUNCTION require_weighing_procedures_row();
-- Keeps a procedure from losing its `weighing_procedures` row.
CREATE CONSTRAINT TRIGGER weighing_procedures_kept AFTER DELETE ON weighing_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_weighing_procedures_row();

-- Copies its procedure's status into a new `weighing_procedures` row.
CREATE FUNCTION initialize_weighing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.weighing_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.weighing_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_weighing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_weighing_procedures_status() FROM PUBLIC;
-- Gives a new `weighing_procedures` row the status of its procedure.
CREATE TRIGGER weighing_procedures_status_initialize BEFORE INSERT ON weighing_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_weighing_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id, mass_kg, archived, weighing_procedure_template_archived), UPDATE (mass_kg) ON weighing_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE weighing_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE weighing_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY weighing_procedures_select ON weighing_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_procedures_insert ON weighing_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (weighing_procedure_template_namespace_id, weighing_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY weighing_procedures_update ON weighing_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY weighing_procedures_archived_insert ON weighing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT weighing_procedure_template_archived);
CREATE POLICY weighing_procedures_archived_update ON weighing_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY weighing_procedures_blocked_select ON weighing_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighing_procedures_blocked_insert ON weighing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY weighing_procedures_blocked_update ON weighing_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER weighing_procedure_templates_audit AFTER INSERT OR DELETE ON weighing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighing_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER weighing_procedure_templates_update_audit AFTER UPDATE ON weighing_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `weighing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER weighing_procedures_audit AFTER INSERT OR DELETE ON weighing_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `weighing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER weighing_procedures_update_audit AFTER UPDATE ON weighing_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Requires a typed slot to bind exactly one asset.
CREATE FUNCTION public.require_single_typed_slot(template_namespace UUID, template_identifier UUID, slot_namespace UUID, slot_identifier UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM public.procedure_template_slots slot
        WHERE (slot.procedure_template_namespace_id, slot.procedure_template_id, slot.namespace_id, slot.id) = (template_namespace, template_identifier, slot_namespace, slot_identifier) AND (slot.minimum_count <> 1 OR slot.maximum_count IS DISTINCT FROM 1)) THEN
        RAISE EXCEPTION 'typed slot requires exactly one asset' USING ERRCODE = 'check_violation';
    END IF;
END;
$$;
ALTER FUNCTION public.require_single_typed_slot(UUID, UUID, UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.require_single_typed_slot(UUID, UUID, UUID, UUID) FROM PUBLIC;

-- Checks the typed slot contract of the weighed asset slot after definition edits.
CREATE FUNCTION public.check_weighing_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    weighed_asset_slot_namespace_id UUID;
    weighed_asset_slot UUID;
BEGIN
    FOR weighed_asset_slot_namespace_id, weighed_asset_slot IN
        SELECT template.weighed_asset_slot_namespace_id, template.weighed_asset_slot_id FROM public.weighing_procedure_templates template
        WHERE template.namespace_id = NEW.namespace_id AND template.id = NEW.id
    LOOP
        PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, weighed_asset_slot_namespace_id, weighed_asset_slot);
    END LOOP;
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_weighing_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_weighing_slots() FROM PUBLIC;

-- Checks the weighing slot contract after cardinality edits.
CREATE FUNCTION public.check_weighing_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    weighed_asset_slot_namespace_id UUID;
    weighed_asset_slot UUID;
BEGIN
    FOR weighed_asset_slot_namespace_id, weighed_asset_slot IN
        SELECT template.weighed_asset_slot_namespace_id, template.weighed_asset_slot_id FROM public.weighing_procedure_templates template
        WHERE template.namespace_id = NEW.procedure_template_namespace_id AND template.id = NEW.procedure_template_id AND template.weighed_asset_slot_namespace_id = NEW.namespace_id AND template.weighed_asset_slot_id = NEW.id
    LOOP
        PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, weighed_asset_slot_namespace_id, weighed_asset_slot);
    END LOOP;
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_weighing_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_weighing_slot_cardinality() FROM PUBLIC;
GRANT SELECT ON public.weighing_procedure_templates TO aps_writer;
-- Requires at commit the weighed asset slot of a written weighing template to bind exactly one asset.
CREATE CONSTRAINT TRIGGER weighing_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, weighed_asset_slot_namespace_id, weighed_asset_slot_id, weighed_asset_model_namespace_id, weighed_asset_model_id, weighed_asset_slot_role_id, weighed_with_slot_namespace_id, weighed_with_slot_id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id ON public.weighing_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.check_weighing_slots();
-- Rechecks at commit the single-asset slot of a weighing template after a count change.
CREATE CONSTRAINT TRIGGER weighing_slot_cardinality AFTER UPDATE OF minimum_count, maximum_count ON public.procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
    WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count)
    EXECUTE FUNCTION public.check_weighing_slot_cardinality();
