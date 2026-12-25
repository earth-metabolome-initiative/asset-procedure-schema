-- Migration: 016-harvesting-procedures
-- Purpose: Typed harvesting slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- harvesting_procedure_templates
-- +-- procedures -- harvesting_procedures
-- Slot | Role | Meaning
-- `sample_source` | `input` | The sample source survives sampling.
-- `sample` | `produced` | Harvesting creates the tracked sample.

CREATE TABLE harvesting_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    sample_source_slot_namespace_id UUID NOT NULL,
    sample_source_slot_id UUID NOT NULL,
    sample_source_model_namespace_id UUID NOT NULL,
    sample_source_model_id UUID NOT NULL,
    sample_source_model_organization_namespace_id UUID NOT NULL,
    sample_source_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, organization_namespace_id, organization_id),
    sample_source_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    sample_slot_namespace_id UUID NOT NULL,
    sample_slot_id UUID NOT NULL,
    sample_model_namespace_id UUID NOT NULL,
    sample_model_id UUID NOT NULL,
    sample_model_organization_namespace_id UUID NOT NULL,
    sample_model_organization_id UUID NOT NULL,
    source_family_model_namespace_id UUID NOT NULL,
    source_family_model_id UUID NOT NULL,
    source_family_model_organization_namespace_id UUID NOT NULL,
    source_family_model_organization_id UUID NOT NULL,
    sample_slot_role_id TEXT GENERATED ALWAYS AS ('produced') STORED NOT NULL,
    FOREIGN KEY (sample_source_slot_namespace_id, sample_source_slot_id, namespace_id, id, sample_source_model_namespace_id, sample_source_model_id, sample_source_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sample_slot_namespace_id, sample_slot_id, namespace_id, id, sample_model_namespace_id, sample_model_id, sample_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sample_model_namespace_id, sample_model_id, source_family_model_namespace_id, source_family_model_id, sample_model_organization_namespace_id, sample_model_organization_id) REFERENCES sample_models (namespace_id, id, sample_source_model_namespace_id, sample_source_model_id, organization_namespace_id, organization_id),
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, source_family_model_namespace_id, source_family_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id)
        REFERENCES asset_model_ancestors (descendant_model_namespace_id, descendant_model_id, ancestor_model_namespace_id, ancestor_model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_source_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    source_family_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_archived, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sample_model_namespace_id, sample_model_id, sample_model_archived, sample_model_organization_namespace_id, sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_family_model_namespace_id, source_family_model_id, source_family_model_archived, source_family_model_organization_namespace_id, source_family_model_organization_id) REFERENCES sample_source_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE harvesting_procedure_templates IS 'Typed slots and parameters for harvesting.';
COMMENT ON COLUMN harvesting_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN harvesting_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN harvesting_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_slot_namespace_id IS 'Namespace of `sample_source_slot_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_slot_id IS 'Slot declaring the `sample_source` assets.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_model_namespace_id IS 'Namespace of `sample_source_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_model_id IS 'Admissible model for the `sample_source` slot.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_model_organization_namespace_id IS 'Namespace of `sample_source_model_organization_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_model_organization_id IS 'connetto organization owning the row named by `sample_source_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_slot_role_id IS 'Required role of the `sample_source` slot.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_slot_namespace_id IS 'Namespace of `sample_slot_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_slot_id IS 'Slot declaring the `sample` assets.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_model_namespace_id IS 'Namespace of `sample_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_model_id IS 'Admissible model for the `sample` slot.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_model_organization_namespace_id IS 'Namespace of `sample_model_organization_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_model_organization_id IS 'connetto organization owning the row named by `sample_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.source_family_model_namespace_id IS 'Namespace of `source_family_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.source_family_model_id IS 'Source family required by the sample model.';
COMMENT ON COLUMN harvesting_procedure_templates.source_family_model_organization_namespace_id IS 'Namespace of `source_family_model_organization_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.source_family_model_organization_id IS 'connetto organization owning the row named by `source_family_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_slot_role_id IS 'Required role of the `sample` slot.';
COMMENT ON COLUMN harvesting_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_source_model_archived IS 'Archive state of the row named by `sample_source_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.sample_model_archived IS 'Archive state of the row named by `sample_model_id`.';
COMMENT ON COLUMN harvesting_procedure_templates.source_family_model_archived IS 'Archive state of the row named by `source_family_model_id`.';
-- Supports lookups by `sample_model_id` and `source_family_model_id`, and the foreign key check from `sample_models`.
CREATE INDEX ON harvesting_procedure_templates (sample_model_namespace_id, sample_model_id, source_family_model_namespace_id, source_family_model_id);
-- Supports lookups by `sample_source_model_id` and `source_family_model_id`, and the foreign key check from `asset_model_ancestors`.
CREATE INDEX ON harvesting_procedure_templates (sample_source_model_namespace_id, sample_source_model_id, source_family_model_namespace_id, source_family_model_id);
-- Supports lookups by `source_family_model_id` and the foreign key check from `sample_source_models`.
CREATE INDEX ON harvesting_procedure_templates (source_family_model_namespace_id, source_family_model_id);
INSERT INTO table_names (id) VALUES ('harvesting_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'harvesting_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'harvesting_procedure_templates', 'harvesting_procedure_templates';
-- Rejects a `harvesting_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER harvesting_procedure_templates_guard AFTER INSERT ON harvesting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `harvesting_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER harvesting_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, sample_source_slot_namespace_id, sample_source_slot_id, sample_source_model_namespace_id, sample_source_model_id, sample_source_slot_role_id, sample_slot_namespace_id, sample_slot_id, sample_model_namespace_id, sample_model_id, source_family_model_namespace_id, source_family_model_id, sample_slot_role_id ON harvesting_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.sample_source_slot_namespace_id, OLD.sample_source_slot_id) IS DISTINCT FROM (NEW.sample_source_slot_namespace_id, NEW.sample_source_slot_id)
        OR (OLD.sample_source_model_namespace_id, OLD.sample_source_model_id) IS DISTINCT FROM (NEW.sample_source_model_namespace_id, NEW.sample_source_model_id)
        OR OLD.sample_source_slot_role_id IS DISTINCT FROM NEW.sample_source_slot_role_id
        OR (OLD.sample_slot_namespace_id, OLD.sample_slot_id) IS DISTINCT FROM (NEW.sample_slot_namespace_id, NEW.sample_slot_id)
        OR (OLD.sample_model_namespace_id, OLD.sample_model_id) IS DISTINCT FROM (NEW.sample_model_namespace_id, NEW.sample_model_id)
        OR (OLD.source_family_model_namespace_id, OLD.source_family_model_id) IS DISTINCT FROM (NEW.source_family_model_namespace_id, NEW.source_family_model_id)
        OR OLD.sample_slot_role_id IS DISTINCT FROM NEW.sample_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `harvesting_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER harvesting_procedure_templates_delete_guard BEFORE DELETE ON harvesting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `harvesting_procedure_templates` row its table requires.
CREATE FUNCTION require_harvesting_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'harvesting_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.harvesting_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'harvesting_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_harvesting_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_harvesting_procedure_templates_row() FROM PUBLIC;
-- Requires the `harvesting_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER harvesting_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'harvesting_procedure_templates')
    EXECUTE FUNCTION require_harvesting_procedure_templates_row();
-- Keeps a template from losing its `harvesting_procedure_templates` row.
CREATE CONSTRAINT TRIGGER harvesting_procedure_templates_kept AFTER DELETE ON harvesting_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_harvesting_procedure_templates_row();

REVOKE ALL ON harvesting_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON harvesting_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE harvesting_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE harvesting_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY harvesting_procedure_templates_select ON harvesting_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY harvesting_procedure_templates_insert ON harvesting_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((sample_source_model_organization_namespace_id, sample_source_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (sample_source_model_namespace_id, sample_source_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((sample_model_organization_namespace_id, sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (sample_model_namespace_id, sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((source_family_model_organization_namespace_id, source_family_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (source_family_model_namespace_id, source_family_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY harvesting_procedure_templates_archived_insert ON harvesting_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT sample_source_model_archived AND NOT sample_model_archived AND NOT source_family_model_archived);
CREATE POLICY harvesting_procedure_templates_blocked_select ON harvesting_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY harvesting_procedure_templates_blocked_insert ON harvesting_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE harvesting_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    harvesting_procedure_template_namespace_id UUID NOT NULL,
    harvesting_procedure_template_id UUID NOT NULL,
    harvesting_procedure_template_organization_namespace_id UUID NOT NULL,
    harvesting_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (harvesting_procedure_template_namespace_id, harvesting_procedure_template_id, harvesting_procedure_template_organization_namespace_id, harvesting_procedure_template_organization_id) REFERENCES harvesting_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    FOREIGN KEY (namespace_id, id, harvesting_procedure_template_namespace_id, harvesting_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    harvesting_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (harvesting_procedure_template_namespace_id, harvesting_procedure_template_id, harvesting_procedure_template_archived, harvesting_procedure_template_organization_namespace_id, harvesting_procedure_template_organization_id) REFERENCES harvesting_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE harvesting_procedures IS 'Recorded execution of a harvesting template.';
COMMENT ON COLUMN harvesting_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN harvesting_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN harvesting_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN harvesting_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN harvesting_procedures.harvesting_procedure_template_namespace_id IS 'Namespace of `harvesting_procedure_template_id`.';
COMMENT ON COLUMN harvesting_procedures.harvesting_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN harvesting_procedures.harvesting_procedure_template_organization_namespace_id IS 'Namespace of `harvesting_procedure_template_organization_id`.';
COMMENT ON COLUMN harvesting_procedures.harvesting_procedure_template_organization_id IS 'connetto organization owning the row named by `harvesting_procedure_template_id`.';
COMMENT ON COLUMN harvesting_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN harvesting_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN harvesting_procedures.harvesting_procedure_template_archived IS 'Archive state of the row named by `harvesting_procedure_template_id`.';
-- Supports lookups by `harvesting_procedure_template_id` and the foreign key check from `harvesting_procedure_templates`.
CREATE INDEX ON harvesting_procedures (harvesting_procedure_template_namespace_id, harvesting_procedure_template_id);
INSERT INTO table_names (id) VALUES ('harvesting_procedures');
UPDATE table_names SET instance_table_name_id = 'harvesting_procedures'
    WHERE id = 'harvesting_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'harvesting_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'harvesting_procedures', 'harvesting_procedures';
-- Rejects a `harvesting_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER harvesting_procedures_guard AFTER INSERT ON harvesting_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `harvesting_procedures` row of a closed procedure.
CREATE TRIGGER harvesting_procedures_guard_update AFTER UPDATE OF namespace_id, id, harvesting_procedure_template_namespace_id, harvesting_procedure_template_id, status_id ON harvesting_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.harvesting_procedure_template_namespace_id, OLD.harvesting_procedure_template_id) IS DISTINCT FROM (NEW.harvesting_procedure_template_namespace_id, NEW.harvesting_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `harvesting_procedures` row of a closed procedure that still exists.
CREATE TRIGGER harvesting_procedures_delete_guard BEFORE DELETE ON harvesting_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `harvesting_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_harvesting_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.harvesting_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON harvesting_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON harvesting_procedures TO aps_writer;
ALTER FUNCTION copy_harvesting_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_harvesting_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `harvesting_procedures` row.
CREATE TRIGGER procedures_status_copy_harvesting_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_harvesting_procedures_status();

-- Rejects at commit a procedure without the `harvesting_procedures` row its table requires.
CREATE FUNCTION require_harvesting_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'harvesting_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.harvesting_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'harvesting_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_harvesting_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_harvesting_procedures_row() FROM PUBLIC;
-- Requires the `harvesting_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER harvesting_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'harvesting_procedures')
    EXECUTE FUNCTION require_harvesting_procedures_row();
-- Keeps a procedure from losing its `harvesting_procedures` row.
CREATE CONSTRAINT TRIGGER harvesting_procedures_kept AFTER DELETE ON harvesting_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_harvesting_procedures_row();

-- Copies its procedure's status into a new `harvesting_procedures` row.
CREATE FUNCTION initialize_harvesting_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.harvesting_procedure_template_namespace_id, NEW.harvesting_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_harvesting_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_harvesting_procedures_status() FROM PUBLIC;
-- Gives a new `harvesting_procedures` row the status of its procedure.
CREATE TRIGGER harvesting_procedures_status_initialize BEFORE INSERT ON harvesting_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_harvesting_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, harvesting_procedure_template_namespace_id, harvesting_procedure_template_id, harvesting_procedure_template_organization_namespace_id, harvesting_procedure_template_organization_id, archived, harvesting_procedure_template_archived) ON harvesting_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE harvesting_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE harvesting_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY harvesting_procedures_select ON harvesting_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY harvesting_procedures_insert ON harvesting_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((harvesting_procedure_template_organization_namespace_id, harvesting_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (harvesting_procedure_template_namespace_id, harvesting_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY harvesting_procedures_archived_insert ON harvesting_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT harvesting_procedure_template_archived);
CREATE POLICY harvesting_procedures_blocked_select ON harvesting_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY harvesting_procedures_blocked_insert ON harvesting_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER harvesting_procedure_templates_audit AFTER INSERT OR DELETE ON harvesting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `harvesting_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER harvesting_procedure_templates_update_audit AFTER UPDATE ON harvesting_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `harvesting_procedures` row in connetto's `audit_events`.
CREATE TRIGGER harvesting_procedures_audit AFTER INSERT OR DELETE ON harvesting_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `harvesting_procedures` row in connetto's `audit_events`.
CREATE TRIGGER harvesting_procedures_update_audit AFTER UPDATE ON harvesting_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
